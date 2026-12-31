use crate::config::AppSettings;
use crate::tweaks::apps::IconSource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use winreg::enums::{
    RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    KEY_WRITE,
};
use winreg::{RegKey, RegValue};

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED_RUN_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
const APPROVED_RUN32_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32";
const APPROVED_FOLDER_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder";

const BACKUP_VERSION: u32 = 1;
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x0000_0004;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
const MAX_URL_BYTES: u64 = 64 * 1024;
const MAX_LNK_BYTES: u64 = 256 * 1024;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StartupLocation {
    HkcuRun,
    HklmRun64,
    HklmRun32,
    UserStartupFolder,
    CommonStartupFolder,
}

impl StartupLocation {
    pub fn is_machine_wide(self) -> bool {
        matches!(
            self,
            Self::HklmRun64 | Self::HklmRun32 | Self::CommonStartupFolder
        )
    }

    pub fn is_registry(self) -> bool {
        matches!(self, Self::HkcuRun | Self::HklmRun64 | Self::HklmRun32)
    }

    pub fn is_folder(self) -> bool {
        matches!(self, Self::UserStartupFolder | Self::CommonStartupFolder)
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::HkcuRun => "hkcu_run",
            Self::HklmRun64 => "hklm_run64",
            Self::HklmRun32 => "hklm_run32",
            Self::UserStartupFolder => "user_startup",
            Self::CommonStartupFolder => "common_startup",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegStringKind {
    Sz,
    ExpandSz,
}

impl RegStringKind {
    fn from_reg_type(vtype: RegType) -> Option<Self> {
        match vtype {
            RegType::REG_SZ => Some(Self::Sz),
            RegType::REG_EXPAND_SZ => Some(Self::ExpandSz),
            _ => None,
        }
    }

    fn into_reg_type(self) -> RegType {
        match self {
            Self::Sz => RegType::REG_SZ,
            Self::ExpandSz => RegType::REG_EXPAND_SZ,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartupStatus {
    Enabled,
    Disabled,
    DisabledByWindows,
}

impl StartupStatus {
    pub fn is_enabled(self) -> bool {
        matches!(self, Self::Enabled)
    }

    pub fn can_toggle(self) -> bool {
        matches!(self, Self::Enabled | Self::Disabled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupError {
    DisabledByWindows,
    Missing,
    BackupMissing,
    BackupInvalid,
    EntryExists,
    Unsupported,
    AccessDenied,
    Windows(String),
}

impl From<io::Error> for StartupError {
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::PermissionDenied {
            Self::AccessDenied
        } else {
            Self::Windows(error.to_string())
        }
    }
}

impl std::fmt::Display for StartupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DisabledByWindows => f.write_str("Startup entry is disabled by Windows"),
            Self::Missing => f.write_str("Startup entry no longer exists"),
            Self::BackupMissing => f.write_str("Startup backup not found"),
            Self::BackupInvalid => f.write_str("Startup backup is invalid"),
            Self::EntryExists => f.write_str("A different startup entry with this name already exists"),
            Self::Unsupported => f.write_str("Startup entry cannot be changed"),
            Self::AccessDenied => f.write_str("Access denied"),
            Self::Windows(detail) => f.write_str(detail),
        }
    }
}

fn missing_or(error: io::Error) -> StartupError {
    if error.kind() == io::ErrorKind::NotFound {
        StartupError::Missing
    } else {
        error.into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub entry_name: String,
    pub location: StartupLocation,
    pub status: StartupStatus,
    pub command: String,
    pub target_path: Option<PathBuf>,
    pub icon: Option<IconSource>,
    pub reg_kind: Option<RegStringKind>,
    pub has_backup_conflict: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StartupBackupRecord {
    version: u32,
    location: StartupLocation,
    entry_name: String,
    #[serde(default)]
    reg_kind: Option<RegStringKind>,
    #[serde(default)]
    raw_bytes: Option<Vec<u8>>,
    #[serde(default)]
    backup_file: Option<String>,
}

struct BackupDirs {
    root: PathBuf,
    items: PathBuf,
    files: PathBuf,
}

impl BackupDirs {
    fn for_scope(machine_wide: bool) -> Result<Self, StartupError> {
        let root = if machine_wide {
            use windows_sys::Win32::UI::Shell::FOLDERID_ProgramFiles;
            known_folder(&FOLDERID_ProgramFiles)
                .map_err(StartupError::Windows)?
                .join("OverloadOptimizer")
        } else {
            AppSettings::app_data_dir()
        };
        let dirs = Self::from_root(root.join("StartupBackup"));
        dirs.check()?;
        Ok(dirs)
    }

    fn from_root(root: PathBuf) -> Self {
        Self {
            items: root.join("items"),
            files: root.join("files"),
            root,
        }
    }

    fn check(&self) -> Result<(), StartupError> {
        for dir in self.root.parent().into_iter().chain([self.root.as_path(), &self.items, &self.files]) {
            match fs::symlink_metadata(dir) {
                Ok(meta) if meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {}
                Ok(_) => return Err(StartupError::BackupInvalid),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    fn ensure(&self) -> Result<(), StartupError> {
        fs::create_dir_all(&self.items)?;
        fs::create_dir_all(&self.files)?;
        Ok(())
    }

    fn record_path(&self, key_hash: &str) -> PathBuf {
        self.items.join(format!("{}.json", key_hash))
    }

    fn payload_name(key_hash: &str) -> String {
        format!("{}.bak", key_hash)
    }

    fn payload_path(&self, relative_name: &str) -> Result<PathBuf, StartupError> {
        validate_relative_name(relative_name).map_err(|_| StartupError::BackupInvalid)?;
        Ok(self.files.join(relative_name))
    }

    fn free_payload_name(&self, key_hash: &str) -> Result<String, StartupError> {
        let names: Vec<String> = (0..64u32)
            .map(|n| {
                if n == 0 {
                    Self::payload_name(key_hash)
                } else {
                    format!("{}.{}.bak", key_hash, n)
                }
            })
            .collect();
        self.remove_orphan_payloads(&names);
        names
            .into_iter()
            .find(|name| fs::symlink_metadata(self.files.join(name)).is_err())
            .ok_or(StartupError::BackupInvalid)
    }

    fn referenced_payloads(&self) -> Option<std::collections::HashSet<String>> {
        let mut referenced = std::collections::HashSet::new();
        let entries = match fs::read_dir(&self.items) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(referenced),
            Err(_) => return None,
        };
        for entry in entries {
            let path = entry.ok()?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read(&path).ok()?;
            let value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
            match value.get("backup_file") {
                Some(serde_json::Value::String(name)) => {
                    referenced.insert(name.to_lowercase());
                }
                Some(serde_json::Value::Null) | None => {}
                Some(_) => return None,
            }
        }
        Some(referenced)
    }

    fn remove_orphan_payloads(&self, names: &[String]) {
        let present: Vec<&String> = names
            .iter()
            .filter(|name| fs::symlink_metadata(self.files.join(name)).is_ok())
            .collect();
        if present.is_empty() {
            return;
        }
        let Some(referenced) = self.referenced_payloads() else {
            return;
        };
        for name in present {
            if referenced.contains(&name.to_lowercase()) {
                continue;
            }
            let path = self.files.join(name);
            let regular = fs::symlink_metadata(&path).is_ok_and(|meta| {
                meta.is_file() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
            });
            if regular {
                let _ = fs::remove_file(&path);
            }
        }
    }
}

pub fn list_startup_items() -> Result<Vec<StartupItem>, String> {
    let mut items: BTreeMap<String, StartupItem> = BTreeMap::new();

    for location in [
        StartupLocation::HkcuRun,
        StartupLocation::HklmRun64,
        StartupLocation::HklmRun32,
    ] {
        scan_registry_location(location, &mut items);
    }

    for location in [
        StartupLocation::UserStartupFolder,
        StartupLocation::CommonStartupFolder,
    ] {
        if let Ok(folder) = known_startup_folder(location) {
            scan_folder_location(location, &folder, &mut items);
        }
    }

    for machine_wide in [false, true] {
        let backup_dirs = BackupDirs::for_scope(machine_wide).map_err(|e| e.to_string())?;
        merge_backed_up_items(&backup_dirs, machine_wide, &mut items);
    }

    let mut list: Vec<StartupItem> = items.into_values().collect();
    list.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.location.cmp(&b.location))
            .then_with(|| a.entry_name.to_lowercase().cmp(&b.entry_name.to_lowercase()))
    });
    Ok(list)
}

pub fn set_startup_enabled(item: &StartupItem, enable: bool) -> Result<StartupStatus, StartupError> {
    if item.has_backup_conflict {
        return Err(StartupError::EntryExists);
    }
    if item.status == StartupStatus::DisabledByWindows {
        return Err(StartupError::DisabledByWindows);
    }
    let backup_dirs = BackupDirs::for_scope(item.location.is_machine_wide())?;
    if enable {
        enable_startup_item(item, &backup_dirs)?;
        if is_os_disabled(item.location, &item.entry_name) {
            Ok(StartupStatus::DisabledByWindows)
        } else {
            Ok(StartupStatus::Enabled)
        }
    } else {
        if is_os_disabled(item.location, &item.entry_name) {
            return Err(StartupError::DisabledByWindows);
        }
        disable_startup_item(item, &backup_dirs)?;
        Ok(StartupStatus::Disabled)
    }
}

pub fn toggle_startup_item(item: &StartupItem) -> Result<StartupStatus, StartupError> {
    match item.status {
        StartupStatus::Enabled => set_startup_enabled(item, false),
        StartupStatus::Disabled => set_startup_enabled(item, true),
        StartupStatus::DisabledByWindows => Err(StartupError::DisabledByWindows),
    }
}

fn canonical_id(location: StartupLocation, entry_name: &str) -> String {
    format!("{}:{}", location.code(), entry_name.to_lowercase())
}

fn hash_canonical_id(id: &str) -> String {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    for &b in id.as_bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x0000_0100_0000_01b3);
        h2 ^= (b as u64).wrapping_add(0x9e);
        h2 = h2.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:016x}{:016x}", h1, h2)
}

fn validate_reg_value_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.contains('\0') {
        return Err("Invalid registry value name".to_string());
    }
    Ok(())
}

fn validate_relative_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 255 {
        return Err("Invalid relative file name length".to_string());
    }
    if name != name.trim() || name.ends_with('.') {
        return Err("Invalid leading/trailing characters in file name".to_string());
    }
    if name
        .chars()
        .any(|c| c < '\x20' || matches!(c, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err("Invalid character in relative file name".to_string());
    }
    let mut comps = Path::new(name).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err("Path traversal or non-relative file name rejected".to_string()),
    }
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if is_reserved_windows_name(&stem) {
        return Err("Reserved Windows device name rejected".to_string());
    }
    Ok(())
}

fn is_reserved_windows_name(upper_stem: &str) -> bool {
    matches!(
        upper_stem,
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn validate_backup_record(record: &StartupBackupRecord) -> Result<(), String> {
    if record.version != BACKUP_VERSION {
        return Err(format!("Unsupported backup version {}", record.version));
    }
    if record.location.is_registry() {
        validate_reg_value_name(&record.entry_name)?;
        if record.reg_kind.is_none() || record.raw_bytes.is_none() || record.backup_file.is_some() {
            return Err("Corrupted registry startup backup record".to_string());
        }
    } else {
        validate_relative_name(&record.entry_name)?;
        let backup_file = record
            .backup_file
            .as_deref()
            .ok_or_else(|| "Missing backup file reference".to_string())?;
        validate_relative_name(backup_file)?;
        if record.reg_kind.is_some() || record.raw_bytes.is_some() {
            return Err("Corrupted folder startup backup record".to_string());
        }
    }
    Ok(())
}

fn open_run_key(location: StartupLocation, write: bool) -> io::Result<RegKey> {
    let access = if write {
        KEY_READ | KEY_WRITE
    } else {
        KEY_READ
    };
    match location {
        StartupLocation::HkcuRun => {
            RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_SUBKEY, access)
        }
        StartupLocation::HklmRun64 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(RUN_SUBKEY, access | KEY_WOW64_64KEY),
        StartupLocation::HklmRun32 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(RUN_SUBKEY, access | KEY_WOW64_32KEY),
        StartupLocation::UserStartupFolder | StartupLocation::CommonStartupFolder => Err(
            io::Error::new(io::ErrorKind::InvalidInput, "Location is not a registry key"),
        ),
    }
}

fn open_approved_key(location: StartupLocation) -> Option<RegKey> {
    match location {
        StartupLocation::HkcuRun => RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(APPROVED_RUN_SUBKEY, KEY_READ)
            .ok(),
        StartupLocation::HklmRun64 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(APPROVED_RUN_SUBKEY, KEY_READ | KEY_WOW64_64KEY)
            .ok(),
        StartupLocation::HklmRun32 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(APPROVED_RUN32_SUBKEY, KEY_READ | KEY_WOW64_64KEY)
            .ok(),
        StartupLocation::UserStartupFolder => RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(APPROVED_FOLDER_SUBKEY, KEY_READ)
            .ok(),
        StartupLocation::CommonStartupFolder => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(APPROVED_FOLDER_SUBKEY, KEY_READ | KEY_WOW64_64KEY)
            .ok(),
    }
}

fn startup_approved_is_disabled(val: &RegValue) -> bool {
    val.vtype == RegType::REG_BINARY && !val.bytes.is_empty() && (val.bytes[0] & 1) == 1
}

fn read_approved_map(location: StartupLocation) -> BTreeMap<String, bool> {
    let mut map = BTreeMap::new();
    let Some(key) = open_approved_key(location) else {
        return map;
    };
    for (name, val) in key.enum_values().flatten() {
        if !name.is_empty() {
            map.insert(name.to_lowercase(), startup_approved_is_disabled(&val));
        }
    }
    map
}

fn is_os_disabled(location: StartupLocation, entry_name: &str) -> bool {
    let Some(key) = open_approved_key(location) else {
        return false;
    };
    match key.get_raw_value(entry_name) {
        Ok(val) => startup_approved_is_disabled(&val),
        Err(_) => false,
    }
}

fn decode_utf16_reg_bytes(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

fn scan_registry_location(location: StartupLocation, out: &mut BTreeMap<String, StartupItem>) {
    let Ok(key) = open_run_key(location, false) else {
        return;
    };
    let approved = read_approved_map(location);
    for (entry_name, val) in key.enum_values().flatten() {
        if validate_reg_value_name(&entry_name).is_err() {
            continue;
        }
        let Some(reg_kind) = RegStringKind::from_reg_type(val.vtype) else {
            continue;
        };
        let command = decode_utf16_reg_bytes(&val.bytes);
        let id = canonical_id(location, &entry_name);
        let disabled_by_os = approved
            .get(&entry_name.to_lowercase())
            .copied()
            .unwrap_or(false);
        let status = if disabled_by_os {
            StartupStatus::DisabledByWindows
        } else {
            StartupStatus::Enabled
        };
        let target_path = extract_command_target(&command);
        let icon = target_path.as_deref().and_then(icon_from_local_path);
        out.insert(
            id.clone(),
            StartupItem {
                id,
                name: entry_name.clone(),
                entry_name,
                location,
                status,
                command,
                target_path,
                icon,
                reg_kind: Some(reg_kind),
                has_backup_conflict: false,
            },
        );
    }
}

fn known_startup_folder(location: StartupLocation) -> Result<PathBuf, String> {
    use windows_sys::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
    let folder_id = match location {
        StartupLocation::UserStartupFolder => &FOLDERID_Startup,
        StartupLocation::CommonStartupFolder => &FOLDERID_CommonStartup,
        _ => return Err("Location is not a startup folder".to_string()),
    };
    known_folder(folder_id)
}

fn known_folder(folder_id: &windows_sys::core::GUID) -> Result<PathBuf, String> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;

    let mut raw_ptr: *mut u16 = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(folder_id, 0, std::ptr::null_mut(), &mut raw_ptr) };
    if hr < 0 || raw_ptr.is_null() {
        return Err(format!("SHGetKnownFolderPath failed: {hr:#010X}"));
    }
    let path = unsafe {
        let mut len = 0usize;
        while *raw_ptr.add(len) != 0 {
            len += 1;
        }
        let os = OsString::from_wide(std::slice::from_raw_parts(raw_ptr, len));
        CoTaskMemFree(raw_ptr.cast());
        PathBuf::from(os)
    };
    Ok(path)
}

fn is_regular_startup_file(path: &Path, entry_name: &str) -> bool {
    if entry_name.eq_ignore_ascii_case("desktop.ini") {
        return false;
    }
    if validate_relative_name(entry_name).is_err() {
        return false;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    let attrs = meta.file_attributes();
    if (attrs & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_SYSTEM))
        != 0
    {
        return false;
    }
    meta.is_file()
}

fn scan_folder_location(
    location: StartupLocation,
    folder: &Path,
    out: &mut BTreeMap<String, StartupItem>,
) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let approved = read_approved_map(location);
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(entry_name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !is_regular_startup_file(&path, &entry_name) {
            continue;
        }
        let id = canonical_id(location, &entry_name);
        let disabled_by_os = approved
            .get(&entry_name.to_lowercase())
            .copied()
            .unwrap_or(false);
        let status = if disabled_by_os {
            StartupStatus::DisabledByWindows
        } else {
            StartupStatus::Enabled
        };
        let inspected = inspect_startup_file(&path, &entry_name);
        out.insert(
            id.clone(),
            StartupItem {
                id,
                name: display_name_for_file(&entry_name),
                entry_name,
                location,
                status,
                command: inspected.command,
                target_path: inspected.target_path,
                icon: inspected.icon,
                reg_kind: None,
                has_backup_conflict: false,
            },
        );
    }
}

