use crate::config::write_atomic;
use crate::tweaks::{ActionId, PresetKind, TweakId};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

const MAX_EVENTS: usize = 100;
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Activity {
    Tweak(TweakId, bool),
    Action(ActionId),
    RestoreAll,
    Import,
    Export,
    Preset(PresetKind),
    Startup,
    Uninstall,
    AppRemoval,
    DriverSearch,
    DriverUpdate,
    DriverRollback,
    Component,
    Scan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Done,
    Failed,
    Unconfirmed,
    Cancelled,
    RestartNeeded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub time: String,
    pub activity: Activity,
    pub outcome: Outcome,
}

#[derive(Default)]
pub struct History {
    events: Vec<Event>,
    saved: Vec<Event>,
    path: Option<PathBuf>,
    error: Option<io::ErrorKind>,
    pending: usize,
    writing: usize,
    retry_on_change: bool,
    clear_pending: bool,
    writer: Option<std::thread::JoinHandle<io::Result<Vec<Event>>>>,
}

impl History {
    pub fn load() -> Self {
        let path = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|dir| local_directory(dir))
            .map(|dir| dir.join("OverloadOptimizer").join("history.json"));
        Self::load_from_path(path)
    }

    fn load_from_path(path: Option<PathBuf>) -> Self {
        let result = path
            .as_deref()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
            .and_then(read_events);
        let (events, error) = match result {
            Ok(events) => (events, None),
            Err(err) => (Vec::new(), Some(err.kind())),
        };
        Self {
            saved: events.clone(),
            events,
            path,
            error,
            pending: 0,
            writing: 0,
            retry_on_change: false,
            clear_pending: false,
            writer: None,
        }
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn record(&mut self, activity: Activity, outcome: Outcome) -> bool {
        if self.error == Some(io::ErrorKind::InvalidData)
            && !self.clear_pending
            && self.writer.is_none()
        {
            return false;
        }
        let event = Event {
            time: local_time(),
            activity,
            outcome,
        };
        self.events.insert(0, event);
        self.events.truncate(MAX_EVENTS);
        if self.path.is_some() {
            self.pending = (self.pending + 1).min(MAX_EVENTS);
            self.retry_on_change = false;
        }
        self.path.is_some() || self.error.is_none()
    }

    pub fn clear(&mut self) -> bool {
        self.events.clear();
        self.pending = 0;
        self.retry_on_change = false;
        self.clear_pending = self.path.is_some();
        self.clear_pending || self.error.is_none()
    }

    pub fn has_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn poll(&mut self) -> bool {
        if self.writer.as_ref().is_some_and(|job| !job.is_finished()) {
            return true;
        }
        let finished = self.finish();
        if self.retry_on_change || (self.pending == 0 && !self.clear_pending) {
            return finished;
        }
        let Some(path) = self.path.clone() else {
            return false;
        };
        self.writing = std::mem::take(&mut self.pending);
        let mut events = self.events[..self.writing].to_vec();
        let clear = std::mem::take(&mut self.clear_pending);
        let job = std::thread::Builder::new().spawn(move || {
            if !clear {
                events.extend(read_events(&path)?);
                events.truncate(MAX_EVENTS);
            }
            write_events(&path, &events)?;
            Ok(events)
        });
        match job {
            Ok(writer) => self.writer = Some(writer),
            Err(err) => self.complete(Err(err)),
        }
        true
    }

    fn finish(&mut self) -> bool {
        let Some(job) = self.writer.take() else {
            return false;
        };
        self.complete(
            job.join()
                .unwrap_or_else(|_| Err(io::ErrorKind::Other.into())),
        );
        true
    }

    fn complete(&mut self, result: io::Result<Vec<Event>>) {
        let writing = std::mem::take(&mut self.writing);
        match result {
            Ok(events) => {
                self.saved = events;
                self.error = None;
            }
            Err(err) => {
                if self.error != Some(io::ErrorKind::InvalidData) {
                    self.error = Some(err.kind());
                }
                if self.error == Some(io::ErrorKind::InvalidData) && !self.clear_pending {
                    self.pending = 0;
                } else if !self.clear_pending {
                    self.pending = (self.pending + writing).min(MAX_EVENTS);
                    self.retry_on_change = true;
                }
            }
        }
        if !self.clear_pending {
            self.events.truncate(self.pending);
            self.events
                .extend(self.saved.iter().take(MAX_EVENTS - self.pending).cloned());
        }
    }

    fn flush(&mut self) {
        self.finish();
        for _ in 0..2 {
            self.retry_on_change = false;
            if !self.poll() {
                break;
            }
            self.finish();
        }
    }
}

impl Drop for History {
    fn drop(&mut self) {
        self.flush();
    }
}

fn local_directory(dir: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    let Some(Component::Prefix(prefix)) = dir.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    dir.is_absolute() && matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3 | 6)
}

