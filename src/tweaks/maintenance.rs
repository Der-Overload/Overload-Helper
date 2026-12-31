use super::drivers::{system_tool, tool_failure, Failure, RestoreIssue};
use super::ActionIssue;
use crate::system::exec::{
    delete_reg_value, read_dword, run_powershell_timeout, run_process, write_dword, Hive, RunError,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DISM_TIMEOUT: Duration = Duration::from_secs(3 * 60 * 60);
const UPDATE_SERVICES: [&str; 2] = ["wuauserv", "BITS"];
const SERVICE_TIMEOUT: Duration = Duration::from_secs(45);
const RESTORE_TIMEOUT: Duration = Duration::from_secs(300);
const RESTORE_KEY: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore";
const RESTORE_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows NT\\SystemRestore";
const RESTORE_FREQUENCY: &str = "SystemRestorePointCreationFrequency";
const RESTORE_SCRIPT: &str = r#"$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
try {
  Enable-ComputerRestore -Drive ($env:SystemDrive + '\') -ErrorAction SilentlyContinue
  $description = 'Overload Optimizer ' + [Guid]::NewGuid().ToString('N')
  $result = ([wmiclass]'\\.\root\default:SystemRestore').CreateRestorePoint($description, 12, 100)
  $code = [int]$result.ReturnValue
  if ($code -ne 0) { 'CODE ' + $code; exit }
  $point = Get-ComputerRestorePoint | Where-Object Description -eq $description | Select-Object -First 1
  if ($point) { 'FOUND' } else { 'CODE MISSING' }
} catch {
  'CODE ' + ('0x{0:X8}' -f $_.Exception.HResult)
}"#;

fn clean_directory_contents(dir: &Path) -> (u64, u64) {
    let mut freed_bytes: u64 = 0;
    let mut removed_items: u64 = 0;

    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            let size = dir_size(&path);
            if fs::remove_dir_all(&path).is_ok() {
                freed_bytes = freed_bytes.saturating_add(size);
                removed_items += 1;
            }
        } else if let Ok(meta) = entry.metadata() {
            let size = meta.len();
            if fs::remove_file(&path).is_ok() {
                freed_bytes = freed_bytes.saturating_add(size);
                removed_items += 1;
            }
        }
    }
    (freed_bytes, removed_items)
}

fn dir_size(dir: &Path) -> u64 {
    let mut total: u64 = 0;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            total = total.saturating_add(dir_size(&path));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

fn format_size(bytes: u64) -> String {
    let mb = (bytes as f64) / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{:.1} MB", mb)
    }
}

pub fn clean_temp_files() -> String {
    let mut total_bytes: u64 = 0;
    let mut total_items: u64 = 0;

    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let mut targets = Vec::new();
    if let Ok(user_temp) = std::env::var("TEMP") {
        targets.push(PathBuf::from(user_temp));
    }
    targets.push(PathBuf::from(sys_root).join("Temp"));

    for target in targets {
        let (b, c) = clean_directory_contents(&target);
        total_bytes = total_bytes.saturating_add(b);
        total_items += c;
    }

    format!("{} ({})", format_size(total_bytes), total_items)
}

fn update_service_states() -> Result<[bool; 2], ActionIssue> {
    let script = format!(
        r#"$ErrorActionPreference = 'Stop'
foreach ($name in '{}','{}') {{
  $s = Get-Service -Name $name
  if ($s.Status -eq 'Running' -and ($s.StartType -notin 'Manual','Automatic' -or -not $s.CanStop)) {{ throw $name }}
  $s.Status.ToString()
}}"#,
        UPDATE_SERVICES[0], UPDATE_SERVICES[1]
    );
    let out = run_powershell_timeout(&script, SERVICE_TIMEOUT)
        .map_err(|_| ActionIssue::UpdateCacheFailed)?;
    if !out.success || !out.stderr.is_empty() {
        return Err(ActionIssue::UpdateCacheFailed);
    }
    parse_service_states(&out.stdout)
}

fn parse_service_states(output: &str) -> Result<[bool; 2], ActionIssue> {
    let mut lines = output.lines().map(str::trim);
    let mut states = [false; 2];
    for state in &mut states {
        *state = match lines.next() {
            Some("Running") => true,
            Some("Stopped") => false,
            _ => return Err(ActionIssue::UpdateCacheFailed),
        };
    }
    if lines.next().is_some() {
        return Err(ActionIssue::UpdateCacheFailed);
    }
    Ok(states)
}