fn merge_backed_up_items(
    backup_dirs: &BackupDirs,
    machine_wide: bool,
    out: &mut BTreeMap<String, StartupItem>,
) {
    let Ok(entries) = fs::read_dir(&backup_dirs.items) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(record) = serde_json::from_str::<StartupBackupRecord>(&raw) else {
            continue;
        };
        if record.location.is_machine_wide() != machine_wide || validate_backup_record(&record).is_err() {
            continue;
        }
        let id = canonical_id(record.location, &record.entry_name);
        if let Some(existing) = out.get_mut(&id) {
            if !(live_matches_record(&record, backup_dirs) && discard_record(&path, &record, backup_dirs)) {
                existing.has_backup_conflict = true;
            }
            continue;
        }
        if record.location.is_registry() {
            let bytes = record.raw_bytes.as_deref().unwrap_or(&[]);
            let command = decode_utf16_reg_bytes(bytes);
            let target_path = extract_command_target(&command);
            let icon = target_path.as_deref().and_then(icon_from_local_path);
            out.insert(
                id.clone(),
                StartupItem {
                    id,
                    name: record.entry_name.clone(),
                    entry_name: record.entry_name,
                    location: record.location,
                    status: StartupStatus::Disabled,
                    command,
                    target_path,
                    icon,
                    reg_kind: record.reg_kind,
                    has_backup_conflict: false,
                },
            );
        } else if let Some(ref rel) = record.backup_file {
            let Ok(payload_path) = backup_dirs.payload_path(rel) else {
                continue;
            };
            if !payload_path.is_file() {
                continue;
            }
            let inspected = inspect_startup_file(&payload_path, &record.entry_name);
            out.insert(
                id.clone(),
                StartupItem {
                    id,
                    name: display_name_for_file(&record.entry_name),
                    entry_name: record.entry_name,
                    location: record.location,
                    status: StartupStatus::Disabled,
                    command: inspected.command,
                    target_path: inspected.target_path,
                    icon: inspected.icon,
                    reg_kind: None,
                    has_backup_conflict: false,
                },
            );
        }
    }
}

