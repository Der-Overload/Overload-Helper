use crate::backup::{BackupStore, RegBackupEntry, ServiceBackupEntry, TaskBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, is_task_disabled, read_dword, read_registry_sddl, read_service_start,
    run_powershell, set_protected_service_start, set_task_enabled, snapshot_dword, start_service,
    stop_service, write_dword, Hive,
};

const RT_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows Defender\\Real-Time Protection";
const RT_POLICY_VALUES: &[&str] = &[
    "DisableRealtimeMonitoring",
    "DisableBehaviorMonitoring",
    "DisableIOAVProtection",
    "DisableOnAccessProtection",
    "DisableScanOnRealtimeEnable",
];

const REALTIME_KEY: &str = "disable_defender_realtime";
const SERVICES_KEY: &str = "disable_defender_services";
const TASKS_KEY: &str = "disable_defender_tasks";

const DEFENDER_SERVICES: &[(&str, u32)] = &[("WinDefend", 2), ("WdNisSvc", 3)];

const DEFENDER_TASK: &str = "\\Microsoft\\Windows\\Defender\\Scheduled Scan";
const DEFENDER_TASKS: &[&str] = &[
    "\\Microsoft\\Windows\\Defender\\Scheduled Scan",
    "\\Microsoft\\Windows\\Defender\\Windows Defender Cache Maintenance",
    "\\Microsoft\\Windows\\Defender\\Windows Defender Cleanup",
    "\\Microsoft\\Windows\\Defender\\Windows Defender Verification",
];

pub fn detect_realtime_disabled() -> bool {
    read_dword(Hive::Hklm, RT_POLICY, "DisableRealtimeMonitoring") == Some(1)
}

pub fn set_realtime_disabled(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for name in RT_POLICY_VALUES {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: RT_POLICY.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, RT_POLICY, name),
            });
        }
        backup.record_if_absent(REALTIME_KEY, bk)?;
        for name in RT_POLICY_VALUES {
            write_dword(Hive::Hklm, RT_POLICY, name, 1)?;
        }
        Ok(String::new())
    } else {
        for name in RT_POLICY_VALUES {
            delete_reg_value(Hive::Hklm, RT_POLICY, name)?;
        }
        Ok(String::new())
    }
}

pub fn detect_services_disabled() -> bool {
    read_service_start("WinDefend") == Some(4)
}

pub fn set_services_disabled(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for &(svc, default_start) in DEFENDER_SERVICES {
            let original_start = read_service_start(svc).unwrap_or(default_start);
            let original_sddl =
                read_registry_sddl(&format!("SYSTEM\\CurrentControlSet\\Services\\{}", svc));
            bk.services.push(ServiceBackupEntry {
                name: svc.to_string(),
                original_start,
                original_sddl,
                protected: true,
            });
        }
        backup.record_if_absent(SERVICES_KEY, bk)?;

        for &(svc, _) in DEFENDER_SERVICES {
            stop_service(svc);
        }
        for &(svc, _) in DEFENDER_SERVICES {
            set_protected_service_start(svc, 4)?;
        }
        Ok(String::new())
    } else {
        set_protected_service_start("WinDefend", 2)?;
        start_service("WinDefend");
        let _ = set_protected_service_start("WdNisSvc", 3);
        Ok(String::new())
    }
}

pub fn detect_tasks_disabled() -> bool {
    is_task_disabled(DEFENDER_TASK) == Some(true)
}

pub fn set_tasks_disabled(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for task in DEFENDER_TASKS {
            if let Some(disabled) = is_task_disabled(task) {
                bk.tasks.push(TaskBackupEntry {
                    path: task.to_string(),
                    originally_enabled: !disabled,
                });
            }
        }
        backup.record_if_absent(TASKS_KEY, bk)?;
        for task in DEFENDER_TASKS {
            let _ = set_task_enabled(task, false);
        }
        Ok(String::new())
    } else {
        for task in DEFENDER_TASKS {
            let _ = set_task_enabled(task, true);
        }
        Ok(String::new())
    }
}

pub fn ensure_self_exclusion() {
    if read_service_start("WinDefend") == Some(4) {
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return,
    };
    let path = exe.to_string_lossy().replace('\'', "''");
    let _ = run_powershell(&format!("Add-MpPreference -ExclusionPath '{}'", path));
}