fn set_update_service_running(name: &str, running: bool) -> bool {
    let (command, target) = if running {
        ("Start-Service", "Running")
    } else {
        ("Stop-Service", "Stopped")
    };
    let script = format!(
        r#"$ErrorActionPreference = 'Stop'
$s = Get-Service -Name '{name}'
$limit = [TimeSpan]::FromSeconds(30)
if ($s.Status -eq 'StopPending') {{ $s.WaitForStatus('Stopped', $limit) }}
if ($s.Status -ne '{target}') {{ {command} -InputObject $s -WarningAction SilentlyContinue }}
$s.WaitForStatus('{target}', $limit)
$s.Status.ToString()"#
    );
    run_powershell_timeout(&script, SERVICE_TIMEOUT).is_ok_and(|out| {
        out.success && out.stderr.is_empty() && out.stdout.trim() == target
    })
}

fn with_update_services_stopped(
    mut states: impl FnMut() -> Result<[bool; 2], ActionIssue>,
    mut set_running: impl FnMut(&str, bool) -> bool,
    clean: impl FnOnce() -> Result<String, ActionIssue>,
) -> Result<String, ActionIssue> {
    let initial = states()?;
    let mut restart = [false; 2];
    let result = (|| {
        for (i, name) in UPDATE_SERVICES.into_iter().enumerate() {
            if initial[i] {
                restart[i] = true;
                if !set_running(name, false) {
                    return Err(ActionIssue::UpdateCacheFailed);
                }
            }
        }
        if states()? != [false; 2] {
            return Err(ActionIssue::UpdateCacheFailed);
        }
        clean()
    })();
    for _ in 0..2 {
        for (i, name) in UPDATE_SERVICES.into_iter().enumerate().rev() {
            if restart[i] {
                restart[i] = !set_running(name, true);
            }
        }
        if let Ok(current) = states() {
            if current == initial && !restart.contains(&true) {
                return result;
            }
            for i in 0..UPDATE_SERVICES.len() {
                restart[i] |= initial[i] && !current[i];
            }
        }
    }
    Err(ActionIssue::UpdateCacheFailed)
}

pub fn clean_update_cache() -> Result<String, ActionIssue> {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let target = PathBuf::from(sys_root).join("SoftwareDistribution\\Download");
    with_update_services_stopped(update_service_states, set_update_service_running, || {
        let (bytes, items) = clean_directory_contents(&target);
        match fs::read_dir(&target).map(|mut entries| entries.next()) {
            Ok(None) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err(ActionIssue::UpdateCacheFailed),
        }
        Ok(format!("{} ({})", format_size(bytes), items))
    })
}

#[cfg(target_os = "windows")]
pub fn empty_recycle_bin() -> Result<String, ActionIssue> {
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
    };

    let hr = unsafe {
        SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    recycle_bin_outcome(hr)
}

fn recycle_bin_outcome(hr: i32) -> Result<String, ActionIssue> {
    if hr == 0 {
        Ok(String::new())
    } else {
        Err(ActionIssue::RecycleBinFailed(hr))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn empty_recycle_bin() -> Result<String, ActionIssue> {
    Ok(String::new())
}

fn run_issue(error: RunError) -> ActionIssue {
    match error {
        RunError::Timeout(_) | RunError::Cancelled(_) => ActionIssue::Timeout,
        RunError::Start(program, _) | RunError::Wait(program, _) => ActionIssue::ToolStartFailed(
            Path::new(&program)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or(program),
        ),
    }
}

pub fn cleanup_winsxs() -> Result<String, ActionIssue> {
    let (code, _) = run_process(
        "dism.exe",
        &["/Online", "/Cleanup-Image", "/StartComponentCleanup"],
        false,
        DISM_TIMEOUT,
        None,
    )
    .map_err(run_issue)?;
    if code == 0 {
        Ok(String::new())
    } else {
        Err(ActionIssue::ComponentCleanupFailed(code))
    }
}

pub fn create_restore_point() -> Result<String, ActionIssue> {
    if read_dword(Hive::Hklm, RESTORE_POLICY, "DisableSR") == Some(1) {
        return Err(ActionIssue::RestorePoint(RestoreIssue::DisabledByPolicy));
    }
    let previous = read_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY);
    let overridden = previous != Some(0)
        && write_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY, 0).is_ok();
    let result = run_process(
        &system_tool("WindowsPowerShell\\v1.0\\powershell.exe"),
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            RESTORE_SCRIPT,
        ],
        true,
        RESTORE_TIMEOUT,
        None,
    );
    let rolled_back = !overridden
        || match previous {
            Some(value) => write_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY, value),
            None => delete_reg_value(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY),
        }
        .is_ok();
    let created = restore_point_outcome(result);
    match (created, rolled_back) {
        (Ok(()), true) => Ok(String::new()),
        (Err(issue), true) => Err(ActionIssue::RestorePoint(issue)),
        (created, false) => Err(ActionIssue::RestoreFrequencyKept(created.err())),
    }
}