fn create_record(dir: &Path, final_path: &Path, record: &StartupBackupRecord) -> Result<(), StartupError> {
    use windows_sys::Win32::Storage::FileSystem::MoveFileW;

    let data = serde_json::to_vec_pretty(record).map_err(|e| StartupError::Windows(e.to_string()))?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = dir.join(format!("startup.{}.{}.tmp", std::process::id(), seq));
    let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp_path)?;
    let write_res = (|| -> io::Result<()> {
        f.write_all(&data)?;
        f.sync_all()?;
        drop(f);
        let source: Vec<u16> = tmp_path.as_os_str().encode_wide().chain([0]).collect();
        let target: Vec<u16> = final_path.as_os_str().encode_wide().chain([0]).collect();
        if unsafe { MoveFileW(source.as_ptr(), target.as_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(if e.kind() == io::ErrorKind::AlreadyExists {
            StartupError::EntryExists
        } else {
            e.into()
        });
    }
    Ok(())
}

fn load_record(
    record_path: &Path,
    location: StartupLocation,
    entry_name: &str,
) -> Result<StartupBackupRecord, StartupError> {
    let raw = match fs::read_to_string(record_path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(StartupError::BackupMissing),
        Err(e) => return Err(e.into()),
    };
    let record: StartupBackupRecord =
        serde_json::from_str(&raw).map_err(|_| StartupError::BackupInvalid)?;
    validate_backup_record(&record).map_err(|_| StartupError::BackupInvalid)?;
    if record.location != location
        || record.entry_name.to_lowercase() != entry_name.to_lowercase()
    {
        return Err(StartupError::BackupInvalid);
    }
    Ok(record)
}

fn record_payload(record: &StartupBackupRecord, backup_dirs: &BackupDirs) -> Option<PathBuf> {
    record
        .backup_file
        .as_deref()
        .and_then(|rel| backup_dirs.payload_path(rel).ok())
}

fn discard_record(record_path: &Path, record: &StartupBackupRecord, backup_dirs: &BackupDirs) -> bool {
    if fs::remove_file(record_path).is_err() {
        return false;
    }
    if let Some(payload) = record_payload(record, backup_dirs) {
        let _ = fs::remove_file(payload);
    }
    true
}

fn registry_value_matches(live: &RegValue, record: &StartupBackupRecord) -> bool {
    let kind = RegStringKind::from_reg_type(live.vtype.clone());
    kind.is_some()
        && kind == record.reg_kind
        && record.raw_bytes.as_deref() == Some(live.bytes.as_slice())
}

fn files_equal(a: &Path, b: &Path) -> bool {
    let (Ok(meta_a), Ok(meta_b)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    if !meta_a.is_file() || !meta_b.is_file() || meta_a.len() != meta_b.len() {
        return false;
    }
    let (Ok(mut file_a), Ok(mut file_b)) = (File::open(a), File::open(b)) else {
        return false;
    };
    let mut buf_a = [0u8; 8192];
    let mut buf_b = [0u8; 8192];
    loop {
        let n = match file_a.read(&mut buf_a) {
            Ok(n) => n,
            Err(_) => return false,
        };
        if n == 0 {
            return true;
        }
        if file_b.read_exact(&mut buf_b[..n]).is_err() || buf_a[..n] != buf_b[..n] {
            return false;
        }
    }
}

fn live_matches_record(record: &StartupBackupRecord, backup_dirs: &BackupDirs) -> bool {
    if record.location.is_registry() {
        open_run_key(record.location, false)
            .and_then(|key| key.get_raw_value(&record.entry_name))
            .is_ok_and(|live| registry_value_matches(&live, record))
    } else {
        let Ok(folder) = known_startup_folder(record.location) else {
            return false;
        };
        record_payload(record, backup_dirs)
            .is_some_and(|payload| files_equal(&folder.join(&record.entry_name), &payload))
    }
}

fn disable_startup_item(item: &StartupItem, backup_dirs: &BackupDirs) -> Result<(), StartupError> {
    if item.location.is_registry() {
        disable_registry_item(item.location, &item.entry_name, backup_dirs)
    } else {
        let folder = known_startup_folder(item.location).map_err(StartupError::Windows)?;
        disable_folder_item_in(item.location, &folder, &item.entry_name, backup_dirs)
    }
}

fn enable_startup_item(item: &StartupItem, backup_dirs: &BackupDirs) -> Result<(), StartupError> {
    if item.location.is_registry() {
        enable_registry_item(item.location, &item.entry_name, backup_dirs)
    } else {
        let folder = known_startup_folder(item.location).map_err(StartupError::Windows)?;
        enable_folder_item_in(item.location, &folder, &item.entry_name, backup_dirs)
    }
}

fn disable_registry_item(
    location: StartupLocation,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), StartupError> {
    validate_reg_value_name(entry_name).map_err(|_| StartupError::Unsupported)?;
    backup_dirs.ensure()?;

    let key = open_run_key(location, true).map_err(missing_or)?;
    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);
    let record = match load_record(&record_path, location, entry_name) {
        Ok(record) => record,
        Err(StartupError::BackupMissing) => {
            let raw = key.get_raw_value(entry_name).map_err(missing_or)?;
            let kind = RegStringKind::from_reg_type(raw.vtype).ok_or(StartupError::Unsupported)?;
            let record = StartupBackupRecord {
                version: BACKUP_VERSION,
                location,
                entry_name: entry_name.to_string(),
                reg_kind: Some(kind),
                raw_bytes: Some(raw.bytes),
                backup_file: None,
            };
            create_record(&backup_dirs.items, &record_path, &record)?;
            record
        }
        Err(e) => return Err(e),
    };
    let live = key.get_raw_value(entry_name).map_err(missing_or)?;
    if !registry_value_matches(&live, &record) {
        return Err(StartupError::EntryExists);
    }
    key.delete_value(entry_name).map_err(missing_or)
}

fn enable_registry_item(
    location: StartupLocation,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), StartupError> {
    validate_reg_value_name(entry_name).map_err(|_| StartupError::Unsupported)?;
    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);

    let record = load_record(&record_path, location, entry_name)?;
    let reg_kind = record.reg_kind.ok_or(StartupError::BackupInvalid)?;
    let raw_bytes = record.raw_bytes.clone().ok_or(StartupError::BackupInvalid)?;

    let key = open_run_key(location, true)?;
    match key.get_raw_value(&record.entry_name) {
        Ok(live) if registry_value_matches(&live, &record) => {
            discard_record(&record_path, &record, backup_dirs);
            return Ok(());
        }
        Ok(_) => return Err(StartupError::EntryExists),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }

    let val = RegValue {
        vtype: reg_kind.into_reg_type(),
        bytes: raw_bytes,
    };
    key.set_raw_value(&record.entry_name, &val)?;
    let _ = fs::remove_file(&record_path);
    Ok(())
}

fn disable_folder_item_in(
    location: StartupLocation,
    folder: &Path,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), StartupError> {
    validate_relative_name(entry_name).map_err(|_| StartupError::Unsupported)?;
    backup_dirs.ensure()?;

    let live_path = folder.join(entry_name);
    if !is_regular_startup_file(&live_path, entry_name) {
        return Err(StartupError::Missing);
    }

    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);
    let payload_path = match load_record(&record_path, location, entry_name) {
        Ok(record) => record_payload(&record, backup_dirs).ok_or(StartupError::BackupInvalid)?,
        Err(StartupError::BackupMissing) => {
            let payload_rel = backup_dirs.free_payload_name(&key_hash)?;
            let payload_path = backup_dirs.payload_path(&payload_rel)?;
            copy_startup_file(&live_path, &payload_path)?;
            let record = StartupBackupRecord {
                version: BACKUP_VERSION,
                location,
                entry_name: entry_name.to_string(),
                reg_kind: None,
                raw_bytes: None,
                backup_file: Some(payload_rel),
            };
            if let Err(e) = create_record(&backup_dirs.items, &record_path, &record) {
                let _ = fs::remove_file(&payload_path);
                return Err(e);
            }
            payload_path
        }
        Err(e) => return Err(e),
    };
    if !files_equal(&live_path, &payload_path) {
        return Err(StartupError::EntryExists);
    }
    fs::remove_file(&live_path).map_err(missing_or)
}

