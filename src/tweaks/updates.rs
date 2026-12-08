use crate::backup::{
    BackupStore, RegBackupEntry, ServiceBackupEntry, TaskBackupEntry, TweakBackup,
};
use crate::system::exec::{
    delete_reg_value, is_task_disabled, read_dword, read_registry_sddl, read_service_start,
    read_string, run_powershell, set_protected_service_start, set_service_start, set_task_enabled,
    snapshot_dword, snapshot_string, start_service, stop_service, write_dword, write_string, Hive,
};

const WU_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate";
const WU_AU_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU";
const WU_UX_SETTINGS: &str = "SOFTWARE\\Microsoft\\WindowsUpdate\\UX\\Settings";

const PAUSE_TIME_KEYS: &[&str] = &[
    "PauseUpdatesStartTime",
    "PauseUpdatesExpiryTime",
    "PauseFeatureUpdatesStartTime",
    "PauseFeatureUpdatesEndTime",
    "PauseQualityUpdatesStartTime",
    "PauseQualityUpdatesEndTime",
];

const WU_TASKS: &[&str] = &[
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Schedule Scan",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Schedule Scan Static Task",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\USO_UxBroker",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Reboot",
    "\\Microsoft\\Windows\\WaaSMedic\\PerformRemediation",
];

pub fn detect_safe_pause() -> bool {
    if detect_full_block() {
        return false;
    }
    let has_expiry = read_string(Hive::Hklm, WU_UX_SETTINGS, "PauseUpdatesExpiryTime")
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let policy_off = read_dword(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate") == Some(1);
    has_expiry || policy_off
}

fn utc_pause_bounds() -> (String, String) {
    let script = "$n=[DateTime]::UtcNow; Write-Output ($n.ToString('yyyy-MM-ddTHH:mm:ssZ') + '|' + $n.AddDays(3650).ToString('yyyy-MM-ddTHH:mm:ssZ'))";
    if let Ok(out) = run_powershell(script) {
        if let Some((start, end)) = out.stdout.trim().split_once('|') {
            if !start.is_empty() && !end.is_empty() {
                return (start.to_string(), end.to_string());
            }
        }
    }
    (
        "2026-01-01T00:00:00Z".to_string(),
        "2036-01-01T00:00:00Z".to_string(),
    )
}

pub fn set_safe_pause(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for (path, name) in [
            (WU_AU_POLICY, "NoAutoUpdate"),
            (WU_AU_POLICY, "AUOptions"),
            (WU_UX_SETTINGS, "FlightSettingsMaxPauseDays"),
        ] {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: path.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, path, name),
            });
        }
        for &name in PAUSE_TIME_KEYS {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: WU_UX_SETTINGS.to_string(),
                name: name.to_string(),
                original: snapshot_string(Hive::Hklm, WU_UX_SETTINGS, name),
            });
        }
        backup.record_if_absent("updates_safe_pause", bk);

        let (start_iso, end_iso) = utc_pause_bounds();
        write_dword(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate", 1)?;
        write_dword(Hive::Hklm, WU_AU_POLICY, "AUOptions", 2)?;
        write_dword(Hive::Hklm, WU_UX_SETTINGS, "FlightSettingsMaxPauseDays", 3650)?;
        write_string(Hive::Hklm, WU_UX_SETTINGS, "PauseUpdatesStartTime", &start_iso)?;
        write_string(Hive::Hklm, WU_UX_SETTINGS, "PauseUpdatesExpiryTime", &end_iso)?;
        write_string(
            Hive::Hklm,
            WU_UX_SETTINGS,
            "PauseFeatureUpdatesStartTime",
            &start_iso,
        )?;
        write_string(
            Hive::Hklm,
            WU_UX_SETTINGS,
            "PauseFeatureUpdatesEndTime",
            &end_iso,
        )?;
        write_string(
            Hive::Hklm,
            WU_UX_SETTINGS,
            "PauseQualityUpdatesStartTime",
            &start_iso,
        )?;
        write_string(
            Hive::Hklm,
            WU_UX_SETTINGS,
            "PauseQualityUpdatesEndTime",
            &end_iso,
        )?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate")?;
        delete_reg_value(Hive::Hklm, WU_AU_POLICY, "AUOptions")?;
        delete_reg_value(Hive::Hklm, WU_UX_SETTINGS, "FlightSettingsMaxPauseDays")?;
        for &name in PAUSE_TIME_KEYS {
            delete_reg_value(Hive::Hklm, WU_UX_SETTINGS, name)?;
        }
        Ok(String::new())
    }
}

pub fn detect_full_block() -> bool {
    let wuauserv_off = read_service_start("wuauserv") == Some(4);
    let usosvc_off = read_service_start("UsoSvc") == Some(4);
    let medic_off = read_service_start("WaaSMedicSvc") == Some(4);
    wuauserv_off && (usosvc_off || medic_off)
}

pub fn set_full_block(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();

        for (path, name) in [
            (WU_POLICY, "DoNotConnectToWindowsUpdateInternetLocations"),
            (WU_AU_POLICY, "NoAutoUpdate"),
            (WU_AU_POLICY, "AUOptions"),
        ] {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: path.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, path, name),
            });
        }

        for &(svc, default_start, protected) in &[
            ("wuauserv", 3u32, false),
            ("UsoSvc", 2u32, false),
            ("WaaSMedicSvc", 3u32, true),
        ] {
            let orig = read_service_start(svc).unwrap_or(default_start);
            let sddl = if protected {
                read_registry_sddl(&format!("SYSTEM\\CurrentControlSet\\Services\\{}", svc))
            } else {
                None
            };
            bk.services.push(ServiceBackupEntry {
                name: svc.to_string(),
                original_start: orig,
                original_sddl: sddl,
                protected,
            });
        }

        for &task in WU_TASKS {
            if let Some(disabled) = is_task_disabled(task) {
                bk.tasks.push(TaskBackupEntry {
                    path: task.to_string(),
                    originally_enabled: !disabled,
                });
            }
        }

        backup.record_if_absent("updates_full_block", bk);

        write_dword(
            Hive::Hklm,
            WU_POLICY,
            "DoNotConnectToWindowsUpdateInternetLocations",
            1,
        )?;
        write_dword(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate", 1)?;
        write_dword(Hive::Hklm, WU_AU_POLICY, "AUOptions", 2)?;

        stop_service("wuauserv");
        stop_service("UsoSvc");
        stop_service("WaaSMedicSvc");

        set_service_start("wuauserv", 4)?;
        set_service_start("UsoSvc", 4)?;
        set_protected_service_start("WaaSMedicSvc", 4)?;

        for &task in WU_TASKS {
            let _ = set_task_enabled(task, false);
        }

        Ok(String::new())
    } else {
        delete_reg_value(
            Hive::Hklm,
            WU_POLICY,
            "DoNotConnectToWindowsUpdateInternetLocations",
        )?;
        delete_reg_value(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate")?;
        delete_reg_value(Hive::Hklm, WU_AU_POLICY, "AUOptions")?;

        set_service_start("wuauserv", 3)?;
        set_service_start("UsoSvc", 2)?;
        let _ = set_protected_service_start("WaaSMedicSvc", 3);
        start_service("UsoSvc");

        for &task in WU_TASKS {
            let _ = set_task_enabled(task, true);
        }

        Ok(String::new())
    }
}