fn restore_point_outcome(result: Result<(i32, String), RunError>) -> Result<(), RestoreIssue> {
    let (code, output) = result.map_err(|error| match error {
        RunError::Timeout(_) | RunError::Cancelled(_) => RestoreIssue::TimedOut,
        other => RestoreIssue::Failed(Failure::from(other)),
    })?;
    if output.lines().any(|line| line.trim() == "FOUND") {
        return Ok(());
    }
    let tag = output
        .lines()
        .find_map(|line| line.trim().strip_prefix("CODE "))
        .map(str::trim);
    Err(match tag {
        Some(tag) => restore_issue(tag),
        None => RestoreIssue::Failed(tool_failure("PowerShell", code, &output)),
    })
}

fn restore_issue(code: &str) -> RestoreIssue {
    match code.to_ascii_uppercase().as_str() {
        "1058" | "0X80070422" => RestoreIssue::Disabled,
        "112" | "0X80070070" => RestoreIssue::LowDisk,
        "1460" => RestoreIssue::TimedOut,
        "MISSING" => RestoreIssue::NotCreated,
        _ => RestoreIssue::Failed(Failure::Windows(code.replace("0X", "0x"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recycle_bin_requires_s_ok() {
        assert_eq!(recycle_bin_outcome(0), Ok(String::new()));
        for hr in [0x8000_ffff_u32 as i32, 0x8007_0005_u32 as i32, 1] {
            assert_eq!(recycle_bin_outcome(hr), Err(ActionIssue::RecycleBinFailed(hr)));
        }
    }

    #[test]
    fn cache_requires_two_stable_service_states() {
        assert_eq!(parse_service_states("Stopped\r\nRunning"), Ok([false, true]));
        for output in ["", "Running", "Paused\nStopped", "Running\nStopPending", "Running\nStopped\nStopped"] {
            assert_eq!(parse_service_states(output), Err(ActionIssue::UpdateCacheFailed));
        }
    }

    #[test]
    fn cache_only_restarts_services_that_were_running() {
        for initial in [[false, false], [true, false], [false, true], [true, true]] {
            let mut states = [initial, [false; 2], initial].into_iter();
            let mut calls = Vec::new();
            let result = with_update_services_stopped(
                || Ok(states.next().unwrap()),
                |name, running| {
                    calls.push((name.to_owned(), running));
                    true
                },
                || Ok("done".to_string()),
            );
            assert_eq!(result, Ok("done".to_string()));
            for (name, running) in UPDATE_SERVICES.into_iter().zip(initial) {
                let changes: Vec<_> = calls.iter().filter(|(n, _)| n == name).map(|c| c.1).collect();
                assert_eq!(changes, if running { vec![false, true] } else { vec![] });
            }
        }
    }

    #[test]
    fn partial_stop_failure_skips_cleanup_and_attempts_both_restarts() {
        let mut calls = Vec::new();
        let result = with_update_services_stopped(
            || Ok([true; 2]),
            |name, running| {
                calls.push((name.to_owned(), running));
                running || name != "BITS"
            },
            || panic!("cleanup must not run"),
        );
        assert_eq!(result, Err(ActionIssue::UpdateCacheFailed));
        assert_eq!(calls.len(), 4);
        assert_eq!(calls[2], ("BITS".to_string(), true));
        assert_eq!(calls[3], ("wuauserv".to_string(), true));
    }

    #[test]
    fn failed_cleanup_still_restores_services_and_retries_start() {
        let mut states = [[true; 2], [false; 2], [true, false], [true; 2]].into_iter();
        let mut starts = Vec::new();
        let result = with_update_services_stopped(
            || Ok(states.next().unwrap()),
            |name, running| {
                if running {
                    starts.push(name.to_owned());
                    return starts.len() != 1;
                }
                true
            },
            || Err(ActionIssue::UpdateCacheFailed),
        );
        assert_eq!(result, Err(ActionIssue::UpdateCacheFailed));
        assert_eq!(starts, ["BITS", "wuauserv", "BITS"]);
    }

    #[test]
    fn unconfirmed_restart_does_not_report_cache_success() {
        let mut states = [[true, false], [false; 2], [false; 2], [false; 2]].into_iter();
        let mut starts = 0;
        let result = with_update_services_stopped(
            || Ok(states.next().unwrap()),
            |name, running| {
                assert_eq!(name, "wuauserv");
                if running {
                    starts += 1;
                }
                true
            },
            || Ok("done".to_string()),
        );
        assert_eq!(result, Err(ActionIssue::UpdateCacheFailed));
        assert_eq!(starts, 2);
    }
}