fn enable_folder_item_in(
    location: StartupLocation,
    folder: &Path,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), StartupError> {
    validate_relative_name(entry_name).map_err(|_| StartupError::Unsupported)?;
    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);

    let record = load_record(&record_path, location, entry_name)?;
    let payload_path = record_payload(&record, backup_dirs).ok_or(StartupError::BackupInvalid)?;
    let payload_meta = match fs::symlink_metadata(&payload_path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(StartupError::BackupMissing),
        Err(e) => return Err(e.into()),
    };
    if !payload_meta.is_file() || (payload_meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        return Err(StartupError::BackupInvalid);
    }
    let live_path = folder.join(&record.entry_name);
    if fs::symlink_metadata(&live_path).is_ok() {
        if files_equal(&live_path, &payload_path) {
            discard_record(&record_path, &record, backup_dirs);
            return Ok(());
        }
        return Err(StartupError::EntryExists);
    }
    if !folder.is_dir() {
        fs::create_dir_all(folder)?;
    }
    copy_startup_file(&payload_path, &live_path)?;

    let _ = fs::remove_file(&record_path);
    let _ = fs::remove_file(&payload_path);
    Ok(())
}

fn copy_startup_file(source: &Path, destination: &Path) -> Result<(), StartupError> {
    use windows_sys::Win32::Storage::FileSystem::CopyFileW;

    let source: Vec<u16> = source.as_os_str().encode_wide().chain([0]).collect();
    let destination_wide: Vec<u16> = destination.as_os_str().encode_wide().chain([0]).collect();
    let copied = unsafe { CopyFileW(source.as_ptr(), destination_wide.as_ptr(), 1) };
    if copied == 0 {
        let error = io::Error::last_os_error();
        return Err(if error.kind() == io::ErrorKind::AlreadyExists {
            StartupError::EntryExists
        } else {
            error.into()
        });
    }
    Ok(())
}

