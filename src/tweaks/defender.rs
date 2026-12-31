use crate::backup::{
    BackupStore, QuarantinedFileEntry, RegBackupEntry, RegExportBackupEntry, TaskBackupEntry,
    TweakBackup,
};
use crate::config::AppSettings;
use crate::system::exec::{
    append_pending_rename, cancel_pending_rename, delete_reg_tree, delete_reg_value,
    enable_process_privileges, is_task_disabled, pending_rename_sources, read_dword, read_string,
    reg_export_key, reg_key_exists, run_hidden_timeout, set_task_enabled, snapshot_dword,
    snapshot_string, write_dword, Hive,
};
use crate::tweaks::{TweakIssue, TweakStatus};
use serde::Deserialize;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ProtectionStatus {
    pub antivirus_enabled: Option<bool>,
    pub real_time_protection_enabled: Option<bool>,
    pub is_tamper_protected: Option<bool>,
}

pub fn status() -> ProtectionStatus {
    let command = "Get-MpComputerStatus -ErrorAction Stop | Select-Object AntivirusEnabled, RealTimeProtectionEnabled, IsTamperProtected | ConvertTo-Json -Compress";
    let parsed = run_hidden_timeout(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", command],
        Duration::from_secs(10),
    )
    .ok()
    .filter(|out| out.success)
    .and_then(|out| serde_json::from_str::<ProtectionStatus>(out.stdout.trim()).ok());
    if let Some(status) = parsed {
        return status;
    }
    let tamper = Some(tamper_protection_enabled());
    if full_removal_status() == TweakStatus::On {
        return ProtectionStatus {
            antivirus_enabled: Some(false),
            real_time_protection_enabled: Some(false),
            is_tamper_protected: tamper,
        };
    }
    ProtectionStatus {
        is_tamper_protected: tamper,
        ..ProtectionStatus::default()
    }
}

fn tamper_protection_enabled() -> bool {
    matches!(
        read_dword(
            Hive::Hklm,
            "SOFTWARE\\Microsoft\\Windows Defender\\Features",
            "TamperProtection"
        ),
        Some(1) | Some(5)
    )
}

const DEFENDER_ROOT_KEY: &str = "SOFTWARE\\Microsoft\\Windows Defender";
const DEFENDER_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows Defender";
const DEFENDER_RT_POLICY: &str =
    "SOFTWARE\\Policies\\Microsoft\\Windows Defender\\Real-Time Protection";
const DEFENDER_SPYNET_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows Defender\\Spynet";
const DEFENDER_SIGNATURE_POLICY: &str =
    "SOFTWARE\\Policies\\Microsoft\\Windows Defender\\Signature Updates";
const DEFENDER_NOTIFY_POLICY: &str =
    "SOFTWARE\\Policies\\Microsoft\\Windows Defender Security Center\\Notifications";
const DEFENDER_TRAY_POLICY: &str =
    "SOFTWARE\\Policies\\Microsoft\\Windows Defender Security Center\\Systray";
const SECURITY_TOAST_SETTINGS: &str =
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings\\Windows.SystemToast.SecurityAndMaintenance";
const RUN_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";
const CI_POLICY: &str = "SYSTEM\\CurrentControlSet\\Control\\CI\\Policy";

pub(crate) const REMOVE_DEFENDER_KEY: &str = "remove_defender_full";
const QUARANTINE_SUFFIX: &str = ".overload_off";

const REMOVE_SHELL_KEYS: &[&str] = &[
    "SOFTWARE\\Classes\\Directory\\shellex\\ContextMenuHandlers\\EPP",
    "SOFTWARE\\Classes\\Drive\\shellex\\ContextMenuHandlers\\EPP",
    "SOFTWARE\\Classes\\*\\shellex\\ContextMenuHandlers\\EPP",
];

const REMOVE_TASKS: &[&str] = &[
    "\\Microsoft\\Windows\\Windows Defender\\Windows Defender Cache Maintenance",
    "\\Microsoft\\Windows\\Windows Defender\\Windows Defender Cleanup",
    "\\Microsoft\\Windows\\Windows Defender\\Windows Defender Scheduled Scan",
    "\\Microsoft\\Windows\\Windows Defender\\Windows Defender Verification",
    "\\Microsoft\\Windows\\ExploitGuard\\ExploitGuard MDM policy Refresh",
];

