use crate::backup::{
    BackupStore, RegBackupEntry, ServiceBackupEntry, TaskBackupEntry, TweakBackup,
};
use crate::system::exec::{
    delete_reg_value, is_task_disabled, read_dword, read_registry_sddl, read_service_start, read_string,
    set_protected_service_start, set_service_start, set_task_enabled,
    snapshot_dword, snapshot_string, start_service, stop_service, write_dword, write_string, Hive,
    RegValueSnapshot,
};
use std::time::{SystemTime, UNIX_EPOCH};

const WU_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate";
const WU_AU_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU";
const WU_UX_SETTINGS: &str = "SOFTWARE\\Microsoft\\WindowsUpdate\\UX\\Settings";

const SAFE_PAUSE_BACKUP_KEY: &str = "updates_safe_pause";
const FULL_BLOCK_BACKUP_KEY: &str = "updates_full_block";

const SAFE_PAUSE_DAYS: i64 = 3650;
const SETTINGS_MAX_PAUSE_DAYS: i64 = 35;
const PAUSE_AU_VALUES: &[(&str, u32)] = &[("NoAutoUpdate", 1), ("AUOptions", 2)];
const MAX_PAUSE_SETTING: &str = "FlightSettingsMaxPauseDays";
const SECONDS_PER_DAY: i64 = 86_400;

const PAUSE_TIME_KEYS: &[&str] = &[
    "PauseUpdatesStartTime",
    "PauseUpdatesExpiryTime",
    "PauseFeatureUpdatesStartTime",
    "PauseFeatureUpdatesEndTime",
    "PauseQualityUpdatesStartTime",
    "PauseQualityUpdatesEndTime",
];

const PAUSE_EXPIRY_KEYS: &[&str] = &[
    "PauseUpdatesExpiryTime",
    "PauseFeatureUpdatesEndTime",
    "PauseQualityUpdatesEndTime",
];

const WU_TASKS: &[&str] = &[
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Schedule Scan",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Schedule Scan Static Task",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\USO_UxBroker",
    "\\Microsoft\\Windows\\UpdateOrchestrator\\Reboot",
    "\\Microsoft\\Windows\\WaaSMedic\\PerformRemediation",
];

fn current_unix_secs() -> Result<i64, String> {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("Invalid system clock: {}", e))?;
    i64::try_from(dur.as_secs()).map_err(|_| "System clock overflow".to_string())
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

fn format_iso8601_utc(unix_secs: i64) -> Result<String, String> {
    if unix_secs < 0 {
        return Err("Timestamp before Unix epoch".to_string());
    }
    let days = unix_secs.div_euclid(SECONDS_PER_DAY);
    let secs_of_day = unix_secs.rem_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    if !(1970..=9999).contains(&year) {
        return Err("Timestamp year out of range".to_string());
    }
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, minute, second
    ))
}

fn parse_ascii_digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