struct InspectedFile {
    command: String,
    target_path: Option<PathBuf>,
    icon: Option<IconSource>,
}

fn display_name_for_file(entry_name: &str) -> String {
    let lower = entry_name.to_ascii_lowercase();
    if lower.ends_with(".lnk") || lower.ends_with(".url") {
        entry_name[..entry_name.len() - 4].to_string()
    } else {
        entry_name.to_string()
    }
}

fn inspect_startup_file(path: &Path, entry_name: &str) -> InspectedFile {
    let lower = entry_name.to_ascii_lowercase();
    if lower.ends_with(".url") {
        if let Some(parsed) = parse_url_shortcut(path) {
            return parsed;
        }
    } else if lower.ends_with(".lnk") {
        if let Some(parsed) = parse_lnk_shortcut(path) {
            return parsed;
        }
    }
    let target_path = if lower.ends_with(".exe") {
        Some(path.to_path_buf())
    } else {
        None
    };
    let icon = if lower.ends_with(".exe") || lower.ends_with(".ico") {
        icon_from_local_path(path)
    } else {
        None
    };
    InspectedFile {
        command: path.display().to_string(),
        target_path,
        icon,
    }
}

fn read_capped(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(limit).read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn parse_url_shortcut(path: &Path) -> Option<InspectedFile> {
    let bytes = read_capped(path, MAX_URL_BYTES)?;
    let text = String::from_utf8_lossy(&bytes);
    let mut in_section = false;
    let mut url: Option<String> = None;
    let mut icon_file: Option<String> = None;
    let mut icon_index: i32 = 0;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_section = line.eq_ignore_ascii_case("[InternetShortcut]");
            continue;
        }
        if !in_section {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("URL") && !val.is_empty() {
                url = Some(val.to_string());
            } else if key.eq_ignore_ascii_case("IconFile") && !val.is_empty() {
                icon_file = Some(val.to_string());
            } else if key.eq_ignore_ascii_case("IconIndex") {
                if let Ok(idx) = val.parse::<i32>() {
                    icon_index = idx;
                }
            }
        }
    }

    let command = url.unwrap_or_else(|| path.display().to_string());
    let icon = icon_file
        .as_deref()
        .and_then(|f| icon_from_path_and_index(&expand_env(f), icon_index));

    Some(InspectedFile {
        command,
        target_path: None,
        icon,
    })
}

