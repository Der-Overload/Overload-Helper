use crate::backup::{BackupStore, RegBackupEntry, ServiceBackupEntry, TweakBackup};
use crate::system::exec::{
    checked_dword_snapshot, delete_reg_value, read_dword, read_service_start, read_string, run_hidden, set_service_start,
    snapshot_dword, start_service, stop_service, write_dword, Hive, RegValueSnapshot,
};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const GAME_BAR: &str = "Software\\Microsoft\\GameBar";
const POWER_SESSION: &str = "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Power";
const POWER_CONTROL: &str = "SYSTEM\\CurrentControlSet\\Control\\Power";
const POWER_SCHEMES_KEY: &str = "SYSTEM\\CurrentControlSet\\Control\\Power\\User\\PowerSchemes";
const APP_PRIVACY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\AppPrivacy";

const ULTIMATE_TEMPLATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

fn active_power_guid() -> Option<String> {
    read_string(Hive::Hklm, POWER_SCHEMES_KEY, "ActivePowerScheme")
        .map(|s| s.trim().trim_matches(|c| c == '{' || c == '}').to_lowercase())
}

fn friendly_is_ultimate(schemes: &RegKey, name: &str) -> bool {
    schemes
        .open_subkey_with_flags(name, KEY_READ)
        .ok()
        .and_then(|sub| sub.get_value::<String, _>("FriendlyName").ok())
        .map(|friendly| {
            let fl = friendly.to_lowercase();
            fl.contains(",-19,") || fl.contains("ultimate performance")
        })
        .unwrap_or(false)
}

fn find_ultimate_guid() -> Option<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let schemes = hklm
        .open_subkey_with_flags(POWER_SCHEMES_KEY, KEY_READ)
        .ok()?;

    for name in schemes.enum_keys().flatten() {
        let lower_guid = name.trim().trim_matches(|c| c == '{' || c == '}').to_lowercase();
        if lower_guid == ULTIMATE_TEMPLATE_GUID {
            continue;
        }
        if friendly_is_ultimate(&schemes, &name) {
            return Some(lower_guid);
        }
    }
    None
}

fn extract_guid(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let clean = token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != '-');
        if clean.len() == 36
            && clean.chars().nth(8) == Some('-')
            && clean.chars().nth(13) == Some('-')
            && clean.chars().nth(18) == Some('-')
            && clean.chars().nth(23) == Some('-')
        {
            return Some(clean.to_lowercase());
        }
    }
    None
}

pub fn detect_ultimate_performance() -> bool {
    let Some(active) = active_power_guid() else {
        return false;
    };
    if active == ULTIMATE_TEMPLATE_GUID {
        return true;
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    match hklm.open_subkey_with_flags(POWER_SCHEMES_KEY, KEY_READ) {
        Ok(schemes) => friendly_is_ultimate(&schemes, &active),
        Err(_) => false,
    }
}

fn command_error(stderr: String, stdout: String) -> String {
    if stderr.is_empty() {
        stdout
    } else {
        stderr
    }
}

pub fn set_ultimate_performance(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let orig = active_power_guid().ok_or_else(|| "Could not read the active power plan".to_string())?;
        let mut bk = TweakBackup::default();
        bk.original_power_guid = Some(orig);
        backup.record_if_absent("ultimate_performance_plan", bk)?;

        let target_guid = match find_ultimate_guid() {
            Some(g) => g,
            None => {
                let dup = run_hidden("powercfg.exe", &["-duplicatescheme", ULTIMATE_TEMPLATE_GUID])?;
                if !dup.success {
                    return Err(command_error(dup.stderr, dup.stdout));
                }
                extract_guid(&dup.stdout)
                    .or_else(find_ultimate_guid)
                    .ok_or_else(|| "Could not create Ultimate Performance plan".to_string())?
            }
        };
        let res = run_hidden("powercfg.exe", &["/setactive", &target_guid])?;
        if res.success {
            Ok(String::new())
        } else {
            Err(command_error(res.stderr, res.stdout))
        }
    } else {
        let res = run_hidden("powercfg.exe", &["/setactive", BALANCED_GUID])?;
        if res.success {
            Ok(String::new())
        } else {
            Err(command_error(res.stderr, res.stdout))
        }
    }
}

