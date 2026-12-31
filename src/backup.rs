use crate::config::AppSettings;
use crate::tweaks::debloat::OneDriveIssue;
use crate::tweaks::TweakIssue;
use crate::system::exec::{
    delete_reg_tree, restore_reg_snapshot, restore_registry_sddl, set_protected_service_start,
    set_service_start, set_task_enabled, start_service, task_disabled_state, CmdOutput, Hive,
    RegValueSnapshot,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegBackupEntry {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub original: RegValueSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceBackupEntry {
    pub name: String,
    pub original_start: u32,
    pub original_sddl: Option<String>,
    pub protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskBackupEntry {
    pub path: String,
    pub originally_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegKeyBackupEntry {
    pub hive: Hive,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegExportBackupEntry {
    pub reg_path: String,
    pub export_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantinedFileEntry {
    pub original: String,
    pub quarantined: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsBackupEntry {
    pub interface_guid: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TweakBackup {
    pub registry: Vec<RegBackupEntry>,
    pub services: Vec<ServiceBackupEntry>,
    pub tasks: Vec<TaskBackupEntry>,
    pub original_power_guid: Option<String>,
    #[serde(default)]
    pub recall_was_enabled: Option<bool>,
    #[serde(default)]
    pub onedrive_install: Option<crate::tweaks::debloat::OneDriveInstall>,
    #[serde(default)]
    pub dns: Vec<DnsBackupEntry>,
    #[serde(default)]
    pub created_keys: Option<Vec<RegKeyBackupEntry>>,
    #[serde(default)]
    pub hibernate_was_enabled: Option<bool>,
    #[serde(default)]
    pub removed_reg_keys: Vec<RegExportBackupEntry>,
    #[serde(default)]
    pub quarantined_files: Vec<QuarantinedFileEntry>,
    #[serde(default)]
    pub services_to_start: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BackupStore {
    pub entries: BTreeMap<String, TweakBackup>,
    #[serde(skip)]
    storage_path: Option<PathBuf>,
    #[serde(skip)]
    load_error: Option<String>,
}

impl BackupStore {
    pub fn backup_path() -> PathBuf {
        AppSettings::app_data_dir().join("backup.json")
    }

    pub fn load() -> Self {
        Self::load_from_path(Self::backup_path())
    }

    fn load_from_path(path: PathBuf) -> Self {
        match fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<BackupStore>(&raw) {
                Ok(mut store) => {
                    store.storage_path = Some(path);
                    store.load_error = None;
                    store
                }
                Err(e) => Self {
                    entries: BTreeMap::new(),
                    storage_path: Some(path.clone()),
                    load_error: Some(format!(
                        "Backup file {} is corrupted and will not be overwritten: {}",
                        path.display(),
                        e
                    )),
                },
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self {
                entries: BTreeMap::new(),
                storage_path: Some(path),
                load_error: None,
            },
            Err(e) => Self {
                entries: BTreeMap::new(),
                storage_path: Some(path.clone()),
                load_error: Some(format!(
                    "Backup file {} could not be read and will not be overwritten: {}",
                    path.display(),
                    e
                )),
            },
        }
    }

    pub fn load_error(&self) -> Option<&str> {
        self.load_error.as_deref()
    }

    fn resolved_path(&self) -> PathBuf {
        self.storage_path
            .clone()
            .unwrap_or_else(Self::backup_path)
    }

    pub fn save(&self) -> Result<(), String> {
        if let Some(ref err) = self.load_error {
            return Err(err.clone());
        }
        let path = self.resolved_path();
        self.save_to_path(&path)
    }

    fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("backup.json");
        let tmp_name = format!("{}.{}.{}.tmp", file_name, std::process::id(), seq);
        let tmp = match path.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join(tmp_name),
            _ => PathBuf::from(tmp_name),
        };
        let write_res = (|| -> io::Result<()> {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        if let Err(e) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        Ok(())
    }

    pub fn record_if_absent(&mut self, tweak_key: &str, backup: TweakBackup) -> Result<(), String> {
        if let Some(ref err) = self.load_error {
            return Err(err.clone());
        }
        if self.entries.contains_key(tweak_key) {
            return Ok(());
        }
        self.entries.insert(tweak_key.to_string(), backup);
        if let Err(err) = self.save() {
            self.entries.remove(tweak_key);
            return Err(err);
        }
        Ok(())
    }

    pub fn has_backup(&self, tweak_key: &str) -> bool {
        self.entries.contains_key(tweak_key)
    }

    pub fn drop_settled_tasks(&mut self, tweak_key: &str) -> Result<(), String> {
        if let Some(ref err) = self.load_error {
            return Err(err.clone());
        }
        let Some(entry) = self.entries.get(tweak_key) else {
            return Ok(());
        };
        let pending: Vec<TaskBackupEntry> = entry
            .tasks
            .iter()
            .filter(|task| match task_disabled_state(&task.path) {
                Ok(Some(disabled)) => disabled == task.originally_enabled,
                Ok(None) => false,
                Err(_) => true,
            })
            .cloned()
            .collect();
        if pending.len() == entry.tasks.len() {
            return Ok(());
        }
        let Some(entry) = self.entries.get_mut(tweak_key) else {
            return Ok(());
        };
        let previous = std::mem::replace(&mut entry.tasks, pending);
        if let Err(err) = self.save() {
            if let Some(entry) = self.entries.get_mut(tweak_key) {
                entry.tasks = previous;
            }
            return Err(err);
        }
        Ok(())
    }

    pub fn restorable_keys(&self) -> impl Iterator<Item = &String> {
        self.entries.keys().filter(|key| {
            crate::tweaks::TweakId::from_key(key).is_some()
                || key.as_str() == crate::tweaks::network::DNS_BACKUP_KEY
        })
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn restore_entry(&mut self, tweak_key: &str) -> Result<bool, String> {
        self.restore_entry_reported(tweak_key)
            .map_err(|issue| issue.to_string())
    }

    pub fn restore_entry_reported(&mut self, tweak_key: &str) -> Result<bool, TweakIssue> {
        let defender = tweak_key == crate::tweaks::defender::REMOVE_DEFENDER_KEY;
        if let Some(ref err) = self.load_error {
            if defender {
                crate::tweaks::defender::log_details("restore backup unavailable", &[err.clone()]);
                return Err(TweakIssue::DefenderBackupFailed);
            }
            return Err(TweakIssue::Raw(err.clone()));
        }
        let Some(entry) = self.entries.get(tweak_key).cloned() else {
            return Ok(false);
        };

        if tweak_key == crate::tweaks::network::DNS_BACKUP_KEY && entry.dns.is_empty() {
            return Err(TweakIssue::Raw("Empty DNS backup".into()));
        }
        let (errors, onedrive) = Self::apply_restore_entry(&entry);
        if let Some(issue) = onedrive {
            return Err(TweakIssue::OneDrive(issue));
        }
        self.finalize_restore(tweak_key, errors).map_err(|detail| {
            if defender {
                let lines: Vec<String> = detail.lines().map(str::to_string).collect();
                crate::tweaks::defender::log_details("restore failed", &lines);
                TweakIssue::DefenderRestoreFailed
            } else {
                TweakIssue::Raw(detail)
            }
        })
    }

    fn apply_restore_entry(entry: &TweakBackup) -> (Vec<String>, Option<OneDriveIssue>) {
        let mut errors = Vec::new();
        let mut onedrive = None;

        for reg in &entry.registry {
            if let Err(e) = restore_reg_snapshot(reg.hive, &reg.path, &reg.name, &reg.original) {
                errors.push(e);
            }
        }
        for key in entry.created_keys.iter().flatten() {
            if let Err(e) = delete_reg_tree(key.hive, &key.path) {
                errors.push(e);
            }
        }
        errors.extend(crate::tweaks::defender::restore_quarantined_files(
            &entry.quarantined_files,
        ));
        for key in &entry.removed_reg_keys {
            if let Err(e) = crate::system::exec::reg_import_file(Path::new(&key.export_file)) {
                errors.push(e);
            }
        }
        if let Some(install) = entry.onedrive_install {
            if errors.is_empty() {
                onedrive = crate::tweaks::debloat::restore_onedrive_install(install).err();
            }
        }

        for svc in &entry.services {
            if svc.protected {
                if let Err(e) = set_protected_service_start(&svc.name, svc.original_start) {
                    errors.push(e);
                }
                if let Some(ref sddl) = svc.original_sddl {
                    let sub = format!("SYSTEM\\CurrentControlSet\\Services\\{}", svc.name);
                    if let Err(e) = restore_registry_sddl(&sub, sddl) {
                        errors.push(e);
                    }
                }
            } else if let Err(e) = set_service_start(&svc.name, svc.original_start) {
                errors.push(e);
            }
            if svc.original_start == 2 {
                start_service(&svc.name);
            }
        }
        for name in &entry.services_to_start {
            start_service(name);
        }

        for task in &entry.tasks {
            if let Err(e) = set_task_enabled(&task.path, task.originally_enabled) {
                errors.push(e);
            }
        }

        if let Some(ref guid) = entry.original_power_guid {
            let res = crate::system::exec::run_hidden("powercfg.exe", &["/setactive", guid]);
            if let Err(e) = check_power_restore_output(guid, res) {
                errors.push(e);
            }
        }

        if !entry.dns.is_empty() {
            if let Err(e) = crate::tweaks::network::restore_dns_entries(&entry.dns) {
                errors.push(e);
            }
        }

        (errors, onedrive)
    }

    fn finalize_restore(&mut self, tweak_key: &str, errors: Vec<String>) -> Result<bool, String> {
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        let export_files: Vec<String> = self
            .entries
            .get(tweak_key)
            .map(|entry| {
                entry
                    .removed_reg_keys
                    .iter()
                    .map(|key| key.export_file.clone())
                    .collect()
            })
            .unwrap_or_default();
        let removed = self.entries.remove(tweak_key);
        if let Err(err) = self.save() {
            if let Some(prev) = removed {
                self.entries.insert(tweak_key.to_string(), prev);
            }
            return Err(err);
        }
        for file in export_files {
            let _ = fs::remove_file(file);
        }
        Ok(true)
    }
}

fn check_power_restore_output(
    guid: &str,
    result: Result<CmdOutput, String>,
) -> Result<(), String> {
    let out = result?;
    if out.success {
        Ok(())
    } else {
        let detail = if !out.stderr.is_empty() {
            out.stderr
        } else if !out.stdout.is_empty() {
            out.stdout
        } else {
            format!("powercfg.exe /setactive {} failed", guid)
        };
        Err(detail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_all_keeps_entries_from_older_versions_untouched() {
        let mut store = BackupStore::default();
        for key in ["legacy", "dns_servers", "show_file_extensions"] {
            store.entries.insert(key.into(), TweakBackup::default());
        }
        assert_eq!(store.restorable_keys().collect::<Vec<_>>(), ["dns_servers", "show_file_extensions"]);
        assert_eq!(store.count(), 3);
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "overload_backup_test_{}_{}_{}",
                label,
                std::process::id(),
                seq
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn record_if_absent_persists_and_keeps_json_backwards_compatible() {
        let tmp = TempDir::new("compat");
        let path = tmp.path().join("backup.json");
        let legacy_json = r#"{
            "entries": {
                "legacy_tweak": {
                    "registry": [],
                    "services": [],
                    "tasks": [],
                    "original_power_guid": "381b4222-f694-41f0-9685-ff5bb260df2e"
                }
            }
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let mut store = BackupStore::load_from_path(path.clone());
        assert!(store.load_error().is_none());
        assert!(store.has_backup("legacy_tweak"));

        let mut bk = TweakBackup::default();
        bk.original_power_guid = Some("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c".to_string());
        store.record_if_absent("new_tweak", bk).unwrap();

        let raw = fs::read_to_string(&path).unwrap();
        let val: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let obj = val.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert!(obj.contains_key("entries"));

        let reloaded = BackupStore::load_from_path(path);
        assert!(reloaded.load_error().is_none());
        assert_eq!(reloaded.count(), 2);
        assert!(reloaded.has_backup("legacy_tweak"));
        assert!(reloaded.has_backup("new_tweak"));
    }

    #[test]
    fn record_if_absent_fails_and_rolls_back_memory_when_persist_fails() {
        let tmp = TempDir::new("persist_fail");
        let blocker = tmp.path().join("not_a_dir");
        fs::write(&blocker, "block").unwrap();
        let impossible_path = blocker.join("backup.json");

        let mut store = BackupStore {
            entries: BTreeMap::new(),
            storage_path: Some(impossible_path),
            load_error: None,
        };
        let res = store.record_if_absent("tweak_fail", TweakBackup::default());
        assert!(res.is_err());
        assert!(!store.has_backup("tweak_fail"));
        assert_eq!(store.count(), 0);
    }

    #[test]
    fn corrupted_backup_is_not_silently_overwritten() {
        let tmp = TempDir::new("corrupt");
        let path = tmp.path().join("backup.json");
        let corrupt = "{not valid json";
        fs::write(&path, corrupt).unwrap();

        let mut store = BackupStore::load_from_path(path.clone());
        assert!(store.load_error().is_some());
        assert!(store
            .record_if_absent("tweak_a", TweakBackup::default())
            .is_err());
        assert!(store.save().is_err());
        assert!(store.restore_entry("tweak_a").is_err());
        assert!(!store.has_backup("tweak_a"));
        assert_eq!(fs::read_to_string(&path).unwrap(), corrupt);
    }

    #[test]
    fn unreadable_backup_path_is_not_overwritten() {
        let tmp = TempDir::new("unreadable");
        let path = tmp.path().join("backup.json");
        fs::create_dir_all(&path).unwrap();

        let mut store = BackupStore::load_from_path(path.clone());
        assert!(store.load_error().is_some());
        assert!(store
            .record_if_absent("tweak_a", TweakBackup::default())
            .is_err());
        assert!(path.is_dir());
    }

    #[test]
    fn partial_rollback_retains_snapshot() {
        let tmp = TempDir::new("partial_rollback");
        let path = tmp.path().join("backup.json");
        let mut store = BackupStore::load_from_path(path.clone());
        store
            .record_if_absent("tweak_a", TweakBackup::default())
            .unwrap();

        let res = store.finalize_restore("tweak_a", vec!["reg restore failed".to_string()]);
        assert_eq!(res, Err("reg restore failed".to_string()));
        assert!(store.has_backup("tweak_a"));

        let reloaded = BackupStore::load_from_path(path);
        assert!(reloaded.has_backup("tweak_a"));
    }

    #[test]
    fn persistence_failure_during_restore_retains_snapshot() {
        let tmp = TempDir::new("restore_persist_fail");
        let path = tmp.path().join("backup.json");
        let mut store = BackupStore::load_from_path(path);
        store
            .record_if_absent("tweak_a", TweakBackup::default())
            .unwrap();

        let blocker = tmp.path().join("blocker");
        fs::write(&blocker, "x").unwrap();
        store.storage_path = Some(blocker.join("backup.json"));

        let res = store.finalize_restore("tweak_a", Vec::new());
        assert!(res.is_err());
        assert!(store.has_backup("tweak_a"));
    }

    #[test]
    fn power_plan_restore_verifies_command_outcome() {
        let guid = "381b4222-f694-41f0-9685-ff5bb260df2e";
        assert!(check_power_restore_output(
            guid,
            Ok(CmdOutput {
                success: true,
                stdout: String::new(),
                stderr: String::new(),
            })
        )
        .is_ok());
        assert_eq!(
            check_power_restore_output(
                guid,
                Ok(CmdOutput {
                    success: false,
                    stdout: String::new(),
                    stderr: "invalid scheme".to_string(),
                })
            ),
            Err("invalid scheme".to_string())
        );
        assert_eq!(
            check_power_restore_output(
                guid,
                Ok(CmdOutput {
                    success: false,
                    stdout: "scheme missing".to_string(),
                    stderr: String::new(),
                })
            ),
            Err("scheme missing".to_string())
        );
        let fallback = check_power_restore_output(
            guid,
            Ok(CmdOutput {
                success: false,
                stdout: String::new(),
                stderr: String::new(),
            }),
        )
        .unwrap_err();
        assert!(fallback.contains(guid));
        assert_eq!(
            check_power_restore_output(guid, Err("spawn failed".to_string())),
            Err("spawn failed".to_string())
        );
    }
}