fn parse_iso8601_utc_secs(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.len() < 20 || !s.is_ascii() {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || (bytes[10] != b'T' && bytes[10] != b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = parse_ascii_digits(&s[0..4])? as i64;
    let month = parse_ascii_digits(&s[5..7])?;
    let day = parse_ascii_digits(&s[8..10])?;
    let hour = parse_ascii_digits(&s[11..13])? as i64;
    let minute = parse_ascii_digits(&s[14..16])? as i64;
    let second = parse_ascii_digits(&s[17..19])? as i64;

    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }

    let mut rest = &s[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let frac_len = after_dot
            .bytes()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if frac_len == 0 {
            return None;
        }
        rest = &after_dot[frac_len..];
    }

    let offset_secs: i64 = if rest == "Z" || rest == "z" {
        0
    } else if rest.len() == 6 && (rest.starts_with('+') || rest.starts_with('-')) {
        let rbytes = rest.as_bytes();
        if rbytes[3] != b':' {
            return None;
        }
        let off_h = parse_ascii_digits(&rest[1..3])? as i64;
        let off_m = parse_ascii_digits(&rest[4..6])? as i64;
        if off_h > 23 || off_m > 59 {
            return None;
        }
        let mag = off_h * 3600 + off_m * 60;
        if rbytes[0] == b'+' {
            mag
        } else {
            -mag
        }
    } else {
        return None;
    };

    let days = days_from_civil(year, month, day);
    let local_secs = days
        .checked_mul(SECONDS_PER_DAY)?
        .checked_add(hour * 3600 + minute * 60 + second)?;
    local_secs.checked_sub(offset_secs)
}

fn utc_pause_bounds_from(now_secs: i64) -> Result<(String, String), String> {
    let end_secs = now_secs
        .checked_add(SAFE_PAUSE_DAYS * SECONDS_PER_DAY)
        .ok_or_else(|| "Pause expiry timestamp overflow".to_string())?;
    Ok((format_iso8601_utc(now_secs)?, format_iso8601_utc(end_secs)?))
}

fn has_future_pause_expiry(values: &[Option<String>], now_secs: i64) -> bool {
    values.iter().flatten().any(|raw| {
        parse_iso8601_utc_secs(raw)
            .map(|expiry| expiry > now_secs)
            .unwrap_or(false)
    })
}

fn shared_policy_entry(reg: &RegBackupEntry) -> bool {
    reg.hive == Hive::Hklm && reg.path == WU_AU_POLICY
        && PAUSE_AU_VALUES.iter().any(|(name, _)| reg.name.eq_ignore_ascii_case(name))
}

fn transfer_shared_policies(from: &mut TweakBackup, to: Option<&mut TweakBackup>) {
    if let Some(to) = to {
        for (name, value) in PAUSE_AU_VALUES {
            if let Some(original) = from.registry.iter().find(|r| shared_policy_entry(r) && r.name == *name) {
                match to.registry.iter_mut().find(|r| shared_policy_entry(r) && r.name == *name) {
                    Some(reg) if reg.original == RegValueSnapshot::Dword(*value) => {
                        reg.original = original.original.clone();
                    }
                    None => to.registry.push(original.clone()),
                    _ => {}
                }
            }
        }
    }
    from.registry.retain(|reg| !shared_policy_entry(reg));
}

fn preserve_shared_policies(backup: &mut BackupStore, restoring: &str, remaining: &str) -> Result<(), String> {
    let Some(mut entry) = backup.entries.get(restoring).cloned() else {
        return Ok(());
    };
    if !entry.registry.iter().any(shared_policy_entry) {
        return Ok(());
    }
    let original = entry.clone();
    let other = backup.entries.get(remaining).cloned();
    transfer_shared_policies(&mut entry, backup.entries.get_mut(remaining));
    backup.entries.insert(restoring.into(), entry);
    if let Err(err) = backup.save() {
        backup.entries.insert(restoring.into(), original);
        if let Some(other) = other {
            backup.entries.insert(remaining.into(), other);
        }
        return Err(err);
    }
    Ok(())
}

fn shared_policy_snapshots(backup: &BackupStore, other: &str) -> Vec<RegBackupEntry> {
    PAUSE_AU_VALUES.iter().map(|&(name, _)| {
        backup.entries.get(other)
            .and_then(|entry| entry.registry.iter().find(|reg| shared_policy_entry(reg) && reg.name == name))
            .cloned()
            .unwrap_or_else(|| RegBackupEntry {
                hive: Hive::Hklm, path: WU_AU_POLICY.into(), name: name.into(),
                original: snapshot_dword(Hive::Hklm, WU_AU_POLICY, name),
            })
    }).collect()
}

fn long_pause_configured() -> bool {
    read_dword(Hive::Hklm, WU_UX_SETTINGS, MAX_PAUSE_SETTING) == Some(SAFE_PAUSE_DAYS as u32)
}

pub fn detect_safe_pause() -> bool {
    let long_pause = long_pause_configured();
    if long_pause && read_dword(Hive::Hklm, WU_AU_POLICY, "NoAutoUpdate") == Some(1) {
        return true;
    }
    let Ok(now) = current_unix_secs() else {
        return false;
    };
    let threshold = if long_pause {
        now
    } else {
        now.saturating_add((SETTINGS_MAX_PAUSE_DAYS + 1) * SECONDS_PER_DAY)
    };
    let values: Vec<_> = PAUSE_EXPIRY_KEYS.iter()
        .map(|name| read_string(Hive::Hklm, WU_UX_SETTINGS, name))
        .collect();
    has_future_pause_expiry(&values, threshold)
}

pub fn set_safe_pause(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup {
            registry: shared_policy_snapshots(backup, FULL_BLOCK_BACKUP_KEY),
            ..TweakBackup::default()
        };
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm, path: WU_UX_SETTINGS.into(), name: MAX_PAUSE_SETTING.into(),
            original: snapshot_dword(Hive::Hklm, WU_UX_SETTINGS, MAX_PAUSE_SETTING),
        });
        for &name in PAUSE_TIME_KEYS {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: WU_UX_SETTINGS.into(),
                name: name.into(),
                original: snapshot_string(Hive::Hklm, WU_UX_SETTINGS, name),
            });
        }
        backup.record_if_absent(SAFE_PAUSE_BACKUP_KEY, bk)?;
        let (start, expiry) = utc_pause_bounds_from(current_unix_secs()?)?;
        write_dword(Hive::Hklm, WU_UX_SETTINGS, MAX_PAUSE_SETTING, SAFE_PAUSE_DAYS as u32)?;
        for &name in PAUSE_TIME_KEYS {
            let value = if name.ends_with("StartTime") { &start } else { &expiry };
            write_string(Hive::Hklm, WU_UX_SETTINGS, name, value)?;
        }
        for &(name, value) in PAUSE_AU_VALUES {
            write_dword(Hive::Hklm, WU_AU_POLICY, name, value)?;
        }
    } else if backup.has_backup(SAFE_PAUSE_BACKUP_KEY) {
        if detect_full_block() || backup.has_backup(FULL_BLOCK_BACKUP_KEY) {
            preserve_shared_policies(backup, SAFE_PAUSE_BACKUP_KEY, FULL_BLOCK_BACKUP_KEY)?;
        }
        backup.restore_entry(SAFE_PAUSE_BACKUP_KEY)?;
    } else {
        if long_pause_configured() {
            if !detect_full_block() && !backup.has_backup(FULL_BLOCK_BACKUP_KEY) {
                for &(name, value) in PAUSE_AU_VALUES {
                    if read_dword(Hive::Hklm, WU_AU_POLICY, name) == Some(value) {
                        delete_reg_value(Hive::Hklm, WU_AU_POLICY, name)?;
                    }
                }
            }
            delete_reg_value(Hive::Hklm, WU_UX_SETTINGS, MAX_PAUSE_SETTING)?;
        }
        for &name in PAUSE_TIME_KEYS {
            delete_reg_value(Hive::Hklm, WU_UX_SETTINGS, name)?;
        }
    }
    Ok(String::new())
}