fn parse_lnk_shortcut(path: &Path) -> Option<InspectedFile> {
    let data = read_capped(path, MAX_LNK_BYTES)?;
    let parsed = parse_lnk_bytes(&data)?;
    let target_path = parsed
        .local_path
        .as_deref()
        .map(expand_env)
        .filter(|p| is_safe_local_path_str(p))
        .map(PathBuf::from);
    let command = match (&parsed.local_path, &parsed.arguments) {
        (Some(p), Some(args)) if !args.is_empty() => format!("\"{}\" {}", p, args),
        (Some(p), _) => p.clone(),
        (None, _) => path.display().to_string(),
    };
    let icon = parsed
        .icon_location
        .as_deref()
        .and_then(|loc| icon_from_path_and_index(&expand_env(loc), parsed.icon_index))
        .or_else(|| target_path.as_deref().and_then(icon_from_local_path));

    Some(InspectedFile {
        command,
        target_path,
        icon,
    })
}

struct ParsedLnk {
    local_path: Option<String>,
    arguments: Option<String>,
    icon_location: Option<String>,
    icon_index: i32,
}

fn read_u16_le(data: &[u8], off: usize) -> Option<u16> {
    let slice = data.get(off..off + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(data: &[u8], off: usize) -> Option<u32> {
    let slice = data.get(off..off + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i32_le(data: &[u8], off: usize) -> Option<i32> {
    let slice = data.get(off..off + 4)?;
    Some(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_cstr_ansi(data: &[u8], off: usize) -> Option<String> {
    let slice = data.get(off..)?;
    let end = slice.iter().position(|&b| b == 0)?;
    Some(String::from_utf8_lossy(&slice[..end]).into_owned())
}

fn read_cstr_utf16(data: &[u8], off: usize) -> Option<String> {
    let slice = data.get(off..)?;
    let mut units = Vec::new();
    for chunk in slice.chunks_exact(2) {
        let u = u16::from_le_bytes([chunk[0], chunk[1]]);
        if u == 0 {
            return Some(String::from_utf16_lossy(&units));
        }
        units.push(u);
    }
    None
}

fn read_counted_string(data: &[u8], pos: &mut usize, unicode: bool) -> Option<String> {
    let count = read_u16_le(data, *pos)? as usize;
    *pos = pos.checked_add(2)?;
    if unicode {
        let byte_len = count.checked_mul(2)?;
        let end = pos.checked_add(byte_len)?;
        let slice = data.get(*pos..end)?;
        *pos = end;
        let units: Vec<u16> = slice
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&units))
    } else {
        let end = pos.checked_add(count)?;
        let slice = data.get(*pos..end)?;
        *pos = end;
        Some(String::from_utf8_lossy(slice).into_owned())
    }
}

fn parse_lnk_bytes(data: &[u8]) -> Option<ParsedLnk> {
    const LNK_CLSID: [u8; 16] = [
        0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x46,
    ];
    if data.len() < 0x4C || read_u32_le(data, 0)? != 0x4C || data.get(4..20)? != LNK_CLSID.as_slice()
    {
        return None;
    }
    let flags = read_u32_le(data, 0x14)?;
    let icon_index = read_i32_le(data, 0x38)?;
    let mut pos = 0x4Cusize;

    if (flags & 0x01) != 0 {
        let id_list_size = read_u16_le(data, pos)? as usize;
        pos = pos.checked_add(2)?.checked_add(id_list_size)?;
        if pos > data.len() {
            return None;
        }
    }

    let mut local_path: Option<String> = None;
    if (flags & 0x02) != 0 {
        let info_size = read_u32_le(data, pos)? as usize;
        let info_end = pos.checked_add(info_size)?;
        let info = data.get(pos..info_end)?;
        if info.len() >= 0x1C {
            let header_size = read_u32_le(info, 4)? as usize;
            let info_flags = read_u32_le(info, 8)?;
            if (info_flags & 0x01) != 0 {
                if header_size >= 0x24 && info.len() >= 0x24 {
                    let base_off = read_u32_le(info, 0x1C)? as usize;
                    let suffix_off = read_u32_le(info, 0x20)? as usize;
                    if let Some(mut base) = read_cstr_utf16(info, base_off) {
                        if let Some(suffix) = read_cstr_utf16(info, suffix_off) {
                            base.push_str(&suffix);
                        }
                        if !base.is_empty() {
                            local_path = Some(base);
                        }
                    }
                }
                if local_path.is_none() {
                    let base_off = read_u32_le(info, 0x10)? as usize;
                    let suffix_off = read_u32_le(info, 0x18)? as usize;
                    if let Some(mut base) = read_cstr_ansi(info, base_off) {
                        if let Some(suffix) = read_cstr_ansi(info, suffix_off) {
                            base.push_str(&suffix);
                        }
                        if !base.is_empty() {
                            local_path = Some(base);
                        }
                    }
                }
            }
        }
        pos = info_end;
    }

    let unicode = (flags & 0x80) != 0;
    if (flags & 0x04) != 0 {
        let _ = read_counted_string(data, &mut pos, unicode);
    }
    if (flags & 0x08) != 0 {
        let _ = read_counted_string(data, &mut pos, unicode);
    }
    if (flags & 0x10) != 0 {
        let _ = read_counted_string(data, &mut pos, unicode);
    }
    let arguments = if (flags & 0x20) != 0 {
        read_counted_string(data, &mut pos, unicode).filter(|s| !s.is_empty())
    } else {
        None
    };
    let icon_location = if (flags & 0x40) != 0 {
        read_counted_string(data, &mut pos, unicode).filter(|s| !s.is_empty())
    } else {
        None
    };

    Some(ParsedLnk {
        local_path,
        arguments,
        icon_location,
        icon_index,
    })
}

fn expand_env(text: &str) -> String {
    use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
    if !text.contains('%') {
        return text.to_string();
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let needed = unsafe { ExpandEnvironmentStringsW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if needed == 0 {
        return text.to_string();
    }
    let mut buf = vec![0u16; needed as usize];
    let written = unsafe { ExpandEnvironmentStringsW(wide.as_ptr(), buf.as_mut_ptr(), needed) };
    if written == 0 || written > needed {
        return text.to_string();
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn is_safe_local_path_str(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
        return false;
    }
    let bytes = trimmed.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

fn extract_command_target(raw: &str) -> Option<PathBuf> {
    let expanded = expand_env(raw.trim());
    let candidate = if let Some(rest) = expanded.strip_prefix('"') {
        let end = rest.find('"')?;
        &rest[..end]
    } else {
        let lower = expanded.to_ascii_lowercase();
        let mut found = None;
        for ext in [".exe", ".com", ".bat", ".cmd"] {
            let mut from = 0;
            while let Some(pos) = lower[from..].find(ext) {
                let end = from + pos + ext.len();
                let at_boundary = expanded[end..]
                    .chars()
                    .next()
                    .map(|c| c.is_whitespace())
                    .unwrap_or(true);
                if at_boundary {
                    found = Some(&expanded[..end]);
                    break;
                }
                from = end;
            }
            if found.is_some() {
                break;
            }
        }
        found.unwrap_or_else(|| expanded.split_whitespace().next().unwrap_or(""))
    };
    let candidate = candidate.trim();
    if !is_safe_local_path_str(candidate) {
        return None;
    }
    Some(PathBuf::from(candidate))
}

fn icon_from_local_path(path: &Path) -> Option<IconSource> {
    let s = path.to_str()?;
    icon_from_path_and_index(s, 0)
}

fn icon_from_path_and_index(path_str: &str, index: i32) -> Option<IconSource> {
    let trimmed = path_str.trim().trim_matches('"');
    if !is_safe_local_path_str(trimmed) {
        return None;
    }
    let path = PathBuf::from(trimmed);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())?;
    if !path.is_file() {
        return None;
    }
    match ext.as_str() {
        "png" => Some(IconSource::Image { path, plate: None }),
        "exe" | "dll" | "ico" | "cpl" | "ocx" => Some(IconSource::Resource { path, index }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "overload_startup_test_{}_{}_{}",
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
    fn relative_name_validation_rejects_traversal_and_reserved() {
        assert!(validate_relative_name("Discord.lnk").is_ok());
        assert!(validate_relative_name("My App.url").is_ok());
        assert!(validate_relative_name("").is_err());
        assert!(validate_relative_name(".").is_err());
        assert!(validate_relative_name("..").is_err());
        assert!(validate_relative_name("..\\evil.lnk").is_err());
        assert!(validate_relative_name("sub/app.lnk").is_err());
        assert!(validate_relative_name("C:app.lnk").is_err());
        assert!(validate_relative_name("app.lnk:ads").is_err());
        assert!(validate_relative_name("app.lnk ").is_err());
        assert!(validate_relative_name("app.lnk.").is_err());
        assert!(validate_relative_name("CON.lnk").is_err());
        assert!(validate_relative_name("nul").is_err());
        assert!(validate_relative_name("COM1.url").is_err());
        assert!(validate_relative_name("bad\0name.lnk").is_err());
    }

    #[test]
    fn startup_approved_binary_decoding_is_honest() {
        let enabled_02 = RegValue {
            vtype: RegType::REG_BINARY,
            bytes: vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
        let enabled_06 = RegValue {
            vtype: RegType::REG_BINARY,
            bytes: vec![0x06, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
        let disabled_03 = RegValue {
            vtype: RegType::REG_BINARY,
            bytes: vec![0x03, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8],
        };
        let disabled_07 = RegValue {
            vtype: RegType::REG_BINARY,
            bytes: vec![0x07, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8],
        };
        let empty = RegValue {
            vtype: RegType::REG_BINARY,
            bytes: vec![],
        };
        assert!(!startup_approved_is_disabled(&enabled_02));
        assert!(!startup_approved_is_disabled(&enabled_06));
        assert!(startup_approved_is_disabled(&disabled_03));
        assert!(startup_approved_is_disabled(&disabled_07));
        assert!(!startup_approved_is_disabled(&empty));
    }

    #[test]
    fn utf16_raw_registry_decoding_preserves_text() {
        let text = "%ProgramFiles%\\App\\app.exe --minimized";
        let bytes: Vec<u8> = text
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode_utf16_reg_bytes(&bytes), text);
    }

    #[test]
    fn folder_disable_restore_and_refuse_overwrite() {
        let tmp = TempDir::new("folder_roundtrip");
        let startup_dir = tmp.path().join("Startup");
        let backup_dirs = BackupDirs::from_root(tmp.path().join("Backup"));
        fs::create_dir_all(&startup_dir).unwrap();

        let shortcut_path = startup_dir.join("Example.url");
        let original = b"[InternetShortcut]\r\nURL=https://example.com\r\n";
        fs::write(&shortcut_path, original).unwrap();
        let zone_path = startup_dir.join("Example.url:Zone.Identifier");
        let zone = b"[ZoneTransfer]\r\nZoneId=3\r\n";
        let has_zone_stream = fs::write(&zone_path, zone).is_ok();

        disable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        )
        .unwrap();
        assert!(!shortcut_path.exists());

        let mut merged = BTreeMap::new();
        merge_backed_up_items(&backup_dirs, false, &mut merged);
        assert_eq!(merged.len(), 1);
        let disabled_item = merged.values().next().unwrap();
        assert_eq!(disabled_item.status, StartupStatus::Disabled);
        assert_eq!(disabled_item.command, "https://example.com");

        fs::write(&shortcut_path, b"recreated by app").unwrap();
        let overwrite_err = enable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        );
        assert_eq!(overwrite_err, Err(StartupError::EntryExists));
        assert_eq!(fs::read(&shortcut_path).unwrap(), b"recreated by app");

        fs::remove_file(&shortcut_path).unwrap();
        enable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        )
        .unwrap();
        assert_eq!(fs::read(&shortcut_path).unwrap(), original);
        if has_zone_stream {
            assert_eq!(fs::read(&zone_path).unwrap(), zone);
        }

        disable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        )
        .unwrap();
        fs::write(&shortcut_path, original).unwrap();
        if has_zone_stream {
            fs::write(&zone_path, zone).unwrap();
        }
        enable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        )
        .unwrap();
        assert_eq!(fs::read(&shortcut_path).unwrap(), original);
        assert_eq!(fs::read_dir(&backup_dirs.items).unwrap().count(), 0);
        assert_eq!(fs::read_dir(&backup_dirs.files).unwrap().count(), 0);

        disable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        )
        .unwrap();
        let location = StartupLocation::UserStartupFolder;
        let hash = hash_canonical_id(&canonical_id(location, "Example.url"));
        let record_path = backup_dirs.record_path(&hash);
        let saved_record = fs::read(&record_path).unwrap();
        let record = load_record(&record_path, location, "Example.url").unwrap();
        let payload = record_payload(&record, &backup_dirs).unwrap();
        let recreated = b"[InternetShortcut]\r\nURL=https://example.org\r\n";
        fs::write(&shortcut_path, recreated).unwrap();
        assert_eq!(
            disable_folder_item_in(location, &startup_dir, "Example.url", &backup_dirs),
            Err(StartupError::EntryExists)
        );
        assert_eq!(fs::read(&shortcut_path).unwrap(), recreated);
        assert_eq!(fs::read(&record_path).unwrap(), saved_record);
        assert_eq!(fs::read(&payload).unwrap(), original);
        assert_eq!(fs::read_dir(&backup_dirs.items).unwrap().count(), 1);
        assert_eq!(fs::read_dir(&backup_dirs.files).unwrap().count(), 1);
        fs::remove_file(&shortcut_path).unwrap();
        enable_folder_item_in(location, &startup_dir, "Example.url", &backup_dirs).unwrap();
        assert_eq!(fs::read(&shortcut_path).unwrap(), original);
        if has_zone_stream {
            assert_eq!(fs::read(&zone_path).unwrap(), zone);
        }
        assert_eq!(fs::read_dir(&backup_dirs.items).unwrap().count(), 0);
        assert_eq!(fs::read_dir(&backup_dirs.files).unwrap().count(), 0);
    }

    #[test]
    fn registry_backup_preserves_type_and_bytes_on_conflict() {
        let tmp = TempDir::new("registry_conflict");
        let dirs = BackupDirs::from_root(tmp.path().join("Backup"));
        dirs.ensure().unwrap();
        let location = StartupLocation::HkcuRun;
        let path = dirs.record_path(&hash_canonical_id(&canonical_id(location, "Demo")));
        let original = StartupBackupRecord {
            version: BACKUP_VERSION,
            location,
            entry_name: "Demo".to_string(),
            reg_kind: Some(RegStringKind::ExpandSz),
            raw_bytes: Some(vec![65, 0, 0, 0]),
            backup_file: None,
        };
        create_record(&dirs.items, &path, &original).unwrap();
        let mut changed = original.clone();
        changed.raw_bytes = Some(vec![66, 0, 0, 0]);
        assert_eq!(
            create_record(&dirs.items, &path, &changed),
            Err(StartupError::EntryExists)
        );
        let saved = load_record(&path, location, "demo").unwrap();
        let mut value = RegValue {
            vtype: RegType::REG_EXPAND_SZ,
            bytes: original.raw_bytes.unwrap(),
        };
        assert!(registry_value_matches(&value, &saved));
        value.vtype = RegType::REG_SZ;
        assert!(!registry_value_matches(&value, &saved));
        value.vtype = RegType::REG_EXPAND_SZ;
        value.bytes = changed.raw_bytes.unwrap();
        assert!(!registry_value_matches(&value, &saved));
        assert_eq!(fs::read_dir(&dirs.items).unwrap().count(), 1);
    }

    #[test]
    fn tampered_backup_relative_name_is_rejected() {
        let bad_entry = StartupBackupRecord {
            version: BACKUP_VERSION,
            location: StartupLocation::UserStartupFolder,
            entry_name: "..\\escape.lnk".to_string(),
            reg_kind: None,
            raw_bytes: None,
            backup_file: Some("valid.bak".to_string()),
        };
        assert!(validate_backup_record(&bad_entry).is_err());

        let bad_payload = StartupBackupRecord {
            version: BACKUP_VERSION,
            location: StartupLocation::UserStartupFolder,
            entry_name: "safe.lnk".to_string(),
            reg_kind: None,
            raw_bytes: None,
            backup_file: Some("..\\secret.bak".to_string()),
        };
        assert!(validate_backup_record(&bad_payload).is_err());
    }

    #[test]
    fn command_target_extraction_handles_quoted_unquoted_and_rejects_unc() {
        assert_eq!(
            extract_command_target("\"C:\\Program Files\\Tool\\tool.exe\" --silent"),
            Some(PathBuf::from("C:\\Program Files\\Tool\\tool.exe"))
        );
        assert_eq!(
            extract_command_target("C:\\Windows\\System32\\notepad.exe /A"),
            Some(PathBuf::from("C:\\Windows\\System32\\notepad.exe"))
        );
        assert_eq!(
            extract_command_target("\\\\server\\share\\app.exe"),
            None
        );
    }

    #[test]
    fn os_disabled_toggle_is_refused() {
        let item = StartupItem {
            id: "hkcu_run:demo".to_string(),
            name: "demo".to_string(),
            entry_name: "demo".to_string(),
            location: StartupLocation::HkcuRun,
            status: StartupStatus::DisabledByWindows,
            command: "C:\\demo.exe".to_string(),
            target_path: Some(PathBuf::from("C:\\demo.exe")),
            icon: None,
            reg_kind: Some(RegStringKind::Sz),
            has_backup_conflict: false,
        };
        assert!(!item.status.can_toggle());
        assert!(toggle_startup_item(&item).is_err());
        assert!(set_startup_enabled(&item, true).is_err());
        assert!(set_startup_enabled(&item, false).is_err());
    }
}
