use crate::backup::{
    BackupStore, RegBackupEntry, ServiceBackupEntry, TaskBackupEntry, TweakBackup,
};
use crate::system::exec::{
    delete_reg_value, is_task_disabled, read_dword, read_service_start, set_service_start,
    run_hidden_timeout, set_task_enabled, snapshot_dword, start_service, stop_service, write_dword, Hive,
};

const DATA_COLLECTION: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection";
const ADVERTISING_INFO: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\AdvertisingInfo";
const SYSTEM_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\System";
const SIUF_RULES: &str = "Software\\Microsoft\\Siuf\\Rules";

const TELEMETRY_TASKS: &[&str] = &[
    "\\Microsoft\\Windows\\Application Experience\\Microsoft Compatibility Appraiser",
    "\\Microsoft\\Windows\\Application Experience\\ProgramDataUpdater",
    "\\Microsoft\\Windows\\Customer Experience Improvement Program\\Consolidator",
    "\\Microsoft\\Windows\\Customer Experience Improvement Program\\UsbCeip",
];

pub fn detect_disable_telemetry() -> bool {
    let reg_off = read_dword(Hive::Hklm, DATA_COLLECTION, "AllowTelemetry") == Some(0);
    let diag_off = read_service_start("DiagTrack") == Some(4);
    reg_off && diag_off
}

pub fn set_disable_telemetry(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: DATA_COLLECTION.to_string(),
            name: "AllowTelemetry".to_string(),
            original: snapshot_dword(Hive::Hklm, DATA_COLLECTION, "AllowTelemetry"),
        });
        for &(svc, def_start) in &[("DiagTrack", 2u32), ("dmwappushservice", 3u32)] {
            bk.services.push(ServiceBackupEntry {
                name: svc.to_string(),
                original_start: read_service_start(svc).unwrap_or(def_start),
                original_sddl: None,
                protected: false,
            });
        }
        backup.record_if_absent("disable_telemetry", bk)?;

        write_dword(Hive::Hklm, DATA_COLLECTION, "AllowTelemetry", 0)?;
        stop_service("DiagTrack");
        stop_service("dmwappushservice");
        set_service_start("DiagTrack", 4)?;
        let _ = set_service_start("dmwappushservice", 4);
        Ok("Telemetry services and policy disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, DATA_COLLECTION, "AllowTelemetry")?;
        set_service_start("DiagTrack", 2)?;
        let _ = set_service_start("dmwappushservice", 3);
        start_service("DiagTrack");
        Ok("Telemetry restored".to_string())
    }
}

pub fn detect_disable_advertising_id() -> bool {
    read_dword(Hive::Hklm, ADVERTISING_INFO, "DisabledByGroupPolicy") == Some(1)
}

pub fn set_disable_advertising_id(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: ADVERTISING_INFO.to_string(),
            name: "DisabledByGroupPolicy".to_string(),
            original: snapshot_dword(Hive::Hklm, ADVERTISING_INFO, "DisabledByGroupPolicy"),
        });
        backup.record_if_absent("disable_advertising_id", bk)?;
        write_dword(Hive::Hklm, ADVERTISING_INFO, "DisabledByGroupPolicy", 1)?;
        Ok("Advertising ID disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, ADVERTISING_INFO, "DisabledByGroupPolicy")?;
        Ok("Advertising ID restored".to_string())
    }
}

pub fn detect_disable_activity_history() -> bool {
    read_dword(Hive::Hklm, SYSTEM_POLICY, "EnableActivityFeed") == Some(0)
        && read_dword(Hive::Hklm, SYSTEM_POLICY, "UploadUserActivities") == Some(0)
}

pub fn set_disable_activity_history(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    let names = [
        "EnableActivityFeed",
        "PublishUserActivities",
        "UploadUserActivities",
    ];
    if enable {
        let mut bk = TweakBackup::default();
        for name in names {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: SYSTEM_POLICY.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, SYSTEM_POLICY, name),
            });
        }
        backup.record_if_absent("disable_activity_history", bk)?;
        for name in names {
            write_dword(Hive::Hklm, SYSTEM_POLICY, name, 0)?;
        }
        Ok("Activity History disabled".to_string())
    } else {
        for name in names {
            delete_reg_value(Hive::Hklm, SYSTEM_POLICY, name)?;
        }
        Ok("Activity History restored".to_string())
    }
}