fn local_time() -> String {
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format_time([t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond])
}

fn format_time([year, month, day, hour, minute, second]: [u16; 6]) -> String {
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

fn valid_time(time: &str) -> bool {
    let mut fields = time.split(['-', ' ', ':']);
    let mut parts = [0u16; 6];
    for part in &mut parts {
        let Some(value) = fields.next().and_then(|s| s.parse().ok()) else {
            return false;
        };
        *part = value;
    }
    let [year, month, day, hour, minute, second] = parts;
    let last_day = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    (1601..=30827).contains(&year)
        && (1..=last_day).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60
        && time == format_time(parts)
}

fn read_events(path: &Path) -> io::Result<Vec<Event>> {
    let file = match fs::File::open(path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut events: Vec<Event> =
        serde_json::from_slice(&bytes).map_err(|_| io::ErrorKind::InvalidData)?;
    if events.iter().any(|event| !valid_time(&event.time)) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    events.truncate(MAX_EVENTS);
    Ok(events)
}

fn write_events(path: &Path, events: &[Event]) -> io::Result<()> {
    let bytes = serde_json::to_vec(events)?;
    fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    write_atomic(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn history_rejects_network_and_relative_paths() {
        assert!(!local_directory(Path::new(r"\\server\user\profile")));
        assert!(!local_directory(Path::new(r"history")));
        assert!(!local_directory(Path::new(r"C:history")));
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "overload-history-test-{}-{}",
                std::process::id(),
                NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn keeps_the_last_hundred_in_recording_order() {
        let mut history = History::default();
        assert!(history.record(Activity::RestoreAll, Outcome::Cancelled));
        assert!(history.record(Activity::Import, Outcome::Failed));
        for _ in 0..98 {
            assert!(history.record(Activity::Scan, Outcome::Done));
        }
        assert!(history.record(Activity::DriverUpdate, Outcome::RestartNeeded));
        let events = history.events();
        assert_eq!(events.len(), 100);
        assert_eq!(events[0].activity, Activity::DriverUpdate);
        assert_eq!(events[0].outcome, Outcome::RestartNeeded);
        assert_eq!(events[99].activity, Activity::Import);
        assert!(events.iter().all(|event| valid_time(&event.time)));
        assert!(history.clear());
        assert!(history.events().is_empty());
        assert!(!history.has_error());
    }

    #[test]
    fn saves_only_the_event_fields_and_replaces_the_file_atomically() {
        let dir = TempDir::new();
        let path = dir.0.join("app").join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        assert!(!history.has_error());
        let tweak = Activity::Tweak(TweakId::ShowFileExtensions, true);
        assert!(history.record(tweak, Outcome::Done));
        history.flush();
        let previous = dir.0.join("previous.json");
        fs::hard_link(&path, &previous).unwrap();
        let action = Activity::Action(ActionId::FlushDns);
        assert!(history.record(action, Outcome::Unconfirmed));
        history.flush();
        assert_eq!(read_events(&previous).unwrap(), history.events()[1..]);
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            saved[0],
            serde_json::json!({
                "time": history.events()[0].time,
                "activity": {"Action": "FlushDns"},
                "outcome": "Unconfirmed"
            })
        );
        let mut reloaded = History::load_from_path(Some(path.clone()));
        assert_eq!(reloaded.events(), history.events());
        assert!(reloaded.clear());
        reloaded.flush();
        assert_eq!(fs::read(&path).unwrap(), b"[]");
        assert!(history.record(Activity::Export, Outcome::Done));
        history.flush();
        assert_eq!(history.events().len(), 1);
    }

    #[test]
    fn caps_both_loaded_and_persisted_events() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let event = Event {
            time: local_time(),
            activity: Activity::Scan,
            outcome: Outcome::Done,
        };
        fs::write(&path, serde_json::to_vec(&vec![event; 101]).unwrap()).unwrap();
        let mut history = History::load_from_path(Some(path.clone()));
        assert_eq!(history.events().len(), 100);
        assert!(history.record(Activity::Startup, Outcome::Done));
        history.flush();
        let saved: Vec<Event> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.len(), 100);
        assert_eq!(saved[0].activity, Activity::Startup);
        assert_eq!(saved, history.events());
    }

    #[test]
    fn corrupt_or_unexpected_data_requires_explicit_clear() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let oversized = format!("[]{}", " ".repeat(MAX_BYTES as usize));
        for raw in [
            "{",
            oversized.as_str(),
            r#"[{"time":"external","activity":"Scan","outcome":"Done"}]"#,
            r#"[{"time":"2025-02-29 12:00:00","activity":"Scan","outcome":"Done"}]"#,
            r#"[{"time":"2024-02-29 12:00:00","activity":"Scan","outcome":"Done","name":"x"}]"#,
        ] {
            fs::write(&path, raw).unwrap();
            let mut history = History::load_from_path(Some(path.clone()));
            assert!(history.has_error());
            assert!(history.events().is_empty());
            assert!(!history.record(Activity::Scan, Outcome::Done));
            assert_eq!(fs::read_to_string(&path).unwrap(), raw);
            assert!(history.clear());
            history.flush();
            assert!(!history.has_error());
            assert!(history.record(Activity::Scan, Outcome::Done));
        }
    }

    #[test]
    fn detects_damage_after_load_and_keeps_memory_on_failed_clear() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        assert!(history.record(Activity::Preset(PresetKind::Gamer), Outcome::Failed));
        history.flush();
        let previous = history.events().to_vec();
        fs::write(&path, b"[").unwrap();
        assert!(history.record(Activity::Scan, Outcome::Done));
        history.flush();
        assert_eq!(history.events(), previous);
        assert!(history.has_error());
        assert_eq!(fs::read(&path).unwrap(), b"[");
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(history.clear());
        history.flush();
        assert!(history.has_error());
        assert_eq!(history.events(), previous);
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        let mut retry = History::load_from_path(Some(path.clone()));
        assert!(retry.has_error());
        fs::remove_dir(&path).unwrap();
        assert!(retry.record(Activity::Scan, Outcome::Done));
        retry.flush();
        assert!(!retry.has_error());
        assert!(!history.record(Activity::Scan, Outcome::Done));
        assert!(history.clear());
        history.flush();
        assert!(!history.has_error());
    }

    #[test]
    fn temporary_write_failure_retries_the_batch_without_duplicate_or_lost_events() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        history.record(Activity::Scan, Outcome::Done);
        history.flush();
        let original = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        history.record(Activity::DriverSearch, Outcome::Unconfirmed);
        history.flush();
        assert!(history.has_error());
        assert_eq!(history.events().len(), 2);
        assert!(!history.poll());
        fs::remove_dir(&path).unwrap();
        fs::write(&path, original).unwrap();
        history.record(Activity::Startup, Outcome::Done);
        history.flush();
        assert!(!history.has_error());
        let events = read_events(&path).unwrap();
        assert_eq!(events, history.events());
        assert_eq!(
            events
                .iter()
                .map(|event| event.activity)
                .collect::<Vec<_>>(),
            [Activity::Startup, Activity::DriverSearch, Activity::Scan]
        );
    }

    #[test]
    fn exit_retries_a_write_that_failed_while_draining_the_worker() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        history.record(Activity::Scan, Outcome::Done);
        history.writing = std::mem::take(&mut history.pending);
        history.writer = Some(std::thread::spawn(|| Err(io::ErrorKind::WouldBlock.into())));
        let expected = history.events().to_vec();
        drop(history);
        assert_eq!(read_events(&path).unwrap(), expected);
    }

    #[test]
    fn drop_drains_batched_events_in_order_even_during_a_write() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let expected = {
            let mut history = History::load_from_path(Some(path.clone()));
            assert!(history.record(Activity::Import, Outcome::Failed));
            assert!(history.poll());
            for _ in 0..98 {
                assert!(history.record(Activity::Scan, Outcome::Done));
            }
            assert!(history.record(Activity::Export, Outcome::Unconfirmed));
            assert_eq!(history.pending, 99);
            assert_eq!(history.events().len(), 100);
            assert_eq!(history.events()[0].activity, Activity::Export);
            assert_eq!(history.events()[99].activity, Activity::Import);
            history.events().to_vec()
        };
        assert_eq!(read_events(&path).unwrap(), expected);
    }

    #[test]
    fn clear_between_batches_keeps_only_newer_events_on_exit() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        assert!(history.record(Activity::Scan, Outcome::Done));
        assert!(history.poll());
        assert!(history.record(Activity::Export, Outcome::Done));
        assert!(history.clear());
        assert!(history.events().is_empty());
        assert!(history.record(Activity::DriverSearch, Outcome::Cancelled));
        drop(history);
        let saved = read_events(&path).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].activity, Activity::DriverSearch);
        assert_eq!(saved[0].outcome, Outcome::Cancelled);
    }

    #[test]
    fn pending_events_stay_bounded_and_survive_exit_before_the_next_frame() {
        let dir = TempDir::new();
        let path = dir.0.join("history.json");
        let mut history = History::load_from_path(Some(path.clone()));
        for _ in 0..120 {
            assert!(history.record(Activity::Scan, Outcome::Done));
        }
        assert!(history.record(Activity::Startup, Outcome::Done));
        assert_eq!(history.pending, MAX_EVENTS);
        assert!(!path.exists());
        drop(history);
        let saved = read_events(&path).unwrap();
        assert_eq!(saved.len(), MAX_EVENTS);
        assert_eq!(saved[0].activity, Activity::Startup);
    }
}