const DRIVER_FILES: &[&str] = &[
    "WdFilter.sys",
    "WdBoot.sys",
    "WdNisDrv.sys",
    "WdDevFlt.sys",
    "WdAiNisDrv.sys",
];

const REMOVE_POLICY_VALUES: &[(Hive, &str, &str, u32)] = &[
    (Hive::Hklm, DEFENDER_POLICY, "DisableAntiSpyware", 1),
    (Hive::Hklm, DEFENDER_POLICY, "DisableRoutinelyTakingAction", 1),
    (Hive::Hklm, DEFENDER_POLICY, "ServiceKeepAlive", 0),
    (Hive::Hklm, DEFENDER_POLICY, "AllowFastServiceStartup", 0),
    (Hive::Hklm, DEFENDER_POLICY, "DisableLocalAdminMerge", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableRealtimeMonitoring", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableBehaviorMonitoring", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableIOAVProtection", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableOnAccessProtection", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableScanOnRealtimeEnable", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableIntrusionPreventionSystem", 1),
    (Hive::Hklm, DEFENDER_RT_POLICY, "DisableRawWriteNotification", 1),
    (Hive::Hklm, DEFENDER_SPYNET_POLICY, "SpynetReporting", 0),
    (Hive::Hklm, DEFENDER_SPYNET_POLICY, "SubmitSamplesConsent", 2),
    (Hive::Hklm, DEFENDER_SPYNET_POLICY, "DisableBlockAtFirstSeen", 1),
    (Hive::Hklm, DEFENDER_SIGNATURE_POLICY, "DisableScanOnUpdate", 1),
    (Hive::Hklm, DEFENDER_SIGNATURE_POLICY, "UpdateOnStartUp", 0),
    (Hive::Hklm, DEFENDER_SIGNATURE_POLICY, "RealtimeSignatureDelivery", 0),
    (Hive::Hklm, DEFENDER_SIGNATURE_POLICY, "DisableScheduledSignatureUpdateOnBattery", 1),
    (Hive::Hklm, DEFENDER_NOTIFY_POLICY, "DisableNotifications", 1),
    (Hive::Hklm, DEFENDER_NOTIFY_POLICY, "DisableEnhancedNotifications", 1),
    (Hive::Hklm, DEFENDER_TRAY_POLICY, "HideSystray", 1),
    (Hive::Hkcu, SECURITY_TOAST_SETTINGS, "Enabled", 0),
    (Hive::Hklm, CI_POLICY, "VerifiedAndReputablePolicyState", 0),
];

pub(crate) fn log_details(stage: &str, details: &[String]) {
    if details.is_empty() {
        return;
    }
    let dir = AppSettings::app_data_dir().join("logs");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("defender.log");
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 262_144) {
        let old = dir.join("defender.old.log");
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(&path, &old);
    }
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let mut time = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut time) };
    let _ = writeln!(
        file,
        "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] {}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond, stage
    );
    for line in details {
        let capped: String = line.chars().take(2048).collect();
        let _ = writeln!(file, "  {capped}");
    }
}

fn env_path(key: &str, fallback: &str) -> PathBuf {
    std::env::var_os(key)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(fallback))
}

fn system_root() -> PathBuf {
    env_path("SystemRoot", "C:\\Windows")
}

fn program_files() -> PathBuf {
    env_path("ProgramFiles", "C:\\Program Files")
}

fn program_files_x86() -> PathBuf {
    env_path("ProgramFiles(x86)", "C:\\Program Files (x86)")
}

fn program_data() -> PathBuf {
    env_path("ProgramData", "C:\\ProgramData")
}

fn defender_install_location() -> Option<PathBuf> {
    read_string(Hive::Hklm, DEFENDER_ROOT_KEY, "InstallLocation")
        .map(|value| value.trim().trim_end_matches('\\').to_string())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
}

fn collect_engine_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<_> = entries.filter_map(Result::ok).collect();
    items.sort_by_key(|entry| entry.file_name());
    for entry in items {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_engine_files(&path, out);
        } else if file_type.is_file() {
            let wanted = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("dll")
                });
            if wanted {
                out.push(path);
            }
        }
    }
}