pub fn detect_disable_feedback() -> bool {
    read_dword(Hive::Hklm, DATA_COLLECTION, "DoNotShowFeedbackNotifications") == Some(1)
}

pub fn set_disable_feedback(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: DATA_COLLECTION.to_string(),
            name: "DoNotShowFeedbackNotifications".to_string(),
            original: snapshot_dword(
                Hive::Hklm,
                DATA_COLLECTION,
                "DoNotShowFeedbackNotifications",
            ),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: SIUF_RULES.to_string(),
            name: "NumberOfSIUFInPeriod".to_string(),
            original: snapshot_dword(Hive::Hkcu, SIUF_RULES, "NumberOfSIUFInPeriod"),
        });
        backup.record_if_absent("disable_feedback", bk)?;

        write_dword(Hive::Hklm, DATA_COLLECTION, "DoNotShowFeedbackNotifications", 1)?;
        write_dword(Hive::Hkcu, SIUF_RULES, "NumberOfSIUFInPeriod", 0)?;
        Ok("Feedback prompts disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, DATA_COLLECTION, "DoNotShowFeedbackNotifications")?;
        delete_reg_value(Hive::Hkcu, SIUF_RULES, "NumberOfSIUFInPeriod")?;
        Ok("Feedback prompts restored".to_string())
    }
}

fn task_status(output: &str, expected: usize) -> super::TweakStatus {
    use super::TweakStatus;
    let mut enabled = false;
    let mut disabled = false;
    if output.lines().count() != expected {
        return TweakStatus::Unverified;
    }
    for state in output.lines() {
        match state.trim() {
            "enabled" => enabled = true,
            "disabled" => disabled = true,
            "missing" => {}
            _ => return TweakStatus::Unverified,
        }
    }
    match (enabled, disabled) {
        (true, true) => TweakStatus::Partial,
        (true, false) => TweakStatus::Off,
        (false, true) => TweakStatus::On,
        (false, false) => TweakStatus::Unavailable,
    }
}

pub fn telemetry_tasks_status() -> super::TweakStatus {
    let paths = TELEMETRY_TASKS.iter().map(|path| format!("'{path}'")).collect::<Vec<_>>().join(",");
    let command = format!(r#"$ErrorActionPreference = 'Stop'
$schedule = New-Object -ComObject Schedule.Service
$schedule.Connect()
$folder = $schedule.GetFolder('\')
foreach ($path in @({paths})) {{
    try {{
        $task = $folder.GetTask($path)
        if ($task.Enabled -eq $false) {{ 'disabled' }}
        elseif ($task.Enabled -eq $true) {{ 'enabled' }}
        else {{ 'unknown' }}
    }} catch {{
        if ($_.Exception.HResult -in -2147024894,-2147024893) {{ 'missing' }}
        else {{ 'unknown' }}
    }}
}}"#);
    run_hidden_timeout(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", &command],
        std::time::Duration::from_secs(10),
    )
    .ok()
    .filter(|out| out.success)
    .map(|out| task_status(out.stdout.trim(), TELEMETRY_TASKS.len()))
    .unwrap_or(super::TweakStatus::Unverified)
}

pub fn set_disable_telemetry_tasks(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for &task in TELEMETRY_TASKS {
            if let Some(disabled) = is_task_disabled(task) {
                bk.tasks.push(TaskBackupEntry {
                    path: task.to_string(),
                    originally_enabled: !disabled,
                });
            }
        }
        backup.record_if_absent("disable_telemetry_tasks", bk)?;
        for &task in TELEMETRY_TASKS {
            let _ = set_task_enabled(task, false);
        }
        Ok("Telemetry tasks disabled".to_string())
    } else {
        for &task in TELEMETRY_TASKS {
            let _ = set_task_enabled(task, true);
        }
        Ok("Telemetry tasks restored".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::task_status;
    use crate::tweaks::TweakStatus::*;

    #[test]
    fn scheduled_task_check_requires_a_complete_read() {
        assert_eq!(task_status("disabled\r\nmissing", 2), On);
        assert_eq!(task_status("missing\nenabled", 2), Off);
        assert_eq!(task_status("disabled\nenabled", 2), Partial);
        assert_eq!(task_status("missing\nmissing", 2), Unavailable);
        assert_eq!(task_status("disabled", 2), Unverified);
        assert_eq!(task_status("disabled\nunknown", 2), Unverified);
        assert_eq!(task_status("", 2), Unverified);
    }
}
