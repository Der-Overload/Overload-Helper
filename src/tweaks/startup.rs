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
    fn for_scope(machine_wide: bool) -> Result<Self, String> {
        let root = if machine_wide {
            use windows_sys::Win32::UI::Shell::FOLDERID_ProgramFiles;
            known_folder(&FOLDERID_ProgramFiles)?.join("OverloadOptimizer")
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

    fn check(&self) -> Result<(), String> {
        for dir in self.root.parent().into_iter().chain([self.root.as_path(), &self.items, &self.files]) {
            match fs::symlink_metadata(dir) {
                Ok(meta) if meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {}
                Ok(_) => return Err(format!("Invalid startup backup directory: {}", dir.display())),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(())
    }

    fn ensure(&self) -> Result<(), String> {
        fs::create_dir_all(&self.items).map_err(|e| e.to_string())?;
        fs::create_dir_all(&self.files).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn record_path(&self, key_hash: &str) -> PathBuf {
        self.items.join(format!("{}.json", key_hash))
    }

    fn payload_name(key_hash: &str) -> String {
        format!("{}.bak", key_hash)
    }

    fn payload_path(&self, relative_name: &str) -> Result<PathBuf, String> {
        validate_relative_name(relative_name)?;
        Ok(self.files.join(relative_name))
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
        let backup_dirs = BackupDirs::for_scope(machine_wide)?;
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

pub fn set_startup_enabled(item: &StartupItem, enable: bool) -> Result<StartupStatus, String> {
    if item.status == StartupStatus::DisabledByWindows {
        return Err(
            "Startup entry is disabled by Windows; manage it in Task Manager or Windows Settings"
                .to_string(),
        );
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
            return Err(
                "Startup entry is disabled by Windows; manage it in Task Manager or Windows Settings"
                    .to_string(),
            );
        }
        disable_startup_item(item, &backup_dirs)?;
        Ok(StartupStatus::Disabled)
    }
}

pub fn toggle_startup_item(item: &StartupItem) -> Result<StartupStatus, String> {
    match item.status {
        StartupStatus::Enabled => set_startup_enabled(item, false),
        StartupStatus::Disabled => set_startup_enabled(item, true),
        StartupStatus::DisabledByWindows => Err(
            "Startup entry is disabled by Windows; manage it in Task Manager or Windows Settings"
                .to_string(),
        ),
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
            existing.has_backup_conflict = true;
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

fn write_file_create_new_atomic(dir: &Path, final_path: &Path, data: &[u8]) -> Result<(), String> {
    if final_path.exists() {
        return Err("Backup target already exists; refusing to overwrite".to_string());
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = dir.join(format!("startup.{}.{}.tmp", std::process::id(), seq));
    let write_res = (|| -> io::Result<()> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        f.write_all(data)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e.to_string());
    }
    match fs::hard_link(&tmp_path, final_path) {
        Ok(()) => {
            let _ = fs::remove_file(&tmp_path);
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let _ = fs::remove_file(&tmp_path);
            Err("Backup target already exists; refusing to overwrite".to_string())
        }
        Err(_) => {
            let _ = fs::remove_file(&tmp_path);
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(final_path)
                .map_err(|err| {
                    if err.kind() == io::ErrorKind::AlreadyExists {
                        "Backup target already exists; refusing to overwrite".to_string()
                    } else {
                        err.to_string()
                    }
                })?;
            if let Err(err) = f.write_all(data).and_then(|_| f.sync_all()) {
                drop(f);
                let _ = fs::remove_file(final_path);
                return Err(err.to_string());
            }
            Ok(())
        }
    }
}

fn disable_startup_item(item: &StartupItem, backup_dirs: &BackupDirs) -> Result<(), String> {
    if item.location.is_registry() {
        disable_registry_item(item.location, &item.entry_name, backup_dirs)
    } else {
        let folder = known_startup_folder(item.location)?;
        disable_folder_item_in(item.location, &folder, &item.entry_name, backup_dirs)
    }
}

fn enable_startup_item(item: &StartupItem, backup_dirs: &BackupDirs) -> Result<(), String> {
    if item.location.is_registry() {
        enable_registry_item(item.location, &item.entry_name, backup_dirs)
    } else {
        let folder = known_startup_folder(item.location)?;
        enable_folder_item_in(item.location, &folder, &item.entry_name, backup_dirs)
    }
}

fn disable_registry_item(
    location: StartupLocation,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), String> {
    validate_reg_value_name(entry_name)?;
    backup_dirs.ensure()?;

    let key = open_run_key(location, true).map_err(|e| e.to_string())?;
    let raw_val = key.get_raw_value(entry_name).map_err(|e| e.to_string())?;
    let reg_kind = RegStringKind::from_reg_type(raw_val.vtype)
        .ok_or_else(|| "Unsupported registry value type; expected REG_SZ or REG_EXPAND_SZ".to_string())?;

    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);

    let record = StartupBackupRecord {
        version: BACKUP_VERSION,
        location,
        entry_name: entry_name.to_string(),
        reg_kind: Some(reg_kind),
        raw_bytes: Some(raw_val.bytes),
        backup_file: None,
    };
    let json = serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?;
    write_file_create_new_atomic(&backup_dirs.items, &record_path, &json)?;

    if let Err(e) = key.delete_value(entry_name) {
        let _ = fs::remove_file(&record_path);
        return Err(e.to_string());
    }
    Ok(())
}

fn enable_registry_item(
    location: StartupLocation,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), String> {
    validate_reg_value_name(entry_name)?;
    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);

    let raw = fs::read_to_string(&record_path)
        .map_err(|_| "No durable backup found for this startup entry".to_string())?;
    let record: StartupBackupRecord = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    validate_backup_record(&record)?;
    if record.location != location
        || record.entry_name.to_lowercase() != entry_name.to_lowercase()
    {
        return Err("Backup record does not match requested startup entry".to_string());
    }

    let reg_kind = record
        .reg_kind
        .ok_or_else(|| "Missing registry value type in backup".to_string())?;
    let raw_bytes = record
        .raw_bytes
        .ok_or_else(|| "Missing registry raw bytes in backup".to_string())?;

    let key = open_run_key(location, true).map_err(|e| e.to_string())?;
    match key.get_raw_value(&record.entry_name) {
        Ok(_) => {
            return Err(
                "Startup registry entry already exists; refusing to overwrite".to_string(),
            );
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }

    let val = RegValue {
        vtype: reg_kind.into_reg_type(),
        bytes: raw_bytes,
    };
    key.set_raw_value(&record.entry_name, &val)
        .map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&record_path);
    Ok(())
}

fn disable_folder_item_in(
    location: StartupLocation,
    folder: &Path,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), String> {
    validate_relative_name(entry_name)?;
    backup_dirs.ensure()?;

    let live_path = folder.join(entry_name);
    if !is_regular_startup_file(&live_path, entry_name) {
        return Err("Startup file is missing or not a regular file".to_string());
    }

    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);
    let payload_rel = BackupDirs::payload_name(&key_hash);
    let payload_path = backup_dirs.payload_path(&payload_rel)?;

    if record_path.exists() || payload_path.exists() {
        return Err("Backup already exists for this startup file; refusing to overwrite".to_string());
    }

    copy_startup_file(&live_path, &payload_path)?;

    let record = StartupBackupRecord {
        version: BACKUP_VERSION,
        location,
        entry_name: entry_name.to_string(),
        reg_kind: None,
        raw_bytes: None,
        backup_file: Some(payload_rel),
    };
    let json = match serde_json::to_vec_pretty(&record) {
        Ok(j) => j,
        Err(e) => {
            let _ = fs::remove_file(&payload_path);
            return Err(e.to_string());
        }
    };
    if let Err(e) = write_file_create_new_atomic(&backup_dirs.items, &record_path, &json) {
        let _ = fs::remove_file(&payload_path);
        return Err(e);
    }

    if let Err(e) = fs::remove_file(&live_path) {
        let _ = fs::remove_file(&record_path);
        let _ = fs::remove_file(&payload_path);
        return Err(e.to_string());
    }
    Ok(())
}

fn enable_folder_item_in(
    location: StartupLocation,
    folder: &Path,
    entry_name: &str,
    backup_dirs: &BackupDirs,
) -> Result<(), String> {
    validate_relative_name(entry_name)?;
    let id = canonical_id(location, entry_name);
    let key_hash = hash_canonical_id(&id);
    let record_path = backup_dirs.record_path(&key_hash);

    let raw = fs::read_to_string(&record_path)
        .map_err(|_| "No durable backup found for this startup file".to_string())?;
    let record: StartupBackupRecord = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    validate_backup_record(&record)?;
    if record.location != location
        || record.entry_name.to_lowercase() != entry_name.to_lowercase()
    {
        return Err("Backup record does not match requested startup file".to_string());
    }

    let payload_rel = record
        .backup_file
        .as_deref()
        .ok_or_else(|| "Missing backup payload name".to_string())?;
    let payload_path = backup_dirs.payload_path(payload_rel)?;
    let payload_meta = fs::symlink_metadata(&payload_path).map_err(|e| e.to_string())?;
    if !payload_meta.is_file() || (payload_meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        return Err("Backup payload is not a regular file".to_string());
    }
    let live_path = folder.join(&record.entry_name);
    if !folder.is_dir() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    copy_startup_file(&payload_path, &live_path)?;

    let _ = fs::remove_file(&record_path);
    let _ = fs::remove_file(&payload_path);
    Ok(())
}

fn copy_startup_file(source: &Path, destination: &Path) -> Result<(), String> {
    use windows_sys::Win32::Storage::FileSystem::CopyFileW;

    let source: Vec<u16> = source.as_os_str().encode_wide().chain([0]).collect();
    let destination_wide: Vec<u16> = destination.as_os_str().encode_wide().chain([0]).collect();
    let copied = unsafe { CopyFileW(source.as_ptr(), destination_wide.as_ptr(), 1) };
    if copied == 0 {
        return Err(io::Error::last_os_error().to_string());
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
        assert!(overwrite_err.is_err());
        assert_eq!(fs::read(&shortcut_path).unwrap(), b"recreated by app");

        let backup_overwrite_err = disable_folder_item_in(
            StartupLocation::UserStartupFolder,
            &startup_dir,
            "Example.url",
            &backup_dirs,
        );
        assert!(backup_overwrite_err.is_err());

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