fn defender_target_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Some(location) = defender_install_location() {
        collect_engine_files(&location, &mut files);
    } else {
        let platform = program_data().join("Microsoft\\Windows Defender\\Platform");
        if let Ok(entries) = std::fs::read_dir(&platform) {
            let mut dirs: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
            dirs.sort();
            for dir in dirs {
                if dir.is_dir() {
                    collect_engine_files(&dir, &mut files);
                }
            }
        }
    }
    collect_engine_files(&program_files().join("Windows Defender"), &mut files);
    collect_engine_files(
        &program_files().join("Windows Defender Advanced Threat Protection"),
        &mut files,
    );
    collect_engine_files(&program_files_x86().join("Windows Defender"), &mut files);
    let drivers = system_root().join("System32\\drivers");
    let wd_drivers = drivers.join("wd");
    for &name in DRIVER_FILES {
        for dir in [&wd_drivers, &drivers] {
            let path = dir.join(name);
            if path.is_file() {
                files.push(path);
            }
        }
    }
    for name in ["WdBoot.sys", "WdFilter.sys"] {
        let path = system_root().join("ELAMBKUP").join(name);
        if path.is_file() {
            files.push(path);
        }
    }
    let mut seen = HashSet::new();
    files.retain(|path| seen.insert(path.to_string_lossy().to_lowercase()));
    files
}

fn quarantine_path(original: &Path) -> PathBuf {
    let mut name = original.as_os_str().to_os_string();
    name.push(QUARANTINE_SUFFIX);
    PathBuf::from(name)
}

fn path_is_removed(path: &Path, pending: &[String]) -> bool {
    if !path.exists() {
        return true;
    }
    let key = path.to_string_lossy().replace('/', "\\").to_lowercase();
    pending.iter().any(|entry| entry == &key)
}

pub fn full_removal_status() -> TweakStatus {
    let pending = pending_rename_sources();
    let engine_location_gone = defender_install_location()
        .is_none_or(|location| path_is_removed(&location.join("MsMpEng.exe"), &pending));
    let drivers = system_root().join("System32\\drivers");
    let wd_drivers = drivers.join("wd");
    let wdfilter_gone = [wd_drivers.join("WdFilter.sys"), drivers.join("WdFilter.sys")]
        .iter()
        .all(|path| path_is_removed(path, &pending));
    let wdboot_gone = [
        wd_drivers.join("WdBoot.sys"),
        drivers.join("WdBoot.sys"),
        system_root().join("ELAMBKUP\\WdBoot.sys"),
    ]
    .iter()
    .all(|path| path_is_removed(path, &pending));
    let checks = [
        path_is_removed(&program_files().join("Windows Defender\\MsMpEng.exe"), &pending)
            && engine_location_gone,
        wdfilter_gone,
        wdboot_gone,
    ];
    let done = checks.iter().filter(|done| **done).count();
    if done == 0 {
        TweakStatus::Off
    } else if done == checks.len() {
        TweakStatus::On
    } else {
        TweakStatus::Partial
    }
}