pub fn detect_full_block() -> bool {
    let wuauserv_off = read_service_start("wuauserv") == Some(4);
    let usosvc_off = read_service_start("UsoSvc") == Some(4);
    let medic_off = read_service_start("WaaSMedicSvc") == Some(4);
    wuauserv_off && (usosvc_off || medic_off)
}

pub fn online_driver_scan_blocked() -> bool {
    read_service_start("wuauserv") == Some(4)
        || read_service_start("UsoSvc") == Some(4)
        || (read_dword(Hive::Hklm, WU_POLICY, "DoNotConnectToWindowsUpdateInternetLocations") == Some(1)
            && read_dword(Hive::Hklm, WU_AU_POLICY, "UseWUServer") == Some(1)
            && read_string(Hive::Hklm, WU_POLICY, "WUServer").is_some_and(|value| !value.trim().is_empty()))
}

pub fn set_full_block(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup {
            registry: shared_policy_snapshots(backup, SAFE_PAUSE_BACKUP_KEY),
            ..TweakBackup::default()
        };

        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: WU_POLICY.into(),
            name: "DoNotConnectToWindowsUpdateInternetLocations".into(),
            original: snapshot_dword(Hive::Hklm, WU_POLICY, "DoNotConnectToWindowsUpdateInternetLocations"),
        });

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

        backup.record_if_absent(FULL_BLOCK_BACKUP_KEY, bk)?;

        write_dword(
            Hive::Hklm,
            WU_POLICY,
            "DoNotConnectToWindowsUpdateInternetLocations",
            1,
        )?;
        for &(name, value) in PAUSE_AU_VALUES {
            write_dword(Hive::Hklm, WU_AU_POLICY, name, value)?;
        }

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
        if backup.has_backup(FULL_BLOCK_BACKUP_KEY) {
            if long_pause_configured() || (backup.has_backup(SAFE_PAUSE_BACKUP_KEY) && detect_safe_pause()) {
                preserve_shared_policies(backup, FULL_BLOCK_BACKUP_KEY, SAFE_PAUSE_BACKUP_KEY)?;
            }
            backup.drop_settled_tasks(FULL_BLOCK_BACKUP_KEY)?;
            backup.restore_entry(FULL_BLOCK_BACKUP_KEY)?;
            return Ok(String::new());
        }
        delete_reg_value(
            Hive::Hklm,
            WU_POLICY,
            "DoNotConnectToWindowsUpdateInternetLocations",
        )?;
        if !long_pause_configured() && !backup.has_backup(SAFE_PAUSE_BACKUP_KEY) {
            for &(name, value) in PAUSE_AU_VALUES {
                if read_dword(Hive::Hklm, WU_AU_POLICY, name) == Some(value) {
                    delete_reg_value(Hive::Hklm, WU_AU_POLICY, name)?;
                }
            }
        }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_block_and_pause_can_be_undone_in_either_order() {
        let snapshot = |previous: [RegValueSnapshot; 2]| TweakBackup {
            registry: PAUSE_AU_VALUES.iter().zip(previous).map(|(&(name, _), original)| {
                RegBackupEntry { hive: Hive::Hklm, path: WU_AU_POLICY.into(), name: name.into(), original }
            }).collect(),
            ..TweakBackup::default()
        };
        let policy_before_apps = || [RegValueSnapshot::Missing, RegValueSnapshot::Dword(3)];
        let active_pause = || [RegValueSnapshot::Dword(1), RegValueSnapshot::Dword(2)];
        for (mut full, mut pause) in [
            (snapshot(policy_before_apps()), snapshot(active_pause())),
            (snapshot(active_pause()), snapshot(policy_before_apps())),
        ] {
            transfer_shared_policies(&mut full, Some(&mut pause));
            assert!(full.registry.is_empty());
            assert_eq!(pause.registry.into_iter().map(|value| value.original).collect::<Vec<_>>(),
                policy_before_apps());
        }
    }

    #[test]
    fn utc_pause_bounds_keep_the_configured_duration() {
        let leap_start = parse_iso8601_utc_secs("2024-02-25T12:34:56Z").unwrap();
        let (start, end) = utc_pause_bounds_from(leap_start).unwrap();
        assert_eq!(start, "2024-02-25T12:34:56Z");
        assert_eq!(parse_iso8601_utc_secs(&end), Some(leap_start + 3650 * SECONDS_PER_DAY));

        let year_end = parse_iso8601_utc_secs("2026-12-28T23:59:59Z").unwrap();
        let (start2, end2) = utc_pause_bounds_from(year_end).unwrap();
        assert_eq!(start2, "2026-12-28T23:59:59Z");
        assert_eq!(parse_iso8601_utc_secs(&end2), Some(year_end + 3650 * SECONDS_PER_DAY));
    }

    #[test]
    fn parse_iso8601_handles_utc_fractional_and_offsets() {
        let base = parse_iso8601_utc_secs("2026-12-08T20:00:00Z").unwrap();
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-08T20:00:00.1234567Z"),
            Some(base)
        );
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-08T22:00:00+02:00"),
            Some(base)
        );
        assert_eq!(
            parse_iso8601_utc_secs("2026-12-08T17:00:00-03:00"),
            Some(base)
        );
        assert_eq!(parse_iso8601_utc_secs(""), None);
        assert_eq!(parse_iso8601_utc_secs("not-a-date"), None);
        assert_eq!(parse_iso8601_utc_secs("2026-12-08T20:00:00"), None);
        assert_eq!(parse_iso8601_utc_secs("2025-02-29T00:00:00Z"), None);
    }

    #[test]
    fn future_expiry_detection_requires_actual_future_timestamp() {
        let now = parse_iso8601_utc_secs("2026-12-08T20:00:00Z").unwrap();
        assert!(has_future_pause_expiry(
            &[Some("2026-12-08T20:00:01Z".to_string())],
            now
        ));
        assert!(!has_future_pause_expiry(
            &[Some("2026-12-08T20:00:00Z".to_string())],
            now
        ));
        assert!(!has_future_pause_expiry(
            &[Some("2026-12-01T00:00:00Z".to_string())],
            now
        ));
        assert!(!has_future_pause_expiry(
            &[Some("   ".to_string()), Some("garbage".to_string()), None],
            now
        ));
    }

}