pub(super) fn game_mode_snapshot() -> Result<RegValueSnapshot, String> {
    checked_dword_snapshot(Hive::Hkcu, GAME_BAR, "AutoGameModeEnabled").map_err(|err| err.to_string())
}

pub fn game_mode_status() -> super::TweakStatus {
    use super::TweakStatus;
    match game_mode_snapshot() {
        Ok(RegValueSnapshot::Missing | RegValueSnapshot::Dword(1)) => TweakStatus::On,
        Ok(RegValueSnapshot::Dword(0)) => TweakStatus::Off,
        _ => TweakStatus::Unverified,
    }
}

pub fn set_game_mode(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    let mut bk = TweakBackup::default();
    bk.registry.push(RegBackupEntry {
        hive: Hive::Hkcu,
        path: GAME_BAR.to_string(),
        name: "AutoGameModeEnabled".to_string(),
        original: game_mode_snapshot()?,
    });
    backup.record_if_absent("enable_game_mode", bk)?;
    write_dword(Hive::Hkcu, GAME_BAR, "AutoGameModeEnabled", u32::from(enable))?;
    Ok(String::new())
}

pub fn detect_hibernation_disabled() -> bool {
    read_dword(Hive::Hklm, POWER_CONTROL, "HibernateEnabled") == Some(0)
}

pub fn set_hibernation_disabled(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let bk = TweakBackup {
            hibernate_was_enabled: Some(!detect_hibernation_disabled()),
            ..TweakBackup::default()
        };
        backup.record_if_absent("disable_hibernation", bk)?;
        let out = run_hidden("powercfg.exe", &["-h", "off"])?;
        if out.success {
            Ok(String::new())
        } else {
            Err(command_error(out.stderr, out.stdout))
        }
    } else {
        let was_enabled = backup
            .entries
            .get("disable_hibernation")
            .and_then(|entry| entry.hibernate_was_enabled);
        if was_enabled == Some(false) {
            return Ok(String::new());
        }
        let out = run_hidden("powercfg.exe", &["-h", "on"])?;
        if out.success {
            Ok(String::new())
        } else {
            Err(command_error(out.stderr, out.stdout))
        }
    }
}

pub fn detect_fast_startup_disabled() -> bool {
    read_dword(Hive::Hklm, POWER_SESSION, "HiberbootEnabled") == Some(0)
        || detect_hibernation_disabled()
}

pub fn set_fast_startup_disabled(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POWER_SESSION.to_string(),
            name: "HiberbootEnabled".to_string(),
            original: snapshot_dword(Hive::Hklm, POWER_SESSION, "HiberbootEnabled"),
        });
        backup.record_if_absent("disable_fast_startup", bk)?;
        write_dword(Hive::Hklm, POWER_SESSION, "HiberbootEnabled", 0)?;
        Ok(String::new())
    } else {
        write_dword(Hive::Hklm, POWER_SESSION, "HiberbootEnabled", 1)?;
        Ok(String::new())
    }
}

pub fn detect_background_apps_disabled() -> bool {
    read_dword(Hive::Hklm, APP_PRIVACY, "LetAppsRunInBackground") == Some(2)
}

pub fn set_background_apps_disabled(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: APP_PRIVACY.to_string(),
            name: "LetAppsRunInBackground".to_string(),
            original: snapshot_dword(Hive::Hklm, APP_PRIVACY, "LetAppsRunInBackground"),
        });
        backup.record_if_absent("disable_background_apps", bk)?;
        write_dword(Hive::Hklm, APP_PRIVACY, "LetAppsRunInBackground", 2)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, APP_PRIVACY, "LetAppsRunInBackground")?;
        Ok(String::new())
    }
}

pub fn detect_sysmain_disabled() -> bool {
    read_service_start("SysMain") == Some(4)
}

pub fn set_sysmain_disabled(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.services.push(ServiceBackupEntry {
            name: "SysMain".to_string(),
            original_start: read_service_start("SysMain").unwrap_or(2),
            original_sddl: None,
            protected: false,
        });
        backup.record_if_absent("disable_sysmain", bk)?;
        stop_service("SysMain");
        set_service_start("SysMain", 4)?;
        Ok(String::new())
    } else {
        set_service_start("SysMain", 2)?;
        start_service("SysMain");
        Ok(String::new())
    }
}