fn export_label(subpath: &str) -> String {
    subpath
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn build_removal_backup() -> Result<TweakBackup, String> {
    let backup_dir = AppSettings::app_data_dir().join("defender_backup");
    std::fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Backup folder {}: {}", backup_dir.display(), e))?;
    let mut bk = TweakBackup::default();
    let keys: Vec<&str> = REMOVE_SHELL_KEYS
        .iter()
        .copied()
        .filter(|sub| reg_key_exists(Hive::Hklm, sub))
        .collect();
    for (index, sub) in keys.iter().enumerate() {
        let file = backup_dir.join(format!("{:02}_{}.reg", index + 1, export_label(sub)));
        reg_export_key(sub, &file)?;
        bk.removed_reg_keys.push(RegExportBackupEntry {
            reg_path: format!("HKLM\\{}", sub),
            export_file: file.to_string_lossy().into_owned(),
        });
    }
    for &(hive, path, name, _) in REMOVE_POLICY_VALUES {
        bk.registry.push(RegBackupEntry {
            hive,
            path: path.to_string(),
            name: name.to_string(),
            original: snapshot_dword(hive, path, name),
        });
    }
    bk.registry.push(RegBackupEntry {
        hive: Hive::Hklm,
        path: RUN_KEY.to_string(),
        name: "SecurityHealth".to_string(),
        original: snapshot_string(Hive::Hklm, RUN_KEY, "SecurityHealth"),
    });
    for &task in REMOVE_TASKS {
        if let Some(disabled) = is_task_disabled(task) {
            bk.tasks.push(TaskBackupEntry {
                path: task.to_string(),
                originally_enabled: !disabled,
            });
        }
    }
    for original in defender_target_files() {
        bk.quarantined_files.push(QuarantinedFileEntry {
            quarantined: quarantine_path(&original).to_string_lossy().into_owned(),
            original: original.to_string_lossy().into_owned(),
        });
    }
    bk.services_to_start = vec![
        "WinDefend".to_string(),
        "wscsvc".to_string(),
        "SecurityHealthService".to_string(),
    ];
    Ok(bk)
}

fn reconcile_plan(plan: &mut TweakBackup) -> bool {
    let mut changed = false;
    let known: HashSet<String> = plan
        .quarantined_files
        .iter()
        .map(|entry| entry.original.replace('/', "\\").to_lowercase())
        .collect();
    for original in defender_target_files() {
        let key = original.to_string_lossy().replace('/', "\\").to_lowercase();
        if !known.contains(&key) {
            plan.quarantined_files.push(QuarantinedFileEntry {
                quarantined: quarantine_path(&original).to_string_lossy().into_owned(),
                original: original.to_string_lossy().into_owned(),
            });
            changed = true;
        }
    }
    for &task in REMOVE_TASKS {
        if plan.tasks.iter().any(|entry| entry.path.eq_ignore_ascii_case(task)) {
            continue;
        }
        if let Some(disabled) = is_task_disabled(task) {
            plan.tasks.push(TaskBackupEntry {
                path: task.to_string(),
                originally_enabled: !disabled,
            });
            changed = true;
        }
    }
    changed
}

fn quarantine_file(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(meta) = std::fs::metadata(src) {
        let mut permissions = meta.permissions();
        if permissions.readonly() {
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(src, permissions);
        }
    }
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    append_pending_rename(src, dst)?;
    let key = src.to_string_lossy().replace('/', "\\").to_lowercase();
    if pending_rename_sources().iter().any(|source| source == &key) {
        Ok(())
    } else {
        Err("restart rename was not registered".to_string())
    }
}

pub fn restore_quarantined_files(entries: &[QuarantinedFileEntry]) -> Vec<String> {
    enable_process_privileges();
    let mut errors = Vec::new();
    for entry in entries {
        let original = PathBuf::from(entry.original.as_str());
        let quarantined = PathBuf::from(entry.quarantined.as_str());
        if quarantined.is_file() {
            if let Err(err) = cancel_pending_rename(&original, &quarantined) {
                errors.push(err);
            }
            if let Some(parent) = original.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Err(err) = std::fs::rename(&quarantined, &original) {
                errors.push(format!("Could not restore {}: {}", entry.original, err));
            }
        } else if original.is_file() {
            if let Err(err) = cancel_pending_rename(&original, &quarantined) {
                errors.push(err);
            }
        } else {
            log_details("restore missing file", &[entry.original.clone()]);
        }
    }
    errors
}

fn remove_defender(backup: &mut BackupStore) -> Result<String, TweakIssue> {
    if tamper_protection_enabled() {
        return Err(TweakIssue::DefenderTamper);
    }
    if let Some(error) = backup.load_error() {
        log_details("backup unavailable", &[error.to_string()]);
        return Err(TweakIssue::DefenderBackupFailed);
    }
    let plan = match backup.entries.get(REMOVE_DEFENDER_KEY).cloned() {
        Some(mut existing) => {
            if reconcile_plan(&mut existing) {
                let previous = backup
                    .entries
                    .insert(REMOVE_DEFENDER_KEY.to_string(), existing.clone());
                if let Err(error) = backup.save() {
                    match previous {
                        Some(prev) => {
                            backup.entries.insert(REMOVE_DEFENDER_KEY.to_string(), prev);
                        }
                        None => {
                            backup.entries.remove(REMOVE_DEFENDER_KEY);
                        }
                    }
                    log_details("backup update failed", &[error]);
                    return Err(TweakIssue::DefenderBackupFailed);
                }
            }
            existing
        }
        None => {
            if full_removal_status() != TweakStatus::Off {
                return Err(TweakIssue::DefenderBackupMissing);
            }
            let fresh = match build_removal_backup() {
                Ok(fresh) => fresh,
                Err(detail) => {
                    log_details("backup build failed", &[detail]);
                    return Err(TweakIssue::DefenderBackupFailed);
                }
            };
            if let Err(error) = backup.record_if_absent(REMOVE_DEFENDER_KEY, fresh.clone()) {
                for entry in &fresh.removed_reg_keys {
                    let _ = std::fs::remove_file(&entry.export_file);
                }
                log_details("backup save failed", &[error]);
                return Err(TweakIssue::DefenderBackupFailed);
            }
            fresh
        }
    };

    enable_process_privileges();
    let mut failed = 0usize;
    let mut log_lines: Vec<String> = Vec::new();

    for entry in &plan.removed_reg_keys {
        let Some(sub) = entry.reg_path.strip_prefix("HKLM\\") else {
            continue;
        };
        if !sub.starts_with("SOFTWARE\\Classes\\") {
            continue;
        }
        if reg_key_exists(Hive::Hklm, sub) {
            if let Err(err) = delete_reg_tree(Hive::Hklm, sub) {
                log_lines.push(format!("delete key {}: {}", sub, err));
                failed += 1;
            }
        }
    }

    for &(hive, path, name, value) in REMOVE_POLICY_VALUES {
        if let Err(err) = write_dword(hive, path, name, value) {
            log_lines.push(format!("policy {}\\{}: {}", path, name, err));
            failed += 1;
        }
    }
    if let Err(err) = delete_reg_value(Hive::Hklm, RUN_KEY, "SecurityHealth") {
        log_lines.push(format!("run value: {}", err));
        failed += 1;
    }
    let _ = run_hidden_timeout("CiTool.exe", &["-r"], Duration::from_secs(15));

    for entry in &plan.quarantined_files {
        let src = Path::new(&entry.original);
        if !src.is_file() {
            continue;
        }
        if let Err(err) = quarantine_file(src, Path::new(&entry.quarantined)) {
            log_lines.push(format!("file {}: {}", entry.original, err));
            failed += 1;
        }
    }

    for task in &plan.tasks {
        if is_task_disabled(&task.path).is_some() {
            if let Err(err) = set_task_enabled(&task.path, false) {
                log_lines.push(format!("task {}: {}", task.path, err));
                failed += 1;
            }
        }
    }

    let smart_app_control_off = read_dword(Hive::Hklm, CI_POLICY, "VerifiedAndReputablePolicyState") == Some(0);
    if !smart_app_control_off {
        log_lines.push("Smart App Control value was not set to 0".to_string());
        failed += 1;
    }
    if full_removal_status() == TweakStatus::On && smart_app_control_off {
        if !log_lines.is_empty() {
            log_details("remove finished with warnings", &log_lines);
        }
        Ok(String::new())
    } else {
        log_lines.push(format!("entries={} failed={}", plan.quarantined_files.len(), failed));
        log_details("remove incomplete", &log_lines);
        if failed == 0 {
            Err(TweakIssue::DefenderIncomplete)
        } else {
            Err(TweakIssue::DefenderPartial)
        }
    }
}

pub fn set_full_removal(enable: bool, backup: &mut BackupStore) -> Result<String, TweakIssue> {
    if !enable {
        return Err(TweakIssue::DefenderBackupMissing);
    }
    remove_defender(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_fields_never_appear_disabled_or_enabled() {
        let state: ProtectionStatus = serde_json::from_str(
            r#"{"AntivirusEnabled":true,"RealTimeProtectionEnabled":false}"#,
        ).unwrap();
        assert_eq!(state.antivirus_enabled, Some(true));
        assert_eq!(state.real_time_protection_enabled, Some(false));
        assert_eq!(state.is_tamper_protected, None);
    }
}
