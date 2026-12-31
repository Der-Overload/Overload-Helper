use crate::config::AppSettings;
use crate::system::exec::{
    delete_reg_value, read_dword, run_process, write_dword, Hive, RunError,
};
use crate::system::http::{self, HttpError};
use crate::tweaks::runtimes::{self, ComponentId, ComponentStatus};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

const CATALOG_SEARCH: &str = "https://www.catalog.update.microsoft.com/Search.aspx?q=";
const CATALOG_DETAILS: &str =
    "https://www.catalog.update.microsoft.com/ScopedViewInline.aspx?updateid=";
const CATALOG_DOWNLOAD: &str = "https://www.catalog.update.microsoft.com/DownloadDialog.aspx";
const NVIDIA_LOOKUP: &str = "https://www.nvidia.com/Download/API/lookupValueSearch.aspx";
const NVIDIA_DRIVERS: &str =
    "https://gfwsl.geforce.com/services_toolkit/services/com/nvidia/services/AjaxDriverService.php";
const CATALOG_THREADS: usize = 6;
const CATALOG_PAGES: usize = 6;
const CATALOG_DETAILS_PER_KEY: usize = 40;
const CATALOG_TIME_BUDGET: Duration = Duration::from_secs(180);
const CATALOG_KEY_BUDGET: Duration = Duration::from_secs(30);
const RESTORE_KEY: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore";
const RESTORE_POLICY: &str = "SOFTWARE\\Policies\\Microsoft\\Windows NT\\SystemRestore";
const RESTORE_FREQUENCY: &str = "SystemRestorePointCreationFrequency";
const EXCLUDED_ENUMERATORS: &[&str] = &[
    "SWD",
    "ROOT",
    "HTREE",
    "STORAGE",
    "UMB",
    "BTHENUM",
    "BTHLE",
    "BTHLEDEVICE",
];
const EXCLUDED_CLASSES: &[&str] = &[
    "volume",
    "volumesnapshot",
    "processor",
    "computer",
    "legacydriver",
    "softwaredevice",
    "audioendpoint",
    "printqueue",
];
const GENERIC_ACPI_PREFIXES: &[&str] = &["PNP", "MSFT", "ACPI", "FIXEDBUTTON", "THERMALZONE"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DriverDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeviceKind {
    Display,
    Audio,
    Network,
    Bluetooth,
    Storage,
    Chipset,
    Usb,
    Input,
    Camera,
    Firmware,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub instance_id: String,
    pub name: String,
    pub class: String,
    pub manufacturer: String,
    pub hardware_ids: Vec<String>,
    pub compatible_ids: Vec<String>,
    pub version: String,
    pub date: Option<DriverDate>,
    pub provider: String,
    pub inf: String,
    pub matching_id: String,
    pub problem: u32,
}

impl Device {
    pub fn kind(&self) -> DeviceKind {
        match self.class.to_ascii_lowercase().as_str() {
            "display" => DeviceKind::Display,
            "media" | "audioprocessingobject" => DeviceKind::Audio,
            "net" => DeviceKind::Network,
            "bluetooth" => DeviceKind::Bluetooth,
            "scsiadapter" | "hdc" | "diskdrive" => DeviceKind::Storage,
            "system" => DeviceKind::Chipset,
            "usb" | "usbdevice" => DeviceKind::Usb,
            "hidclass" | "keyboard" | "mouse" => DeviceKind::Input,
            "camera" | "image" => DeviceKind::Camera,
            "firmware" => DeviceKind::Firmware,
            _ => DeviceKind::Other,
        }
    }

    pub fn display_name(&self) -> &str {
        if self.name.is_empty() {
            &self.instance_id
        } else {
            &self.name
        }
    }

    pub fn needs_driver(&self) -> bool {
        self.problem == 28 || self.inf.is_empty()
    }

    pub fn is_generic(&self) -> bool {
        !self.matching_id.is_empty()
            && !self
                .model_ids()
                .any(|(_, id)| id.eq_ignore_ascii_case(&self.matching_id))
    }

    pub fn is_sensitive(&self, laptop: bool) -> bool {
        match self.kind() {
            DeviceKind::Display
            | DeviceKind::Chipset
            | DeviceKind::Storage
            | DeviceKind::Firmware => true,
            DeviceKind::Audio => laptop,
            _ => false,
        }
    }

    fn current_rank(&self) -> usize {
        if self.needs_driver() || self.is_generic() {
            return usize::MAX;
        }
        self.model_ids()
            .find_map(|(rank, id)| id.eq_ignore_ascii_case(&self.matching_id).then_some(rank))
            .unwrap_or(usize::MAX)
    }

    fn model_ids(&self) -> impl Iterator<Item = (usize, &str)> {
        self.hardware_ids
            .iter()
            .chain(&self.compatible_ids)
            .enumerate()
            .filter_map(|(rank, id)| {
                let model = rank < self.hardware_ids.len() || {
                    let upper = id.to_ascii_uppercase();
                    let Some((bus, ids)) = upper.split_once('\\') else {
                        return None;
                    };
                    let parts: Vec<_> = ids.split('&').collect();
                    let has = |prefix: &str| parts.iter().any(|part| part.starts_with(prefix));
                    match bus {
                        "PCI" | "HDAUDIO" | "INTELAUDIO" => has("VEN_") && has("DEV_"),
                        "USB" | "HID" => has("VID_") && has("PID_"),
                        _ => false,
                    }
                };
                model.then_some((rank, id.as_str()))
            })
    }

    fn match_rank(&self, supported: &HashSet<String>) -> Option<usize> {
        self.model_ids()
            .find_map(|(rank, id)| supported.contains(&id.to_ascii_lowercase()).then_some(rank))
    }

    fn driver_signature(&self) -> (String, String, Option<DriverDate>) {
        (
            self.inf.to_ascii_lowercase(),
            self.version.clone(),
            self.date,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DriverSource {
    WindowsUpdate,
    Catalog,
    Nvidia,
}

impl DriverSource {
    fn priority(self) -> u8 {
        match self {
            DriverSource::WindowsUpdate => 0,
            DriverSource::Catalog => 1,
            DriverSource::Nvidia => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfferPayload {
    Package { update_id: String },
    Nvidia { url: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Offline,
    Timeout,
    SecureConnection,
    Server(u32),
    DownloadIncomplete,
    UntrustedSource,
    Disk(String),
    Unchecked(usize),
    UnexpectedPage,
    WindowsUpdate(String),
    WindowsUpdateOff,
    UpdateGone,
    DeviceChanged,
    DeviceGone,
    PackageUnavailable,
    PackageMismatch,
    BadSignature,
    Tool { name: String, code: i32, detail: String },
    Installer(i32),
    Windows(String),
    StillOutdated { installed: String, latest: String },
    StillMissing,
    NoPreviousDriver,
    RebootPending,
    ExtensionPackage,
    DriverBlocked,
    DriverStoreFailed,
    Wow64,
    Setup(u32),
    DiskFull,
    Corrupted,
    RateLimited,
    Unknown(String),
}

impl From<HttpError> for Failure {
    fn from(error: HttpError) -> Self {
        match error {
            HttpError::Offline => Failure::Offline,
            HttpError::Timeout => Failure::Timeout,
            HttpError::Secure => Failure::SecureConnection,
            HttpError::Status(code) => Failure::Server(code),
            HttpError::Incomplete => Failure::DownloadIncomplete,
            HttpError::Untrusted => Failure::UntrustedSource,
            HttpError::TooLarge => Failure::UnexpectedPage,
            HttpError::Disk(detail) => Failure::Disk(detail),
            HttpError::Other(detail) => Failure::Windows(detail),
        }
    }
}

impl From<RunError> for Failure {
    fn from(error: RunError) -> Self {
        match error {
            RunError::Timeout(_) | RunError::Cancelled(_) => Failure::Timeout,
            RunError::Start(program, detail) | RunError::Wait(program, detail) => {
                let name = Path::new(&program)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or(program);
                Failure::Windows(format!("{name}: {detail}"))
            }
        }
    }
}

impl From<String> for Failure {
    fn from(detail: String) -> Self {
        Failure::Unknown(detail)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreIssue {
    Disabled,
    DisabledByPolicy,
    LowDisk,
    TimedOut,
    NotCreated,
    Failed(Failure),
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .chars()
        .take(160)
        .collect()
}

pub(crate) fn tool_failure(name: &str, code: i32, output: &str) -> Failure {
    Failure::Tool {
        name: name.to_string(),
        code,
        detail: first_line(output),
    }
}

fn windows_error() -> Failure {
    os_failure(std::io::Error::last_os_error())
}

fn os_failure(error: std::io::Error) -> Failure {
    use windows_sys::Win32::Foundation::{
        ERROR_AUTHENTICODE_DISALLOWED, ERROR_AUTHENTICODE_PUBLISHER_NOT_TRUSTED,
        ERROR_AUTHENTICODE_TRUST_NOT_ESTABLISHED, ERROR_DEVICE_INSTALL_BLOCKED, ERROR_DISK_FULL,
        ERROR_DRIVER_INSTALL_BLOCKED, ERROR_DRIVER_NONNATIVE, ERROR_DRIVER_STORE_ADD_FAILED,
        ERROR_FILE_HASH_NOT_IN_CATALOG, ERROR_HANDLE_DISK_FULL, ERROR_IN_WOW64,
        ERROR_NO_CATALOG_FOR_OEM_INF, ERROR_NO_COMPAT_DRIVERS, ERROR_NO_DRIVER_SELECTED,
        ERROR_NO_SUCH_DEVINST, ERROR_SIGNATURE_OSATTRIBUTE_MISMATCH,
    };
    let Some(raw) = error.raw_os_error() else {
        return Failure::Windows(error.to_string());
    };
    let code = raw as u32;
    match code {
        ERROR_DEVICE_INSTALL_BLOCKED | ERROR_DRIVER_INSTALL_BLOCKED => Failure::DriverBlocked,
        ERROR_DRIVER_STORE_ADD_FAILED => Failure::DriverStoreFailed,
        ERROR_NO_SUCH_DEVINST => Failure::DeviceGone,
        ERROR_IN_WOW64 => Failure::Wow64,
        ERROR_NO_COMPAT_DRIVERS | ERROR_NO_DRIVER_SELECTED | ERROR_DRIVER_NONNATIVE => {
            Failure::PackageMismatch
        }
        ERROR_FILE_HASH_NOT_IN_CATALOG
        | ERROR_NO_CATALOG_FOR_OEM_INF
        | ERROR_SIGNATURE_OSATTRIBUTE_MISMATCH
        | ERROR_AUTHENTICODE_DISALLOWED
        | ERROR_AUTHENTICODE_PUBLISHER_NOT_TRUSTED
        | ERROR_AUTHENTICODE_TRUST_NOT_ESTABLISHED => Failure::BadSignature,
        ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL => Failure::DiskFull,
        _ if code & 0xE000_0000 == 0xE000_0000 => Failure::Setup(code),
        _ => Failure::Windows(error.to_string()),
    }
}

fn disk_failure(error: std::io::Error) -> Failure {
    match os_failure(error) {
        Failure::Windows(detail) => Failure::Disk(detail),
        other => other,
    }
}

fn wu_failure(code: &str) -> Failure {
    match code.trim().to_ascii_uppercase().as_str() {
        "NOTFOUND" | "0X80240024" => Failure::UpdateGone,
        "0X80070422" | "0X8024A000" => Failure::WindowsUpdateOff,
        "0X8024402C" | "0X8024401C" | "0X80244022" | "0X80072EE2" | "0X80072EE7"
        | "0X80072EFD" | "0X80072EFE" => Failure::Offline,
        "0X80072F8F" => Failure::SecureConnection,
        "RESULT3" => Failure::WindowsUpdate("ResultCode 3".into()),
        other if other.starts_with("RESULT") => Failure::WindowsUpdate(String::new()),
        other => Failure::WindowsUpdate(other.replace("0X", "0x")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverOffer {
    pub instance_id: String,
    pub source: DriverSource,
    pub title: String,
    pub version: String,
    pub date: Option<DriverDate>,
    pub size_bytes: u64,
    match_rank: usize,
    wu_revision: Option<u32>,
    pub payload: OfferPayload,
}

#[derive(Default)]
pub struct DriverCandidates {
    package: Option<DriverOffer>,
    nvidia: Option<DriverOffer>,
}

impl DriverCandidates {
    pub fn consider(&mut self, offer: DriverOffer) {
        let slot = if offer.source == DriverSource::Nvidia { &mut self.nvidia } else { &mut self.package };
        if slot.as_ref().is_none_or(|current| better_offer(&offer, current)) {
            *slot = Some(offer);
        }
    }

    pub fn preferred(&self) -> Option<&DriverOffer> {
        match (&self.package, &self.nvidia) {
            (Some(package), Some(nvidia)) if better_offer(nvidia, package) => Some(nvidia),
            (Some(package), _) => Some(package),
            (None, nvidia) => nvidia.as_ref(),
        }
    }
}

pub fn parse_version(text: &str) -> Option<[u32; 4]> {
    let mut out = [0u32; 4];
    let mut count = 0;
    for part in text.trim().split('.') {
        if count == 4 {
            return None;
        }
        out[count] = part.trim().parse().ok()?;
        count += 1;
    }
    if count == 0 {
        None
    } else {
        Some(out)
    }
}

fn version_in_text(text: &str) -> Option<String> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .map(|token| token.trim_matches('.'))
        .filter(|token| token.split('.').count() >= 3 && parse_version(token).is_some())
        .last()
        .map(|token| token.to_string())
}

pub fn is_newer(device: &Device, date: Option<DriverDate>, version: &str) -> bool {
    if device.needs_driver() {
        return true;
    }
    match (date, device.date) {
        (Some(new_date), Some(current_date)) if new_date != current_date => {
            return new_date > current_date;
        }
        (None, Some(_)) => return false,
        _ => {}
    }
    match (parse_version(version), parse_version(&device.version)) {
        (Some(new_version), Some(current_version)) => new_version > current_version,
        _ => false,
    }
}

pub fn better_offer(candidate: &DriverOffer, current: &DriverOffer) -> bool {
    let nvidia_key = |offer: &DriverOffer| match offer.source {
        DriverSource::Nvidia => nvidia_version_key(&offer.version),
        _ => nvidia_installed_version(&offer.version).and_then(|v| nvidia_version_key(&v)),
    };
    if candidate.source == DriverSource::Nvidia || current.source == DriverSource::Nvidia {
        if let (Some(a), Some(b)) = (nvidia_key(candidate), nvidia_key(current)) {
            if a != b {
                return a > b;
            }
            return candidate.source.priority() < current.source.priority();
        }
    }
    if candidate.match_rank != current.match_rank {
        return candidate.match_rank < current.match_rank;
    }
    match (candidate.date, current.date) {
        (Some(a), Some(b)) if a != b => return a > b,
        (Some(_), None) => return true,
        (None, Some(_)) => return false,
        _ => {}
    }
    match (
        parse_version(&candidate.version),
        parse_version(&current.version),
    ) {
        (Some(a), Some(b)) if a != b => return a > b,
        (Some(_), None) => return true,
        (None, Some(_)) => return false,
        _ => {}
    }
    candidate.source.priority() < current.source.priority()
}

fn filetime_to_date(filetime: u64) -> Option<DriverDate> {
    if filetime == 0 {
        return None;
    }
    let days = (filetime / 864_000_000_000) as i64;
    let z = days - 134_774 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    Some(DriverDate {
        year: u16::try_from(year).ok()?,
        month: month as u8,
        day: day as u8,
    })
}

fn parse_us_date(text: &str) -> Option<DriverDate> {
    let mut parts = text.trim().split('/');
    let month: u8 = parts.next()?.trim().parse().ok()?;
    let day: u8 = parts.next()?.trim().parse().ok()?;
    let year: u16 = parts.next()?.trim().get(..4)?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(DriverDate { year, month, day })
}

fn parse_iso_date(text: &str) -> Option<DriverDate> {
    let mut parts = text.trim().split('-');
    let year: u16 = parts.next()?.trim().parse().ok()?;
    let month: u8 = parts.next()?.trim().parse().ok()?;
    let day: u8 = parts.next()?.trim().get(..2)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(DriverDate { year, month, day })
}

fn parse_size_text(text: &str) -> u64 {
    let upper = text.to_ascii_uppercase();
    let Some(number) = upper
        .split_whitespace()
        .next()
        .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
    else {
        return 0;
    };
    let factor = if upper.contains("GB") {
        1024.0 * 1024.0 * 1024.0
    } else if upper.contains("MB") {
        1024.0 * 1024.0
    } else if upper.contains("KB") {
        1024.0
    } else {
        1.0
    };
    (number * factor) as u64
}

pub fn native_arch() -> &'static str {
    use windows_sys::Win32::System::SystemInformation::{GetNativeSystemInfo, SYSTEM_INFO};
    let mut info: SYSTEM_INFO = unsafe { std::mem::zeroed() };
    unsafe { GetNativeSystemInfo(&mut info) };
    match unsafe { info.Anonymous.Anonymous.wProcessorArchitecture } {
        12 => "arm64",
        0 => "x86",
        _ => "amd64",
    }
}

pub fn is_laptop() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
        return false;
    }
    status.BatteryFlag != 128 && status.BatteryFlag != 255
}

fn local_stamp() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    let mut time = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut time) };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    )
}

type DevInfo = windows_sys::Win32::Devices::DeviceAndDriverInstallation::HDEVINFO;
type DevData = windows_sys::Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA;
type PropKey = windows_sys::Win32::Devices::Properties::DEVPROPKEY;

fn utf16_units(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect()
}

fn prop_bytes(set: DevInfo, data: &DevData, key: &PropKey) -> Option<Vec<u8>> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDevicePropertyW;
    let mut kind: u32 = 0;
    let mut required: u32 = 0;
    unsafe {
        SetupDiGetDevicePropertyW(
            set,
            data,
            key,
            &mut kind,
            std::ptr::null_mut(),
            0,
            &mut required,
            0,
        );
    }
    if required == 0 || required > 1024 * 1024 {
        return None;
    }
    let mut buffer = vec![0u8; required as usize];
    let ok = unsafe {
        SetupDiGetDevicePropertyW(
            set,
            data,
            key,
            &mut kind,
            buffer.as_mut_ptr(),
            required,
            &mut required,
            0,
        )
    };
    if ok == 0 {
        return None;
    }
    buffer.truncate(required as usize);
    Some(buffer)
}

fn prop_string(set: DevInfo, data: &DevData, key: &PropKey) -> String {
    prop_bytes(set, data, key)
        .map(|bytes| {
            let units = utf16_units(&bytes);
            let end = units.iter().position(|&c| c == 0).unwrap_or(units.len());
            String::from_utf16_lossy(&units[..end]).trim().to_string()
        })
        .unwrap_or_default()
}

fn prop_list(set: DevInfo, data: &DevData, key: &PropKey) -> Vec<String> {
    prop_bytes(set, data, key)
        .map(|bytes| {
            utf16_units(&bytes)
                .split(|&c| c == 0)
                .map(|part| String::from_utf16_lossy(part).trim().to_string())
                .filter(|part| !part.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn prop_u32(set: DevInfo, data: &DevData, key: &PropKey) -> u32 {
    prop_bytes(set, data, key)
        .filter(|bytes| bytes.len() >= 4)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .unwrap_or(0)
}

fn prop_date(set: DevInfo, data: &DevData, key: &PropKey) -> Option<DriverDate> {
    let bytes = prop_bytes(set, data, key).filter(|bytes| bytes.len() >= 8)?;
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&bytes[..8]);
    filetime_to_date(u64::from_le_bytes(raw))
}

fn read_device(set: DevInfo, data: &DevData) -> Device {
    use windows_sys::Win32::Devices::Properties::{
        DEVPKEY_Device_Class, DEVPKEY_Device_CompatibleIds, DEVPKEY_Device_DeviceDesc,
        DEVPKEY_Device_DriverDate, DEVPKEY_Device_DriverInfPath, DEVPKEY_Device_DriverProvider,
        DEVPKEY_Device_DriverVersion, DEVPKEY_Device_FriendlyName, DEVPKEY_Device_HardwareIds,
        DEVPKEY_Device_InstanceId, DEVPKEY_Device_Manufacturer, DEVPKEY_Device_MatchingDeviceId,
        DEVPKEY_Device_ProblemCode,
    };
    let friendly = prop_string(set, data, &DEVPKEY_Device_FriendlyName);
    let name = if friendly.is_empty() {
        prop_string(set, data, &DEVPKEY_Device_DeviceDesc)
    } else {
        friendly
    };
    Device {
        instance_id: prop_string(set, data, &DEVPKEY_Device_InstanceId),
        name,
        class: prop_string(set, data, &DEVPKEY_Device_Class),
        manufacturer: prop_string(set, data, &DEVPKEY_Device_Manufacturer),
        hardware_ids: prop_list(set, data, &DEVPKEY_Device_HardwareIds),
        compatible_ids: prop_list(set, data, &DEVPKEY_Device_CompatibleIds),
        version: prop_string(set, data, &DEVPKEY_Device_DriverVersion),
        date: prop_date(set, data, &DEVPKEY_Device_DriverDate),
        provider: prop_string(set, data, &DEVPKEY_Device_DriverProvider),
        inf: prop_string(set, data, &DEVPKEY_Device_DriverInfPath),
        matching_id: prop_string(set, data, &DEVPKEY_Device_MatchingDeviceId),
        problem: prop_u32(set, data, &DEVPKEY_Device_ProblemCode),
    }
}

fn keep_device(device: &Device) -> bool {
    if device.instance_id.is_empty() || device.problem == 22 {
        return false;
    }
    let enumerator = device
        .instance_id
        .split('\\')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    if device.problem == 28 && !device.hardware_ids.is_empty() {
        return true;
    }
    !EXCLUDED_ENUMERATORS.contains(&enumerator.as_str())
        && !EXCLUDED_CLASSES.contains(&device.class.to_ascii_lowercase().as_str())
}

pub fn scan_devices() -> Vec<Device> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
        DIGCF_ALLCLASSES, DIGCF_PRESENT,
    };
    let set = unsafe {
        SetupDiGetClassDevsW(
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        )
    };
    if set == -1 || set == 0 {
        return Vec::new();
    }
    let mut devices = Vec::new();
    let mut index = 0u32;
    while index < 20_000 {
        let mut data: DevData = unsafe { std::mem::zeroed() };
        data.cbSize = std::mem::size_of::<DevData>() as u32;
        if unsafe { SetupDiEnumDeviceInfo(set, index, &mut data) } == 0 {
            break;
        }
        index += 1;
        let device = read_device(set, &data);
        if keep_device(&device) {
            devices.push(device);
        }
    }
    unsafe {
        SetupDiDestroyDeviceInfoList(set);
    }
    devices.sort_by(|a, b| {
        a.kind().cmp(&b.kind()).then_with(|| {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
        })
    });
    devices
}

fn with_device<T>(instance_id: &str, action: impl FnOnce(DevInfo, &DevData) -> T) -> Option<T> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiCreateDeviceInfoList, SetupDiDestroyDeviceInfoList, SetupDiOpenDeviceInfoW,
    };
    let set = unsafe { SetupDiCreateDeviceInfoList(std::ptr::null(), std::ptr::null_mut()) };
    if set == -1 || set == 0 {
        return None;
    }
    let id: Vec<u16> = instance_id
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut data: DevData = unsafe { std::mem::zeroed() };
    data.cbSize = std::mem::size_of::<DevData>() as u32;
    let opened =
        unsafe { SetupDiOpenDeviceInfoW(set, id.as_ptr(), std::ptr::null_mut(), 0, &mut data) };
    let result = if opened != 0 {
        Some(action(set, &data))
    } else {
        None
    };
    unsafe {
        SetupDiDestroyDeviceInfoList(set);
    }
    result
}

pub fn read_device_by_id(instance_id: &str) -> Option<Device> {
    with_device(instance_id, read_device)
}

pub fn load_device_icon(instance_id: &str, px: u32) -> Option<image::RgbaImage> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::SetupDiLoadDeviceIcon;

    if instance_id.is_empty() {
        return None;
    }
    with_device(instance_id, |set, data| {
        let mut icon = std::ptr::null_mut();
        let loaded = unsafe { SetupDiLoadDeviceIcon(set, data, px, px, 0, &mut icon) };
        if loaded == 0 || icon.is_null() {
            return None;
        }
        super::apps::take_icon_image(icon, px)
            .filter(|image| image.pixels().any(|pixel| pixel[3] != 0))
    })?
}

fn html_text(fragment: &str) -> String {
    let mut out = String::with_capacity(fragment.len());
    let mut in_tag = false;
    for c in fragment.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn element_after<'a>(html: &'a str, marker: &str, close: &str) -> Option<&'a str> {
    let start = html.find(marker)?;
    let open_end = start + html[start..].find('>')? + 1;
    let end = open_end + html[open_end..].find(close)?;
    Some(&html[open_end..end])
}

#[derive(Debug, Clone)]
struct CatalogRow {
    update_id: String,
    title: String,
    products: String,
    classification: String,
    published: Option<DriverDate>,
    size_bytes: u64,
}

#[derive(Debug, Clone)]
struct CatalogDetails {
    title: String,
    arch: String,
    version: String,
    version_date: Option<DriverDate>,
    hardware_ids: HashSet<String>,
}

fn extension_title(title: &str) -> bool {
    let parts: Vec<&str> = title.split(" - ").collect();
    if parts.len() >= 3 {
        return parts[parts.len() - 2].trim().eq_ignore_ascii_case("extension");
    }
    title
        .split_once(" Driver Update (")
        .and_then(|(head, _)| head.split_whitespace().last())
        .is_some_and(|class| class.eq_ignore_ascii_case("extension"))
}

fn is_guid_text(text: &str) -> bool {
    text.len() == 36
        && text.chars().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

fn catalog_search(query: &str, page: usize, deadline: Instant) -> Result<(Vec<CatalogRow>, bool), Failure> {
    let (html, _) = http::get_catalog_metadata(&format!(
        "{}{}&p={}",
        CATALOG_SEARCH,
        http::url_encode(query),
        page
    ), deadline)?;
    let has_next = html.contains("data-commandName=\"next\"");
    Ok((parse_catalog_rows(&html)?, has_next))
}

fn parse_catalog_rows(html: &str) -> Result<Vec<CatalogRow>, Failure> {
    let mut rows = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find("<tr id=\"") {
        let after = &rest[pos + 8..];
        let Some(quote) = after.find('"') else {
            break;
        };
        let row_id = &after[..quote];
        let Some(row_end) = after.find("</tr>") else {
            break;
        };
        let body = &after[..row_end];
        rest = &after[row_end..];
        let Some((update_id, _)) = row_id.split_once("_R") else {
            continue;
        };
        if !is_guid_text(update_id) {
            continue;
        }
        let cells: Vec<String> = body
            .split("<td")
            .skip(1)
            .map(|cell| {
                let inner = cell.split_once('>').map(|(_, rest)| rest).unwrap_or("");
                html_text(inner.split("</td>").next().unwrap_or(""))
            })
            .collect();
        if cells.len() < 7 {
            continue;
        }
        let size_bytes = element_after(body, "_originalSize\"", "</span>")
            .and_then(|text| html_text(text).parse::<u64>().ok())
            .unwrap_or_else(|| parse_size_text(&cells[6]));
        rows.push(CatalogRow {
            update_id: update_id.to_string(),
            title: cells[1].clone(),
            products: cells[2].clone(),
            classification: cells[3].clone(),
            published: parse_us_date(&cells[4]),
            size_bytes,
        });
    }
    if rows.is_empty()
        && !html.contains("ctl00_catalogBody_noResultText")
        && !html.contains("did not return any results")
    {
        return Err(Failure::UnexpectedPage);
    }
    Ok(rows)
}

fn catalog_details(update_id: &str, deadline: Instant, cancel: &AtomicBool) -> Result<Arc<CatalogDetails>, Failure> {
    static CACHE: LazyLock<Mutex<MetadataCache>> = LazyLock::new(Mutex::default);
    let start = Instant::now();
    if let Some(details) = CACHE.lock().ok().and_then(|cache| cache.lookup(update_id, start)) {
        return Ok(details);
    }
    let (html, expires) = http::get_catalog_metadata(&format!("{}{}", CATALOG_DETAILS, update_id), deadline)?;
    let details = Arc::new(parse_catalog_details(&html)?);
    if expires > Instant::now() {
        if let Ok(mut cache) = CACHE.lock() {
            if !cancel.load(Ordering::Relaxed) && Instant::now() < deadline {
                cache.insert(update_id, start, expires, Arc::clone(&details));
            }
        }
    }
    Ok(details)
}

fn parse_catalog_details(html: &str) -> Result<CatalogDetails, Failure> {
    let span = |name: &str| {
        element_after(
            html,
            &format!("id=\"ScopedViewHandler_{}\"", name),
            "</span>",
        )
        .map(html_text)
        .unwrap_or_default()
    };
    let arch = element_after(html, "id=\"archDiv\"", "</div>")
        .map(html_text)
        .and_then(|text| text.rsplit(':').next().map(|v| v.trim().to_string()))
        .unwrap_or_default();
    let mut hardware_ids = HashSet::new();
    if let Some(start) = html.find("id=\"driverhwIDs\"") {
        let section = &html[start..];
        let end = section
            .find("labelSupportedUpdateIDs")
            .unwrap_or(section.len());
        for chunk in section[..end].split("<div").skip(1) {
            let inner = chunk.split_once('>').map(|(_, rest)| rest).unwrap_or("");
            let text = html_text(inner.split("</div>").next().unwrap_or("")).to_ascii_lowercase();
            if text.contains('\\') && !text.contains(' ') {
                hardware_ids.insert(text);
            }
        }
    }
    let title = span("titleText");
    let version = span("version");
    let version = if version.is_empty() {
        version_in_text(&title).ok_or(Failure::UnexpectedPage)?
    } else {
        version
    };
    if title.is_empty() || arch.is_empty() || hardware_ids.is_empty() || parse_version(&version).is_none() {
        return Err(Failure::UnexpectedPage);
    }
    Ok(CatalogDetails {
        title,
        arch,
        version,
        version_date: parse_us_date(&span("versionDate")),
        hardware_ids,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CabDigest {
    Sha256(String),
    Sha1(String),
    Signed,
}

fn dialog_value(html: &str, key: &str) -> Option<String> {
    let marker = format!("{key} = '");
    let start = html.find(&marker)? + marker.len();
    let len = html[start..].find('\'')?;
    let value = html[start..start + len].trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn catalog_download_url(update_id: &str) -> Result<(String, CabDigest), Failure> {
    let payload = format!(
        "[{{\"size\":0,\"languages\":\"\",\"uidInfo\":\"{0}\",\"updateID\":\"{0}\"}}]",
        update_id
    );
    let html = http::post_form(
        CATALOG_DOWNLOAD,
        &format!("updateIDs={}", http::url_encode(&payload)),
    )?;
    for line in html.lines() {
        if !line.contains(".url = '") {
            continue;
        }
        let Some(start) = line.find('\'') else {
            continue;
        };
        let Some(len) = line[start + 1..].find('\'') else {
            continue;
        };
        let url = &line[start + 1..start + 1 + len];
        if let Some(url) = catalog_cab_url(url) {
            let prefix = line[..start]
                .trim()
                .trim_end_matches('=')
                .trim()
                .trim_end_matches(".url");
            let digest = match (
                dialog_value(&html, &format!("{prefix}.sha256")),
                dialog_value(&html, &format!("{prefix}.digest")),
            ) {
                (Some(sha256), _) => CabDigest::Sha256(sha256),
                (None, Some(sha1)) => CabDigest::Sha1(sha1),
                (None, None) => CabDigest::Signed,
            };
            return Ok((url, digest));
        }
    }
    Err(Failure::PackageUnavailable)
}

fn catalog_cab_url(url: &str) -> Option<String> {
    let https = url
        .strip_prefix("http://")
        .map_or_else(|| url.to_string(), |rest| format!("https://{rest}"));
    (download_host(&https, ".windowsupdate.com") && https.to_ascii_lowercase().ends_with(".cab"))
        .then_some(https)
}

fn download_host(url: &str, suffix: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    if !host
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
    {
        return false;
    }
    host.ends_with(suffix)
}

fn product_min_build(segment: &str, win11: bool) -> u32 {
    const VERSIONS: &[(&str, u32, u32)] = &[
        ("26h1", 28000, 28000),
        ("25h2", 26200, 26200),
        ("24h2", 26100, 26100),
        ("germanium", 26100, 26100),
        ("23h2", 22631, 22631),
        ("nickel", 22621, 22621),
        ("22h2", 19045, 22621),
        ("cobalt", 22000, 22000),
        ("21h2", 19044, 22000),
        ("21h1", 19043, 22000),
        ("20h2", 19042, 22000),
        ("vibranium", 19041, 22000),
        ("2004", 19041, 22000),
        ("1909", 18363, 22000),
        ("1903", 18362, 22000),
        ("1809", 17763, 22000),
        ("1803", 17134, 22000),
        ("april 2018", 17134, 22000),
        ("fall creators", 16299, 22000),
        ("1709", 16299, 22000),
        ("creators update", 15063, 22000),
        ("1703", 15063, 22000),
        ("anniversary", 14393, 22000),
        ("1607", 14393, 22000),
        ("1511", 10586, 22000),
        ("november", 10586, 22000),
    ];
    for (token, win10_build, win11_build) in VERSIONS {
        if segment.contains(token) {
            return if win11 { *win11_build } else { *win10_build };
        }
    }
    let unknown_release = segment
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| {
            let bytes = token.as_bytes();
            bytes.len() == 4
                && bytes[0].is_ascii_digit()
                && bytes[1].is_ascii_digit()
                && bytes[2] == b'h'
                && bytes[3].is_ascii_digit()
        });
    if unknown_release {
        return u32::MAX;
    }
    if win11 {
        22000
    } else {
        10240
    }
}

fn product_fits(products: &str, build: u32) -> bool {
    let lower = products.to_ascii_lowercase();
    let mut starts: Vec<(usize, Option<bool>)> = Vec::new();
    for (marker, win11) in [
        ("windows 10", Some(false)),
        ("windows 11", Some(true)),
        ("windows - client", Some(true)),
        ("windows server", None),
        ("windows - server", None),
    ] {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(marker) {
            starts.push((from + pos, win11));
            from += pos + marker.len();
        }
    }
    starts.sort_by_key(|(pos, _)| *pos);
    starts.iter().enumerate().any(|(i, (pos, win11))| {
        let Some(win11) = *win11 else {
            return false;
        };
        let end = starts
            .get(i + 1)
            .map(|(next, _)| *next)
            .unwrap_or(lower.len());
        let segment = &lower[*pos..end];
        if (win11 && build < 22000)
            || ["mobile", "iot", "holographic"]
                .iter()
                .any(|excluded| segment.contains(excluded))
        {
            return false;
        }
        build >= product_min_build(segment, win11)
    })
}

pub fn catalog_key(device: &Device) -> Option<String> {
    if device.kind() == DeviceKind::Firmware {
        return None;
    }
    let first = device.hardware_ids.first()?.to_ascii_uppercase();
    let (bus, rest) = first.split_once('\\')?;
    let parts: Vec<&str> = rest.split('&').collect();
    let pick = |prefixes: &[&str]| -> Option<String> {
        let mut out = Vec::new();
        for prefix in prefixes {
            out.push(*parts.iter().find(|p| p.starts_with(prefix))?);
        }
        Some(out.join("&"))
    };
    match bus {
        "PCI" => pick(&["VEN_", "DEV_"]).map(|v| format!("PCI\\{}", v)),
        "USB" => pick(&["VID_", "PID_"]).map(|v| format!("USB\\{}", v)),
        "SDIO" => pick(&["VID_", "PID_"]).map(|v| format!("SDIO\\{}", v)),
        "SD" if !parts.iter().any(|p| p.starts_with("OID_")) => {
            pick(&["VID_", "PID_"]).map(|v| format!("SD\\{}", v))
        }
        "HDAUDIO" | "INTELAUDIO" => {
            pick(&["FUNC_", "VEN_", "DEV_"]).map(|v| format!("{}\\{}", bus, v))
        }
        "SWC" => Some(first.clone()),
        "ACPI" => {
            let id = match (
                parts.first().and_then(|p| p.strip_prefix("VEN_")),
                parts.get(1).and_then(|p| p.strip_prefix("DEV_")),
            ) {
                (Some(vendor), Some(device)) => format!("{vendor}{device}"),
                _ => parts.first()?.to_string(),
            };
            if id.is_empty() || GENERIC_ACPI_PREFIXES.iter().any(|p| id.starts_with(p)) {
                None
            } else {
                Some(format!("ACPI\\{id}"))
            }
        }
        _ => None,
    }
}

#[derive(Default)]
struct MetadataCache {
    entries: HashMap<String, (Instant, Instant, Arc<CatalogDetails>)>,
    bytes: usize,
}

impl MetadataCache {
    fn lookup(&self, id: &str, now: Instant) -> Option<Arc<CatalogDetails>> {
        self.entries.get(id).filter(|(_, expires, _)| *expires > now).map(|(_, _, data)| Arc::clone(data))
    }

    fn insert(&mut self, id: &str, started: Instant, expires: Instant, data: Arc<CatalogDetails>) {
        if self.entries.get(id).is_some_and(|(previous, _, _)| *previous > started) {
            return;
        }
        const LIMIT: usize = 12 * 1024 * 1024;
        let size = |d: &CatalogDetails| d.title.len() + d.version.len() + d.arch.len() + 192
            + d.hardware_ids.capacity() * 32 + d.hardware_ids.iter().map(String::capacity).sum::<usize>();
        let added = size(&data);
        if added > LIMIT {
            return;
        }
        let now = Instant::now();
        if self.bytes + added > LIMIT || self.entries.len() >= 1024 {
            self.entries.retain(|_, (_, end, _)| *end > now);
            self.bytes = self.entries.values().map(|(_, _, d)| size(d)).sum();
            if self.bytes + added > LIMIT || self.entries.len() >= 1024 {
                return;
            }
        }
        if let Some((_, _, old)) = self.entries.insert(id.into(), (started, expires, data)) {
            self.bytes -= size(&old);
        }
        self.bytes += added;
    }
}

type DetailRequest = Arc<OnceLock<Result<Arc<CatalogDetails>, Failure>>>;

struct CatalogContext {
    build: u32,
    arch: &'static str,
    deadline: Instant,
    cancel: Arc<AtomicBool>,
    details: Mutex<HashMap<String, DetailRequest>>,
    kept: Vec<KeptOffer>,
}

impl CatalogContext {
    fn check(&self, deadline: Instant) -> Result<(), Failure> {
        if self.cancel.load(Ordering::Relaxed) || Instant::now() >= deadline {
            Err(Failure::Timeout)
        } else {
            Ok(())
        }
    }

    fn details(&self, update_id: &str, deadline: Instant) -> Result<Arc<CatalogDetails>, Failure> {
        let request = self.details.lock().map(|mut cache| {
            Arc::clone(cache.entry(update_id.to_owned()).or_default())
        }).unwrap_or_default();
        let result = request.get_or_init(|| catalog_details(update_id, deadline, &self.cancel));
        self.check(deadline)?;
        result.clone()
    }
}

fn supports_arch(architectures: &str, expected: &str) -> bool {
    architectures
        .split(',')
        .any(|arch| arch.trim().eq_ignore_ascii_case(expected))
}

fn well_before(published: Option<DriverDate>, current: Option<DriverDate>) -> bool {
    let day = |date: DriverDate| {
        let year = u32::from(date.year) - u32::from(date.month < 3);
        let month = (u32::from(date.month) + 9) % 12;
        year * 365 + year / 4 - year / 100
            + year / 400
            + (153 * month + 2) / 5
            + u32::from(date.day)
    };
    matches!((published, current), (Some(a), Some(b)) if a.year > 0 && b.year > 0 && day(a) + 2 < day(b))
}

struct CatalogGroup {
    key: String,
    devices: Vec<Device>,
    best: Vec<Option<DriverOffer>>,
    seen: HashSet<String>,
    remaining: Duration,
    fetched: usize,
    next_page: usize,
    rows: std::vec::IntoIter<CatalogRow>,
    oldest: Option<DriverDate>,
    has_next: bool,
    incomplete: bool,
    found: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum CatalogStep {
    More,
    Finished,
    Partial,
}

impl CatalogGroup {
    fn new(key: String, devices: Vec<Device>) -> Self {
        Self {
            key, best: vec![None; devices.len()], devices, seen: HashSet::new(),
            remaining: CATALOG_KEY_BUDGET, fetched: 0, next_page: 0, rows: Default::default(),
            oldest: None, has_next: true, incomplete: false, found: false,
        }
    }

    fn advance(&mut self, ctx: &CatalogContext, publish: impl FnMut(&DriverOffer)) -> Result<CatalogStep, Failure> {
        let start = Instant::now();
        let result = self.read_batch(ctx, start, publish);
        self.remaining = self.remaining.saturating_sub(start.elapsed());
        result
    }

    fn read_batch(&mut self, ctx: &CatalogContext, start: Instant, mut publish: impl FnMut(&DriverOffer)) -> Result<CatalogStep, Failure> {
        let deadline = ctx.deadline.min(start + self.remaining);
        ctx.check(deadline)?;
        if self.rows.len() == 0 {
            let (rows, next) = catalog_search(&self.key, self.next_page, deadline)?;
            ctx.check(deadline)?;
            self.oldest = rows.last().and_then(|row| row.published);
            self.rows = rows.into_iter();
            self.next_page += 1;
            self.has_next = next;
            if self.rows.len() > 0 && start.elapsed() >= Duration::from_secs(2) {
                return Ok(CatalogStep::More);
            }
        }
        let had_offer = self.found;
        for row in self.rows.by_ref() {
            ctx.check(deadline)?;
            if !row.classification.starts_with("Drivers")
                || row.title.to_ascii_lowercase().contains("firmware")
                || extension_title(&row.title)
                || !product_fits(&row.products, ctx.build)
                || !self.seen.insert(row.update_id.clone())
            {
                continue;
            }
            let mut details = None;
            for (device, best) in self.devices.iter().zip(&mut self.best) {
                let current_rank = device.current_rank();
                let current_date = if device.needs_driver() || device.is_generic() {
                    None
                } else {
                    device.date
                };
                if well_before(row.published, current_date)
                    || best.as_ref().is_some_and(|offer: &DriverOffer| {
                        offer.match_rank == 0 && well_before(row.published, offer.date)
                    })
                {
                    continue;
                }
                if details.is_none() {
                    if self.fetched >= CATALOG_DETAILS_PER_KEY {
                        return Ok(CatalogStep::Partial);
                    }
                    self.fetched += 1;
                    details = Some(match ctx.details(&row.update_id, deadline) {
                        Ok(details) => details,
                        Err(Failure::UnexpectedPage) => {
                            self.incomplete = true;
                            break;
                        }
                        Err(err) => return Err(err),
                    });
                }
                let Some(details) = details.as_ref() else {
                    break;
                };
                if !supports_arch(&details.arch, ctx.arch) || extension_title(&details.title) {
                    break;
                }
                let Some(rank) = device
                    .match_rank(&details.hardware_ids)
                    .filter(|rank| *rank <= current_rank)
                else {
                    continue;
                };
                let version = &details.version;
                let needs_date = device.date.is_some() && details.version_date.is_none();
                let comparable_dates = matches!((device.date, details.version_date),
                    (Some(current), Some(new)) if current != new);
                if !device.needs_driver() && (needs_date
                    || !comparable_dates && parse_version(&device.version).is_none()) {
                    self.incomplete = true;
                    continue;
                }
                if !is_newer(device, details.version_date, version) {
                    continue;
                }
                let offer = DriverOffer {
                    instance_id: device.instance_id.clone(),
                    source: DriverSource::Catalog,
                    title: if details.title.is_empty() {
                        row.title.clone()
                    } else {
                        details.title.clone()
                    },
                    version: version.clone(),
                    date: details.version_date,
                    size_bytes: row.size_bytes,
                    match_rank: rank,
                    wu_revision: None,
                    payload: OfferPayload::Package {
                        update_id: row.update_id.clone(),
                    },
                };
                if ctx.kept.iter().any(|entry| entry.hides(&offer)) {
                    continue;
                }
                if best
                    .as_ref()
                    .is_none_or(|current| better_offer(&offer, current))
                {
                    publish(&offer);
                    *best = Some(offer);
                    self.found = true;
                }
            }
            if had_offer != self.found || start.elapsed() >= Duration::from_secs(2) {
                break;
            }
        }
        ctx.check(deadline)?;
        if self.rows.len() > 0 {
            return Ok(CatalogStep::More);
        }
        if !self.has_next || self.devices.iter().zip(&self.best).all(|(device, offer)| {
            (!device.needs_driver() && !device.is_generic() && well_before(self.oldest, device.date))
                || offer.as_ref().is_some_and(|offer| offer.match_rank == 0 && well_before(self.oldest, offer.date))
        }) {
            return Ok(if self.incomplete { CatalogStep::Partial } else { CatalogStep::Finished });
        }
        if self.next_page >= CATALOG_PAGES {
            return Ok(CatalogStep::Partial);
        }
        Ok(CatalogStep::More)
    }
}

#[cfg(test)]
fn catalog_offers(
    key: &str,
    devices: &[Device],
    ctx: &CatalogContext,
) -> Result<Vec<DriverOffer>, Failure> {
    let mut work = CatalogGroup::new(key.to_owned(), devices.to_vec());
    while work.advance(ctx, |_| {})? == CatalogStep::More {}
    Ok(work.best.into_iter().flatten().collect())
}

pub fn wu_blocked() -> bool {
    super::updates::online_driver_scan_blocked()
}

const WU_SEARCH_SCRIPT: &str = r#"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
try {
  $session = New-Object -ComObject Microsoft.Update.Session
  $session.ClientApplicationID = 'Overload Optimizer'
  $searcher = $session.CreateUpdateSearcher()
  $searcher.CanAutomaticallyUpgradeService = $false
  $result = $searcher.Search("IsInstalled=0 and Type='Driver' and IsHidden=0")
  $code = [int]$result.ResultCode
  if ($code -ne 2) { 'ERR RESULT' + $code; exit }
  $list = foreach ($u in $result.Updates) {
    $entries = @($u)
    try { $entries += @($u.WindowsDriverUpdateEntries | ForEach-Object { $_ }) } catch {}
    foreach ($entry in $entries) {
      if (-not $entry.DriverHardwareID) { continue }
      $date = ''
      try { $date = $entry.DriverVerDate.ToString('yyyy-MM-dd', [System.Globalization.CultureInfo]::InvariantCulture) } catch {}
      [pscustomobject]@{ id = $u.Identity.UpdateID; revision = $u.Identity.RevisionNumber; title = $u.Title; hwid = $entry.DriverHardwareID; class = $entry.DriverClass; date = $date; size = [int64]$u.MaxDownloadSize }
    }
  }
  'JSON ' + (ConvertTo-Json -InputObject @($list) -Compress)
} catch {
  'ERR ' + ('0x{0:X8}' -f $_.Exception.HResult)
}"#;

const WU_INSTALL_SCRIPT: &str = r#"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
function Assert-UpdateResult($result) {
  $code = [int]$result.ResultCode
  if ($code -ne 2) {
    if ($result.HResult) { 'ERR ' + ('0x{0:X8}' -f $result.HResult) } else { 'ERR RESULT' + $code }
    exit
  }
}
try {
  $session = New-Object -ComObject Microsoft.Update.Session
  $session.ClientApplicationID = 'Overload Optimizer'
  $searcher = $session.CreateUpdateSearcher()
  $searcher.CanAutomaticallyUpgradeService = $false
  $result = $searcher.Search("UpdateID='__UPDATE_ID__' and RevisionNumber=__REVISION__")
  Assert-UpdateResult $result
  if ($result.Updates.Count -eq 0) { 'ERR NOTFOUND'; exit }
  $update = $result.Updates.Item(0)
  if ($update.IsInstalled) { 'DONE 0'; exit }
  if (-not $update.EulaAccepted) { $update.AcceptEula() }
  $list = New-Object -ComObject Microsoft.Update.UpdateColl
  [void]$list.Add($update)
  if (-not $update.IsDownloaded) {
    $downloader = $session.CreateUpdateDownloader()
    $downloader.Updates = $list
    $download = $downloader.Download()
    Assert-UpdateResult ($download.GetUpdateResult(0))
    Assert-UpdateResult $download
  }
  $installer = $session.CreateUpdateInstaller()
  $installer.Updates = $list
  $install = $installer.Install()
  $item = $install.GetUpdateResult(0)
  Assert-UpdateResult $item
  Assert-UpdateResult $install
  'DONE ' + [int]([bool]$install.RebootRequired -or [bool]$item.RebootRequired)
} catch {
  'ERR ' + ('0x{0:X8}' -f $_.Exception.HResult)
}"#;

fn powershell(
    script: &str,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
) -> Result<(i32, String), Failure> {
    Ok(run_process(
        &system_tool("WindowsPowerShell\\v1.0\\powershell.exe"),
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
        true,
        timeout,
        cancel,
    )?)
}

fn tagged<'a>(output: &'a str, tag: &str) -> Option<&'a str> {
    output
        .lines()
        .find_map(|line| line.trim().strip_prefix(tag))
        .map(str::trim)
}

fn wu_offers(devices: &[Device], cancel: &AtomicBool) -> Result<Vec<DriverOffer>, Failure> {
    let (code, output) = powershell(WU_SEARCH_SCRIPT, Duration::from_secs(300), Some(cancel))?;
    let Some(json) = tagged(&output, "JSON ") else {
        return Err(match tagged(&output, "ERR ") {
            Some(reason) => wu_failure(reason),
            None => tool_failure("PowerShell", code, &output),
        });
    };
    parse_wu_offers(devices, json)
}

fn parse_wu_offers(devices: &[Device], json: &str) -> Result<Vec<DriverOffer>, Failure> {
    let items: Vec<serde_json::Value> =
        serde_json::from_str(json).map_err(|_| Failure::UnexpectedPage)?;
    let mut offers = Vec::new();
    for item in items {
        let update_id = json_field(&item, "id");
        let hwid = json_field(&item, "hwid").to_ascii_lowercase();
        let title = json_field(&item, "title");
        if !is_guid_text(&update_id)
            || hwid.is_empty()
            || json_field(&item, "class").eq_ignore_ascii_case("firmware")
            || json_field(&item, "class").eq_ignore_ascii_case("extension")
            || extension_title(&title)
        {
            continue;
        }
        let revision = json_field(&item, "revision")
            .parse::<u32>()
            .map_err(|_| Failure::UnexpectedPage)?;
        let date = parse_iso_date(&json_field(&item, "date"));
        let version = version_in_text(&title).unwrap_or_default();
        let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        for device in devices {
            if device.kind() == DeviceKind::Firmware {
                continue;
            }
            let rank = device
                .model_ids()
                .find_map(|(rank, id)| id.eq_ignore_ascii_case(&hwid).then_some(rank));
            let Some(rank) = rank.filter(|rank| *rank <= device.current_rank()) else {
                continue;
            };
            if !is_newer(device, date, &version) {
                continue;
            }
            offers.push(DriverOffer {
                instance_id: device.instance_id.clone(),
                source: DriverSource::WindowsUpdate,
                title: title.clone(),
                version: version.clone(),
                date,
                size_bytes,
                match_rank: rank,
                wu_revision: Some(revision),
                payload: OfferPayload::Package {
                    update_id: update_id.clone(),
                },
            });
        }
    }
    Ok(offers)
}

fn wu_install(update_id: &str, revision: u32) -> Result<bool, Failure> {
    if !is_guid_text(update_id) {
        return Err(Failure::UpdateGone);
    }
    let script = WU_INSTALL_SCRIPT
        .replace("__UPDATE_ID__", update_id)
        .replace("__REVISION__", &revision.to_string());
    let (code, output) = powershell(&script, Duration::from_secs(2700), None)?;
    wu_install_result(code, &output)
}

fn wu_install_result(code: i32, output: &str) -> Result<bool, Failure> {
    if let Some(reason) = tagged(output, "ERR ") {
        return Err(wu_failure(reason));
    }
    match (code, tagged(output, "DONE ")) {
        (0, Some("0")) => Ok(false),
        (0, Some("1")) => Ok(true),
        _ => Err(tool_failure("PowerShell", code, output)),
    }
}

fn xml_values(xml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for chunk in xml.split("<LookupValue").skip(1) {
        let name = element_after(chunk, "<Name", "</Name>")
            .map(html_text)
            .unwrap_or_default();
        let value = element_after(chunk, "<Value", "</Value>")
            .map(html_text)
            .unwrap_or_default();
        if !name.is_empty() && !value.is_empty() {
            out.push((name, value));
        }
    }
    out
}

fn normalize_gpu(name: &str) -> String {
    name.to_ascii_lowercase()
        .replace("nvidia", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn nvidia_installed_version(driver_version: &str) -> Option<String> {
    let parts: Vec<&str> = driver_version.trim().split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let digits = format!("{}{:0>4}", parts[2], parts[3]);
    if digits.len() < 5 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let tail = &digits[digits.len() - 5..];
    Some(format!("{}.{}", &tail[..3], &tail[3..]))
}

fn nvidia_version_key(version: &str) -> Option<(u32, u32)> {
    let (major, minor) = version.trim().split_once('.')?;
    if minor.contains('.') {
        return None;
    }
    Some((major.parse().ok()?, minor.parse().ok()?))
}

fn parse_nvidia_date(text: &str) -> Option<DriverDate> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let cleaned = text.replace(',', " ");
    let tokens: Vec<String> = cleaned
        .split_whitespace()
        .map(|t| t.to_ascii_lowercase())
        .collect();
    let (month_pos, month) = tokens.iter().enumerate().find_map(|(i, t)| {
        MONTHS
            .iter()
            .position(|m| t.starts_with(m))
            .map(|m| (i, m as u8 + 1))
    })?;
    let day: u8 = tokens.get(month_pos + 1)?.parse().ok()?;
    let year: u16 = tokens.get(month_pos + 2)?.parse().ok()?;
    Some(DriverDate { year, month, day })
}

fn json_field(value: &serde_json::Value, key: &str) -> String {
    match value.get(key) {
        Some(serde_json::Value::String(text)) => text.trim().to_string(),
        Some(serde_json::Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

pub fn is_nvidia_gpu(device: &Device) -> bool {
    device.kind() == DeviceKind::Display
        && device
            .hardware_ids
            .iter()
            .any(|id| id.to_ascii_uppercase().starts_with("PCI\\VEN_10DE&"))
}

fn nvidia_offer(
    device: &Device,
    build: u32,
    cancel: &AtomicBool,
) -> Result<Option<DriverOffer>, Failure> {
    let wanted = normalize_gpu(device.display_name());
    if !["geforce", "rtx", "gtx", "quadro", "titan"]
        .iter()
        .any(|family| wanted.contains(family))
    {
        return Ok(None);
    }
    let laptop = wanted.contains("laptop") || wanted.contains("notebook");
    let series = xml_values(&http::get_text(&format!(
        "{}?TypeID=2&ParentID=1",
        NVIDIA_LOOKUP
    ))?);
    let model_digits: String = wanted
        .split_whitespace()
        .find(|token| token.len() >= 3 && token.chars().all(|c| c.is_ascii_digit()))
        .map(|token| token.chars().take(2).collect())
        .unwrap_or_default();
    let mut ordered: Vec<&(String, String)> = series
        .iter()
        .filter(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            lower.contains("geforce")
                || lower.contains("rtx")
                || lower.contains("quadro")
                || lower.contains("titan")
        })
        .filter(|(name, _)| name.to_ascii_lowercase().contains("notebook") == laptop)
        .collect();
    ordered.sort_by_key(|(name, _)| {
        if !model_digits.is_empty() && name.contains(&format!(" {}", model_digits)) {
            0
        } else {
            1
        }
    });
    let mut found: Option<(String, String)> = None;
    for (_, psid) in ordered.iter().take(40) {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let families = xml_values(&http::get_text(&format!(
            "{}?TypeID=3&ParentID={}",
            NVIDIA_LOOKUP, psid
        ))?);
        if let Some((_, pfid)) = families
            .iter()
            .find(|(name, _)| normalize_gpu(name) == wanted)
        {
            found = Some((psid.to_string(), pfid.clone()));
            break;
        }
    }
    let Some((psid, pfid)) = found else {
        return Ok(None);
    };
    let systems = xml_values(&http::get_text(&format!(
        "{}?TypeID=4&ParentID={}",
        NVIDIA_LOOKUP, psid
    ))?);
    let wanted_os = if build >= 22000 {
        "windows 11"
    } else {
        "windows 10 64-bit"
    };
    let os_id = systems
        .iter()
        .find(|(name, _)| name.to_ascii_lowercase() == wanted_os)
        .map(|(_, value)| value.clone())
        .unwrap_or_else(|| {
            if build >= 22000 {
                "135".to_string()
            } else {
                "57".to_string()
            }
        });
    let url = format!(
        "{}?func=DriverManualLookup&psid={}&pfid={}&osID={}&languageCode=1033&beta=0&isWHQL=1&dltype=-1&dch=1&upCRD=0&qnf=0&sort1=0&numberOfResults=1",
        NVIDIA_DRIVERS, psid, pfid, os_id
    );
    let json: serde_json::Value =
        serde_json::from_str(&http::get_text(&url)?).map_err(|_| Failure::UnexpectedPage)?;
    let Some(info) = json
        .get("IDS")
        .and_then(|ids| ids.as_array())
        .and_then(|ids| ids.first())
        .and_then(|first| first.get("downloadInfo"))
    else {
        return Ok(None);
    };
    let latest = json_field(info, "Version");
    let download = json_field(info, "DownloadURL");
    if latest.is_empty()
        || !download_host(&download, ".nvidia.com")
        || !download.to_ascii_lowercase().ends_with(".exe")
    {
        return Ok(None);
    }
    let installed = if device.provider.to_ascii_uppercase().contains("NVIDIA") {
        nvidia_installed_version(&device.version)
    } else {
        None
    };
    let newer = match (
        nvidia_version_key(&latest),
        installed.as_deref().and_then(nvidia_version_key),
    ) {
        (Some(new), Some(current)) => new > current,
        (Some(_), None) => device.needs_driver() || device.is_generic(),
        _ => false,
    };
    if !newer {
        return Ok(None);
    }
    Ok(Some(DriverOffer {
        instance_id: device.instance_id.clone(),
        source: DriverSource::Nvidia,
        title: format!("NVIDIA {}", latest),
        version: latest,
        date: parse_nvidia_date(&json_field(info, "ReleaseDateTime")),
        size_bytes: parse_size_text(&json_field(info, "DownloadURLFileSize")),
        match_rank: 0,
        wu_revision: None,
        payload: OfferPayload::Nvidia { url: download },
    }))
}

pub fn driver_backup_dir() -> PathBuf {
    AppSettings::app_data_dir().join("DriverBackup")
}

fn history_path() -> PathBuf {
    AppSettings::app_data_dir().join("drivers.json")
}

fn safe_folder_name(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let short: String = cleaned.trim().trim_matches('.').chars().take(60).collect();
    if short.trim().is_empty() {
        "device".to_string()
    } else {
        short.trim().to_string()
    }
}

pub fn system_tool(name: &str) -> String {
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut buffer = [0u16; 1024];
    let len = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    let directory = if len > 0 && len < buffer.len() {
        String::from_utf16_lossy(&buffer[..len])
    } else {
        String::from("C:\\Windows\\System32")
    };
    Path::new(&directory)
        .join(name)
        .to_string_lossy()
        .to_string()
}

fn pnputil(args: &[&str]) -> Result<(i32, String), Failure> {
    Ok(run_process(
        &system_tool("pnputil.exe"),
        args,
        true,
        Duration::from_secs(900),
        None,
    )?)
}

fn inf_directory() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Windows"))
        .join("INF")
}

fn staged_packages() -> HashSet<String> {
    std::fs::read_dir(inf_directory())
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase())
                .filter(|name| name.starts_with("oem") && name.ends_with(".inf"))
                .collect()
        })
        .unwrap_or_default()
}

fn package_infs(directory: &Path, out: &mut Vec<Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            package_infs(&path, out);
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("inf"))
        {
            if let Ok(bytes) = std::fs::read(&path) {
                out.push(bytes);
            }
        }
    }
}

fn unstage_packages(packages: &HashSet<String>, files: &Path) {
    let mut ours = Vec::new();
    package_infs(files, &mut ours);
    for package in packages {
        let staged = std::fs::read(inf_directory().join(package)).unwrap_or_default();
        if !staged.is_empty() && ours.contains(&staged) {
            let _ = pnputil(&["/delete-driver", package]);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub instance_id: String,
    pub name: String,
    pub old_version: String,
    pub old_date: Option<DriverDate>,
    pub new_version: String,
    pub new_inf: String,
    pub backup_dir: Option<PathBuf>,
    pub stamp: String,
}

pub fn load_history() -> Vec<HistoryEntry> {
    let path = history_path();
    let Ok(bytes) = std::fs::read(&path) else {
        return Vec::new();
    };
    match serde_json::from_slice(&bytes) {
        Ok(entries) => entries,
        Err(_) => {
            let _ = std::fs::rename(&path, path.with_extension("json.bad"));
            Vec::new()
        }
    }
}

fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn save_history(entries: &[HistoryEntry]) -> Result<(), String> {
    write_json(&history_path(), entries)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct KeptOffer {
    instance_id: String,
    version: String,
    date: Option<DriverDate>,
    source: Option<DriverSource>,
    payload: Option<OfferPayload>,
    wu_revision: Option<u32>,
    current_version: String,
    current_date: Option<DriverDate>,
}

impl KeptOffer {
    fn new(device: &Device, offer: &DriverOffer) -> Self {
        Self {
            instance_id: device.instance_id.clone(),
            version: offer.version.clone(),
            date: offer.date,
            source: Some(offer.source),
            payload: Some(offer.payload.clone()),
            wu_revision: offer.wu_revision,
            current_version: device.version.clone(),
            current_date: device.date,
        }
    }

    fn hides(&self, offer: &DriverOffer) -> bool {
        self.instance_id == offer.instance_id
            && self.version == offer.version
            && self.date == offer.date
            && self.source == Some(offer.source)
            && self.payload.as_ref() == Some(&offer.payload)
            && self.wu_revision == offer.wu_revision
    }

    fn still_current(&self, device: &Device) -> bool {
        self.source.is_some()
            && self.payload.is_some()
            && self.instance_id == device.instance_id
            && self.current_version == device.version
            && self.current_date == device.date
    }
}

fn kept_path() -> PathBuf {
    AppSettings::app_data_dir().join("drivers-kept.json")
}

fn load_kept() -> Vec<KeptOffer> {
    std::fs::read(kept_path())
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn remember_kept(device: &Device, offer: &DriverOffer) {
    let entry = KeptOffer::new(device, offer);
    let mut kept = load_kept();
    kept.retain(|old| {
        if old.instance_id == entry.instance_id {
            old.still_current(device) && !old.hides(offer)
        } else {
            read_device_by_id(&old.instance_id).is_some_and(|now| old.still_current(&now))
        }
    });
    kept.push(entry);
    let _ = write_json(&kept_path(), &kept);
}

fn forget_kept(instance_id: &str) {
    let mut kept = load_kept();
    let count = kept.len();
    kept.retain(|old| old.instance_id != instance_id);
    if kept.len() != count {
        let _ = write_json(&kept_path(), &kept);
    }
}

fn trusted_backup(dir: &Path) -> Option<PathBuf> {
    let root = std::fs::canonicalize(driver_backup_dir()).ok()?;
    let real = std::fs::canonicalize(dir).ok()?;
    if real == root || !real.starts_with(&root) {
        return None;
    }
    let text = real.to_string_lossy();
    Some(if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        real.clone()
    })
}

fn remove_backup(dir: &Path) {
    let Some(real) = trusted_backup(dir) else {
        return;
    };
    if std::fs::remove_dir_all(&real).is_ok() {
        if let Some(parent) = real.parent().filter(|parent| trusted_backup(parent).is_some()) {
            let _ = std::fs::remove_dir(parent);
        }
    }
}

fn export_current_driver(device: &Device, into: &Path) -> Result<Option<PathBuf>, Failure> {
    use windows_sys::Win32::Foundation::{ERROR_DISK_FULL, ERROR_HANDLE_DISK_FULL};
    let inf = device.inf.trim();
    if !inf.to_ascii_lowercase().starts_with("oem") {
        return Ok(None);
    }
    let target = into.join(format!("{} - {}", safe_folder_name(device.display_name()), inf));
    std::fs::create_dir_all(&target).map_err(disk_failure)?;
    let target_text = target.to_string_lossy().to_string();
    let (code, output) = pnputil(&["/export-driver", inf, &target_text])?;
    match code {
        0 => Ok(Some(target)),
        _ if matches!(code as u32, ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL) => {
            Err(Failure::DiskFull)
        }
        _ => Err(tool_failure("pnputil", code, &output)),
    }
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn move_backup(exported: &Path, stamp: &str) -> Option<PathBuf> {
    let name = exported.file_name()?.to_string_lossy().to_string();
    let parent = driver_backup_dir().join(stamp);
    std::fs::create_dir_all(&parent).ok()?;
    let target = (1..100)
        .map(|n| {
            if n == 1 {
                parent.join(&name)
            } else {
                parent.join(format!("{name} {n}"))
            }
        })
        .find(|path| !path.exists());
    if let Some(target) = target {
        for attempt in 0..5u64 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(250 * attempt));
            }
            if std::fs::rename(exported, &target).is_ok() {
                return Some(target);
            }
        }
        if copy_tree(exported, &target).is_ok() {
            return Some(target);
        }
        let _ = std::fs::remove_dir_all(&target);
    }
    let _ = std::fs::remove_dir(&parent);
    None
}

fn keep_backup(staging: http::DownloadDirectory, exported: &Path, stamp: &str) -> PathBuf {
    match move_backup(exported, stamp) {
        Some(target) => target,
        None => {
            staging.persist();
            exported.to_path_buf()
        }
    }
}

fn verify_cab(cab: &Path, digest: &CabDigest) -> Result<(), Failure> {
    let (expected, sha256) = match digest {
        CabDigest::Sha256(value) => (value, true),
        CabDigest::Sha1(value) => (value, false),
        CabDigest::Signed => {
            return http::verify_installer(cab).map_err(|_| Failure::BadSignature);
        }
    };
    let actual = http::file_digest_base64(cab, sha256).map_err(|err| match err {
        http::DigestError::Read(error) => disk_failure(error),
        http::DigestError::Crypto(detail) => Failure::Windows(detail),
    })?;
    if actual == *expected {
        Ok(())
    } else {
        Err(Failure::Corrupted)
    }
}

fn inf_text(bytes: &[u8]) -> String {
    match bytes {
        [0xFF, 0xFE, rest @ ..] => String::from_utf16_lossy(&utf16_units(rest)),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn inf_version_value(text: &str, key: &str) -> Option<String> {
    let mut in_version = false;
    for raw in text.lines() {
        let line = raw.split(';').next().unwrap_or("").trim();
        if line.starts_with('[') {
            in_version = line.eq_ignore_ascii_case("[version]");
            continue;
        }
        if !in_version {
            continue;
        }
        if let Some((name, value)) = line.split_once('=') {
            if name.trim().eq_ignore_ascii_case(key) {
                return Some(value.trim().trim_matches('"').trim().to_string());
            }
        }
    }
    None
}

fn is_extension_inf(text: &str) -> bool {
    inf_version_value(text, "ClassGuid")
        .is_some_and(|guid| guid.eq_ignore_ascii_case("{e2f84ce7-8efa-411c-aa69-97454ca4cb57}"))
        || inf_version_value(text, "Class").is_some_and(|class| class.eq_ignore_ascii_case("Extension"))
}

fn only_extension_infs(files: &Path, version: [u32; 4]) -> bool {
    let mut infs = Vec::new();
    package_infs(files, &mut infs);
    let offered: Vec<String> = infs
        .iter()
        .map(|bytes| inf_text(bytes))
        .filter(|text| {
            inf_version_value(text, "DriverVer")
                .and_then(|value| value.split(',').nth(1).and_then(parse_version))
                == Some(version)
        })
        .collect();
    !offered.is_empty() && offered.iter().all(|text| is_extension_inf(text))
}

fn work_directory() -> Result<http::DownloadDirectory, Failure> {
    http::DownloadDirectory::new().map_err(Failure::Disk)
}

fn download_with_progress(
    url: &str,
    target: &Path,
    report: &mut dyn FnMut(TaskState),
) -> Result<(), HttpError> {
    let mut last: Option<u8> = None;
    report(TaskState::Downloading(None));
    http::download(url, target, &mut |done, total| {
        let percent = total
            .filter(|t| *t > 0)
            .map(|t| (done.saturating_mul(100) / t).min(100) as u8);
        if percent != last {
            last = percent;
            report(TaskState::Downloading(percent));
        }
    })
}

fn install_package(
    before: &Device,
    offer: &DriverOffer,
    update_id: &str,
    backup: &mut dyn FnMut() -> Result<(), Failure>,
    report: &mut dyn FnMut(TaskState),
) -> Result<Option<bool>, Failure> {
    let html = http::get_text(&format!("{}{}", CATALOG_DETAILS, update_id))?;
    let details = parse_catalog_details(&html)?;
    if extension_title(&details.title) {
        return Err(Failure::ExtensionPackage);
    }
    let rank = before.match_rank(&details.hardware_ids);
    let version_text = &details.version;
    if !supports_arch(&details.arch, native_arch())
        || rank.is_none_or(|rank| rank > before.current_rank())
        || !is_newer(before, details.version_date, version_text)
    {
        return Err(Failure::PackageMismatch);
    }
    let version = parse_version(version_text).ok_or(Failure::PackageMismatch)?;
    let date = details.version_date;
    if parse_version(&offer.version) != Some(version)
        || offer.date.is_some_and(|expected| date != Some(expected))
    {
        return Err(Failure::UpdateGone);
    }
    let (url, digest) = catalog_download_url(update_id)?;
    let work = work_directory()?;
    let files = work.path().join("files");
    std::fs::create_dir(&files).map_err(|e| Failure::Disk(e.to_string()))?;
    let cab = work.path().join("package.cab");
    download_with_progress(&url, &cab, report)?;
    report(TaskState::Installing);
    verify_cab(&cab, &digest)?;
    let (code, output) = run_process(
        &system_tool("expand.exe"),
        &[&cab.to_string_lossy(), "-F:*", &files.to_string_lossy()],
        true,
        Duration::from_secs(600),
        None,
    )?;
    if code != 0 {
        return Err(tool_failure("expand", code, &output));
    }
    if only_extension_infs(&files, version) {
        return Err(Failure::ExtensionPackage);
    }
    if !package_has_matching_driver(&files, before, version, date)? {
        return Err(Failure::PackageMismatch);
    }
    backup()?;
    let staged_before = staged_packages();
    let pattern = files.join("*.inf");
    let added = pnputil(&["/add-driver", &pattern.to_string_lossy(), "/subdirs"]);
    let staged: HashSet<String> = staged_packages()
        .difference(&staged_before)
        .cloned()
        .collect();
    let result = match added {
        Ok((0 | 259 | 1641 | 3010, _)) => install_best_matching_driver(before, version, date),
        Ok((code, output)) => Err(tool_failure("pnputil", code, &output)),
        Err(err) => Err(err),
    };
    if !matches!(result, Ok(Some(_))) {
        unstage_packages(&staged, &files);
    }
    result
}

fn driver_matches_offer(
    driver: &windows_sys::Win32::Devices::DeviceAndDriverInstallation::SP_DRVINFO_DATA_V2_W,
    version: [u32; 4],
    date: Option<DriverDate>,
) -> bool {
    let driver_version = [48, 32, 16, 0].map(|shift| ((driver.DriverVersion >> shift) & 0xffff) as u32);
    if driver_version != version {
        return false;
    }
    let ft = driver.DriverDate;
    date.is_none_or(|expected| {
        filetime_to_date((u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime))
            == Some(expected)
    })
}

fn package_has_matching_driver(
    files: &Path,
    before: &Device,
    version: [u32; 4],
    date: Option<DriverDate>,
) -> Result<bool, Failure> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiBuildDriverInfoList, SetupDiEnumDriverInfoW, SetupDiGetDeviceInstallParamsW,
        SetupDiSetDeviceInstallParamsW, DI_FLAGSEX_ALLOWEXCLUDEDDRVS, DI_FLAGSEX_RECURSIVESEARCH,
        SPDIT_COMPATDRIVER, SP_DEVINSTALL_PARAMS_W, SP_DRVINFO_DATA_V2_W,
    };
    with_device(&before.instance_id, |set, data| {
        if read_device(set, data).driver_signature() != before.driver_signature() {
            return Err(Failure::DeviceChanged);
        }
        let mut data = *data;
        let mut params: SP_DEVINSTALL_PARAMS_W = unsafe { std::mem::zeroed() };
        params.cbSize = std::mem::size_of_val(&params) as u32;
        if unsafe { SetupDiGetDeviceInstallParamsW(set, &data, &mut params) } == 0 {
            return Err(windows_error());
        }
        let path: Vec<_> = files.as_os_str().encode_wide().collect();
        if path.len() >= params.DriverPath.len() {
            return Err(Failure::Disk(files.display().to_string()));
        }
        params.DriverPath.fill(0);
        params.DriverPath[..path.len()].copy_from_slice(&path);
        params.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS | DI_FLAGSEX_RECURSIVESEARCH;
        if unsafe { SetupDiSetDeviceInstallParamsW(set, &data, &params) } == 0
            || unsafe { SetupDiBuildDriverInfoList(set, &mut data, SPDIT_COMPATDRIVER) } == 0
        {
            return Err(windows_error());
        }
        let mut driver: SP_DRVINFO_DATA_V2_W = unsafe { std::mem::zeroed() };
        driver.cbSize = std::mem::size_of_val(&driver) as u32;
        for index in 0.. {
            if unsafe { SetupDiEnumDriverInfoW(set, &data, SPDIT_COMPATDRIVER, index, &mut driver) } == 0 {
                let error = std::io::Error::last_os_error();
                return if error.raw_os_error()
                    == Some(windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS as i32)
                {
                    Ok(false)
                } else {
                    Err(os_failure(error))
                };
            }
            if driver_matches_offer(&driver, version, date) {
                return Ok(true);
            }
        }
        Ok(false)
    })
    .ok_or(Failure::DeviceGone)?
}

fn install_best_matching_driver(
    before: &Device,
    version: [u32; 4],
    date: Option<DriverDate>,
) -> Result<Option<bool>, Failure> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DiInstallDevice, SetupDiBuildDriverInfoList, SetupDiGetDeviceInstallParamsW,
        SetupDiGetSelectedDriverW, SetupDiSelectBestCompatDrv, SetupDiSetDeviceInstallParamsW,
        DI_FLAGSEX_ALLOWEXCLUDEDDRVS, DI_QUIETINSTALL, SPDIT_COMPATDRIVER,
        SP_DEVINSTALL_PARAMS_W, SP_DRVINFO_DATA_V2_W,
    };
    with_device(&before.instance_id, |set, data| {
        let current = read_device(set, data);
        if current.driver_signature() != before.driver_signature() {
            return Err(Failure::DeviceChanged);
        }
        let mut data = *data;
        let mut params: SP_DEVINSTALL_PARAMS_W = unsafe { std::mem::zeroed() };
        params.cbSize = std::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        let mut driver: SP_DRVINFO_DATA_V2_W = unsafe { std::mem::zeroed() };
        driver.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
        let picked = unsafe {
            if SetupDiGetDeviceInstallParamsW(set, &data, &mut params) == 0 {
                return Err(windows_error());
            }
            params.Flags |= DI_QUIETINSTALL;
            params.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS;
            SetupDiSetDeviceInstallParamsW(set, &data, &params) != 0
                && SetupDiBuildDriverInfoList(set, &mut data, SPDIT_COMPATDRIVER) != 0
                && SetupDiSelectBestCompatDrv(set, &mut data) != 0
                && SetupDiGetSelectedDriverW(set, &data, &mut driver) != 0
        };
        if !picked {
            return Err(windows_error());
        }
        if !driver_matches_offer(&driver, version, date) {
            return Ok(None);
        }
        let mut reboot = 0;
        if unsafe { DiInstallDevice(std::ptr::null_mut(), set, &data, &driver, 0, &mut reboot) }
            == 0
        {
            return Err(windows_error());
        }
        Ok(Some(reboot != 0))
    })
    .ok_or(Failure::DeviceGone)?
}

fn install_driver_version(
    instance_id: &str,
    version: [u32; 4],
    date: Option<DriverDate>,
) -> Result<Option<bool>, Failure> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DiInstallDevice, SetupDiBuildDriverInfoList, SetupDiEnumDriverInfoW,
        SetupDiGetDeviceInstallParamsW, SetupDiSetDeviceInstallParamsW,
        DI_FLAGSEX_ALLOWEXCLUDEDDRVS, DI_QUIETINSTALL, SPDIT_COMPATDRIVER,
        SP_DEVINSTALL_PARAMS_W, SP_DRVINFO_DATA_V2_W,
    };
    with_device(instance_id, |set, data| {
        let mut data = *data;
        let mut params: SP_DEVINSTALL_PARAMS_W = unsafe { std::mem::zeroed() };
        params.cbSize = std::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        if unsafe { SetupDiGetDeviceInstallParamsW(set, &data, &mut params) } == 0 {
            return Err(windows_error());
        }
        params.Flags |= DI_QUIETINSTALL;
        params.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS;
        if unsafe { SetupDiSetDeviceInstallParamsW(set, &data, &params) } == 0
            || unsafe { SetupDiBuildDriverInfoList(set, &mut data, SPDIT_COMPATDRIVER) } == 0
        {
            return Err(windows_error());
        }
        let mut driver: SP_DRVINFO_DATA_V2_W = unsafe { std::mem::zeroed() };
        driver.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
        let mut index = 0;
        loop {
            if unsafe { SetupDiEnumDriverInfoW(set, &data, SPDIT_COMPATDRIVER, index, &mut driver) } == 0 {
                let error = std::io::Error::last_os_error();
                return if error.raw_os_error()
                    == Some(windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS as i32)
                {
                    Ok(None)
                } else {
                    Err(os_failure(error))
                };
            }
            if driver_matches_offer(&driver, version, date) {
                break;
            }
            index += 1;
        }
        let mut reboot = 0;
        if unsafe { DiInstallDevice(std::ptr::null_mut(), set, &data, &driver, 0, &mut reboot) }
            == 0
        {
            return Err(windows_error());
        }
        Ok(Some(reboot != 0))
    })
    .ok_or(Failure::DeviceGone)?
}

fn tar_supports_nvidia(cancel: &AtomicBool) -> bool {
    run_process(
        &system_tool("tar.exe"),
        &["--version"],
        true,
        Duration::from_secs(15),
        Some(cancel),
    )
    .is_ok_and(|(code, output)| code == 0 && output.to_ascii_lowercase().contains("liblzma"))
}

fn install_nvidia(
    url: &str,
    backup: &mut dyn FnMut() -> Result<(), Failure>,
    report: &mut dyn FnMut(TaskState),
) -> Result<bool, Failure> {
    let work = work_directory()?;
    let files = work.path().join("files");
    std::fs::create_dir(&files).map_err(|e| Failure::Disk(e.to_string()))?;
    let package = work.path().join("package.exe");
    download_with_progress(url, &package, report)?;
    http::verify_installer(&package).map_err(|_| Failure::BadSignature)?;
    report(TaskState::Installing);
    let (code, output) = run_process(
        &system_tool("tar.exe"),
        &[
            "-xf",
            &package.to_string_lossy(),
            "-C",
            &files.to_string_lossy(),
        ],
        true,
        Duration::from_secs(1200),
        None,
    )?;
    let setup = files.join("setup.exe");
    if code != 0 || !setup.is_file() {
        return Err(tool_failure("tar", code, &output));
    }
    http::verify_installer(&setup).map_err(|_| Failure::BadSignature)?;
    backup()?;
    let (code, _) = run_process(
        &setup.to_string_lossy(),
        &["-s", "-noreboot", "-noeula", "-nofinish", "Display.Driver"],
        false,
        Duration::from_secs(2700),
        None,
    )?;
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Failure::Installer(code)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallOutcome {
    Updated { reboot: bool },
    Kept,
    Failed(Failure),
}

fn device_has_offer(device: &Device, offer: &DriverOffer) -> bool {
    if device.instance_id != offer.instance_id || device.needs_driver() {
        return false;
    }
    match offer.source {
        DriverSource::Nvidia => {
            device.provider.to_ascii_uppercase().contains("NVIDIA")
                && nvidia_installed_version(&device.version).as_deref()
                    == Some(offer.version.as_str())
        }
        _ => match parse_version(&offer.version) {
            Some(version) => {
                parse_version(&device.version) == Some(version)
                    && offer.date.is_none_or(|date| device.date == Some(date))
            }
            None => offer.version.is_empty() && offer.date.is_some() && device.date == offer.date,
        },
    }
}

fn driver_install_outcome(
    before: &Device,
    after: Option<&Device>,
    offer: &DriverOffer,
    reboot: bool,
) -> InstallOutcome {
    if let Some(now) = after {
        if now.hardware_ids != before.hardware_ids || now.instance_id != before.instance_id {
            return InstallOutcome::Failed(Failure::DeviceChanged);
        }
        let changed = parse_version(&now.version) != parse_version(&before.version)
            || (now.date.is_some() && now.date != before.date);
        if changed && device_has_offer(now, offer) {
            return InstallOutcome::Updated { reboot };
        }
    }
    match after {
        _ if reboot => InstallOutcome::Failed(Failure::RebootPending),
        None => InstallOutcome::Failed(Failure::DeviceGone),
        Some(now) if now.driver_signature() == before.driver_signature() => InstallOutcome::Kept,
        Some(_) => InstallOutcome::Failed(Failure::PackageMismatch),
    }
}

fn history_entry(
    old: &Device,
    new_version: &str,
    new_inf: &str,
    backup_dir: Option<PathBuf>,
    stamp: &str,
) -> HistoryEntry {
    HistoryEntry {
        instance_id: old.instance_id.clone(),
        name: old.display_name().to_string(),
        old_version: old.version.clone(),
        old_date: old.date,
        new_version: new_version.to_string(),
        new_inf: new_inf.to_string(),
        backup_dir,
        stamp: stamp.to_string(),
    }
}

fn install_driver(
    device: &Device,
    offer: &DriverOffer,
    stamp: &str,
    report: &mut dyn FnMut(TaskState),
) -> Result<(InstallOutcome, Option<HistoryEntry>), Failure> {
    report(TaskState::Preparing);
    let before = read_device_by_id(&device.instance_id).ok_or(Failure::DeviceGone)?;
    if before.hardware_ids != device.hardware_ids || before.instance_id != offer.instance_id {
        return Err(Failure::DeviceChanged);
    }
    if before.driver_signature() != device.driver_signature() {
        let outcome = driver_install_outcome(device, Some(&before), offer, false);
        if matches!(outcome, InstallOutcome::Updated { .. }) {
            let entry = history_entry(device, &before.version, &before.inf, None, stamp);
            return Ok((outcome, Some(entry)));
        }
        return Err(Failure::DeviceChanged);
    }
    let staging = http::DownloadDirectory::new_in(&driver_backup_dir()).map_err(Failure::Disk)?;
    let mut exported: Option<PathBuf> = None;
    let mut backed_up = false;
    let mut backup = || -> Result<(), Failure> {
        exported = export_current_driver(&before, staging.path())?;
        backed_up = true;
        Ok(())
    };
    let installed = match (offer.source, &offer.payload) {
        (_, OfferPayload::Nvidia { url }) => install_nvidia(url, &mut backup, report).map(Some),
        (DriverSource::WindowsUpdate, OfferPayload::Package { update_id }) => {
            let revision = offer.wu_revision.ok_or(Failure::UpdateGone)?;
            backup().and_then(|()| {
                report(TaskState::Installing);
                wu_install(update_id, revision).map(Some)
            })
        }
        (_, OfferPayload::Package { update_id }) => {
            install_package(&before, offer, update_id, &mut backup, report)
        }
    };
    let after = read_device_by_id(&device.instance_id);
    let switched = after
        .as_ref()
        .filter(|now| now.driver_signature() != before.driver_signature());
    let outcome = match installed {
        Ok(Some(reboot)) => driver_install_outcome(&before, after.as_ref(), offer, reboot),
        Ok(None) => InstallOutcome::Kept,
        Err(err) if backed_up && (after.is_none() || switched.is_some()) => {
            InstallOutcome::Failed(err)
        }
        Err(err) => return Err(err),
    };
    if outcome == InstallOutcome::Kept {
        return Ok((outcome, None));
    }
    let (new_version, new_inf) = switched
        .map(|now| (now.version.as_str(), now.inf.as_str()))
        .unwrap_or_default();
    let backup_dir = exported
        .as_deref()
        .map(|dir| keep_backup(staging, dir, stamp));
    let entry = history_entry(&before, new_version, new_inf, backup_dir, stamp);
    Ok((outcome, Some(entry)))
}

fn rollback(entry: &HistoryEntry) -> Result<bool, Failure> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DiRollbackDriver, ROLLBACK_FLAG_NO_UI,
    };
    let before = read_device_by_id(&entry.instance_id).ok_or(Failure::DeviceGone)?;
    let old_version = parse_version(&entry.old_version);
    if old_version.is_some()
        && parse_version(&before.version) == old_version
        && before.date == entry.old_date
    {
        if entry.new_inf.is_empty() {
            return Err(Failure::RebootPending);
        }
        return Ok(false);
    }
    if !entry.new_inf.is_empty()
        && (!before.inf.eq_ignore_ascii_case(&entry.new_inf) || before.version != entry.new_version)
    {
        return Err(Failure::DeviceChanged);
    }
    let rolled = with_device(&entry.instance_id, |set, data| {
        let mut reboot = 0;
        let ok = unsafe {
            DiRollbackDriver(
                set,
                data,
                std::ptr::null_mut(),
                ROLLBACK_FLAG_NO_UI,
                &mut reboot,
            )
        } != 0;
        ok.then_some(reboot != 0)
    })
    .ok_or(Failure::DeviceGone)?;
    if let Some(reboot) = rolled {
        return Ok(reboot);
    }
    let version = old_version.ok_or(Failure::NoPreviousDriver)?;
    if let Some(dir) = entry
        .backup_dir
        .as_deref()
        .and_then(trusted_backup)
        .filter(|dir| dir.is_dir())
    {
        let pattern = dir.join("*.inf");
        let (code, output) = pnputil(&["/add-driver", &pattern.to_string_lossy(), "/subdirs"])?;
        if !matches!(code, 0 | 259 | 1641 | 3010) {
            return Err(tool_failure("pnputil", code, &output));
        }
    }
    install_driver_version(&entry.instance_id, version, entry.old_date)?
        .ok_or(Failure::NoPreviousDriver)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TaskKey {
    Device(String),
    Rollback(String),
    Component(ComponentId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskState {
    Queued,
    Preparing,
    Downloading(Option<u8>),
    Installing,
    Done { reboot: bool },
    Kept,
    Failed(Failure),
}

impl TaskState {
    pub fn is_running(&self) -> bool {
        matches!(
            self,
            TaskState::Queued
                | TaskState::Preparing
                | TaskState::Downloading(_)
                | TaskState::Installing
        )
    }
}

#[derive(Debug, Clone)]
pub enum InstallJob {
    Driver(Device, DriverOffer),
    Component(ComponentId),
    Rollback(HistoryEntry),
}

impl InstallJob {
    pub fn key(&self) -> TaskKey {
        match self {
            InstallJob::Driver(device, _) => TaskKey::Device(device.instance_id.clone()),
            InstallJob::Component(id) => TaskKey::Component(*id),
            InstallJob::Rollback(entry) => TaskKey::Rollback(entry.instance_id.clone()),
        }
    }
}

#[derive(Debug)]
pub enum DriverEvent {
    Devices(Vec<Device>),
    Icons {
        request: u64,
        images: Vec<(String, image::RgbaImage)>,
    },
    Offers(Vec<DriverOffer>),
    CatalogProgress(usize),
    Progress {
        done: usize,
        total: usize,
    },
    SourceFailed(DriverSource, Failure),
    WuBlocked,
    Components(Vec<ComponentStatus>),
    ComponentRefreshed(ComponentStatus),
    SearchFinished,
    Task(TaskKey, TaskState),
    DeviceRefreshed(Device),
    RestoreFailed(Vec<InstallJob>, RestoreIssue),
    History(Vec<HistoryEntry>),
    BatchFinished {
        reboot: bool,
        failed: usize,
        updated: bool,
        history_saved: bool,
    },
}

pub type Notify = Arc<dyn Fn() + Send + Sync>;

const RESTORE_SCRIPT: &str = r#"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
try {
  $description = 'Overload Drivers ' + [Guid]::NewGuid().ToString('N')
  $result = ([wmiclass]'\\.\root\default:SystemRestore').CreateRestorePoint($description, 10, 100)
  $code = [int]$result.ReturnValue
  if ($code -ne 0) { 'CODE ' + $code; exit }
  $point = Get-ComputerRestorePoint | Where-Object Description -eq $description | Select-Object -First 1
  if ($point) { 'FOUND' } else { 'CODE MISSING' }
} catch {
  'CODE ' + ('0x{0:X8}' -f $_.Exception.HResult)
}"#;

fn restore_issue(code: &str) -> RestoreIssue {
    match code.to_ascii_uppercase().as_str() {
        "1058" | "0X80070422" => RestoreIssue::Disabled,
        "112" | "0X80070070" => RestoreIssue::LowDisk,
        "1460" => RestoreIssue::TimedOut,
        "MISSING" => RestoreIssue::NotCreated,
        _ => RestoreIssue::Failed(Failure::Windows(code.replace("0X", "0x"))),
    }
}

fn create_driver_restore_point() -> Result<(), RestoreIssue> {
    if read_dword(Hive::Hklm, RESTORE_POLICY, "DisableSR") == Some(1) {
        return Err(RestoreIssue::DisabledByPolicy);
    }
    let previous = read_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY);
    let overridden = previous != Some(0)
        && write_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY, 0).is_ok();
    let result = powershell(RESTORE_SCRIPT, Duration::from_secs(300), None);
    if overridden {
        let _ = match previous {
            Some(value) => write_dword(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY, value),
            None => delete_reg_value(Hive::Hklm, RESTORE_KEY, RESTORE_FREQUENCY),
        };
    }
    let (code, output) = result.map_err(RestoreIssue::Failed)?;
    if output.lines().any(|line| line.trim() == "FOUND") {
        return Ok(());
    }
    Err(match tagged(&output, "CODE ") {
        Some(code) => restore_issue(code),
        None => RestoreIssue::Failed(tool_failure("PowerShell", code, &output)),
    })
}

pub fn run_search(
    generation: u64,
    build: u32,
    tx: Sender<(u64, DriverEvent)>,
    notify: Notify,
    cancel: Arc<AtomicBool>,
) {
    let cancel_events = Arc::clone(&cancel);
    let send = move |event: DriverEvent| {
        if !cancel_events.load(Ordering::Relaxed) && tx.send((generation, event)).is_ok() {
            notify();
        }
    };
    let send = Arc::new(send);
    send(DriverEvent::History(load_history()));
    let devices = scan_devices();
    if cancel.load(Ordering::Relaxed) {
        return;
    }
    send(DriverEvent::Devices(devices.clone()));
    let stored = load_kept();
    let kept: Vec<KeptOffer> = stored
        .iter()
        .filter(|entry| devices.iter().any(|device| entry.still_current(device)))
        .cloned()
        .collect();
    if !devices.is_empty() && kept.len() != stored.len() {
        let _ = write_json(&kept_path(), &kept);
    }
    let send_offers = {
        let send = Arc::clone(&send);
        let kept = kept.clone();
        Arc::new(move |offers: Vec<DriverOffer>| {
            let offers: Vec<DriverOffer> = offers
                .into_iter()
                .filter(|offer| !kept.iter().any(|entry| entry.hides(offer)))
                .collect();
            if !offers.is_empty() {
                send(DriverEvent::Offers(offers));
            }
        })
    };

    let mut groups: Vec<(String, Vec<Device>)> = Vec::new();
    for device in &devices {
        let Some(key) = catalog_key(device) else {
            continue;
        };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, list)) => list.push(device.clone()),
            None => groups.push((key, vec![device.clone()])),
        }
    }
    groups.sort_by_key(|(_, devices)| devices.iter().any(Device::needs_driver));
    let arch = native_arch();
    let nvidia: Vec<Device> = devices
        .iter()
        .filter(|d| arch == "amd64" && is_nvidia_gpu(d))
        .cloned()
        .collect();
    let total = groups.len() + nvidia.len() + 2;
    let done = Arc::new(AtomicUsize::new(0));
    let step = {
        let done = Arc::clone(&done);
        let send = Arc::clone(&send);
        Arc::new(move || {
            let now = done.fetch_add(1, Ordering::SeqCst) + 1;
            send(DriverEvent::Progress { done: now, total });
        })
    };
    send(DriverEvent::Progress { done: 0, total });

    let mut handles = Vec::new();
    {
        let send = Arc::clone(&send);
        let step = Arc::clone(&step);
        handles.push(std::thread::spawn(move || {
            send(DriverEvent::Components(runtimes::detect_all()));
            step();
        }));
    }
    {
        let send = Arc::clone(&send);
        let send_offers = Arc::clone(&send_offers);
        let step = Arc::clone(&step);
        let devices = devices.clone();
        let cancel = Arc::clone(&cancel);
        handles.push(std::thread::spawn(move || {
            if wu_blocked() {
                send(DriverEvent::WuBlocked);
            } else {
                match wu_offers(&devices, &cancel) {
                    Ok(offers) => send_offers(offers),
                    Err(err) => send(DriverEvent::SourceFailed(DriverSource::WindowsUpdate, err)),
                }
            }
            step();
        }));
    }
    if !nvidia.is_empty() {
        let send = Arc::clone(&send);
        let send_offers = Arc::clone(&send_offers);
        let step = Arc::clone(&step);
        let cancel = Arc::clone(&cancel);
        handles.push(std::thread::spawn(move || {
            if !tar_supports_nvidia(&cancel) {
                send(DriverEvent::SourceFailed(DriverSource::Nvidia, Failure::PackageUnavailable));
                for _ in nvidia { step(); }
                return;
            }
            for device in nvidia {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                match nvidia_offer(&device, build, &cancel) {
                    Ok(Some(offer)) => send_offers(vec![offer]),
                    Ok(None) => {}
                    Err(err) => send(DriverEvent::SourceFailed(DriverSource::Nvidia, err)),
                }
                step();
            }
        }));
    }
    let workers = groups.len().min(CATALOG_THREADS);
    let queue = Arc::new(Mutex::new(groups.into_iter().rev()
        .map(|(key, devices)| CatalogGroup::new(key, devices)).collect::<VecDeque<_>>()));
    let ctx = Arc::new(CatalogContext {
        build,
        arch,
        deadline: Instant::now() + CATALOG_TIME_BUDGET,
        cancel,
        details: Mutex::new(HashMap::new()),
        kept,
    });
    let unchecked = Arc::new(AtomicUsize::new(0));
    let last_error: Arc<Mutex<Option<Failure>>> = Arc::new(Mutex::new(None));
    for _ in 0..workers {
        let queue = Arc::clone(&queue);
        let ctx = Arc::clone(&ctx);
        let send_offers = Arc::clone(&send_offers);
        let step = Arc::clone(&step);
        let unchecked = Arc::clone(&unchecked);
        let last_error = Arc::clone(&last_error);
        let send = Arc::clone(&send);
        handles.push(std::thread::spawn(move || loop {
            if ctx.cancel.load(Ordering::Relaxed) {
                break;
            }
            let next = queue.lock().ok().and_then(|mut q| q.pop_front());
            let Some(mut group) = next else { break };
            let previous = group.seen.len();
            let result = group.advance(&ctx, |offer| send_offers(vec![offer.clone()]));
            let checked = group.seen.len() - previous;
            if checked > 0 {
                send(DriverEvent::CatalogProgress(checked));
            }
            match result {
                Ok(CatalogStep::More) => {
                    if let Ok(mut pending) = queue.lock() {
                        pending.push_back(group);
                        continue;
                    }
                    unchecked.fetch_add(group.devices.len(), Ordering::Relaxed);
                }
                Ok(CatalogStep::Finished) => {}
                Ok(CatalogStep::Partial) => {
                    unchecked.fetch_add(group.devices.len(), Ordering::Relaxed);
                    if group.incomplete {
                        if let Ok(mut slot) = last_error.lock() {
                            slot.get_or_insert(Failure::UnexpectedPage);
                        }
                    }
                }
                Err(err) => {
                    unchecked.fetch_add(group.devices.len(), Ordering::Relaxed);
                    if err != Failure::Timeout {
                        if let Ok(mut slot) = last_error.lock() {
                            *slot = Some(err);
                        }
                    }
                }
            }
            step();
        }));
    }
    for handle in handles {
        if handle.join().is_err() {
            unchecked.fetch_add(1, Ordering::Relaxed);
        }
    }
    let unchecked = unchecked.load(Ordering::Relaxed);
    if unchecked > 0 {
        let failure = last_error
            .lock()
            .ok()
            .and_then(|slot| slot.clone())
            .unwrap_or(Failure::Unchecked(unchecked));
        send(DriverEvent::SourceFailed(DriverSource::Catalog, failure));
    }
    send(DriverEvent::SearchFinished);
}

pub fn run_installs(
    jobs: Vec<InstallJob>,
    skip_restore: bool,
    tx: Sender<(u64, DriverEvent)>,
    notify: Notify,
) {
    let send = move |event: DriverEvent| {
        let _ = tx.send((0, event));
        notify();
    };
    http::DownloadDirectory::remove_stale();
    let saved_backups: Vec<PathBuf> = load_history()
        .into_iter()
        .filter_map(|entry| entry.backup_dir)
        .collect();
    http::DownloadDirectory::remove_stale_in(&driver_backup_dir(), &saved_backups);
    for job in &jobs {
        send(DriverEvent::Task(job.key(), TaskState::Queued));
    }
    let first_driver = jobs
        .iter()
        .find(|job| matches!(job, InstallJob::Driver(..)))
        .map(|job| job.key());
    if let (Some(key), false) = (first_driver, skip_restore) {
        send(DriverEvent::Task(key, TaskState::Preparing));
        if let Err(err) = create_driver_restore_point() {
            send(DriverEvent::RestoreFailed(jobs, err));
            return;
        }
    }
    let stamp = local_stamp();
    let mut history = load_history();
    let mut history_saved = true;
    let mut reboot_any = false;
    let mut failed = 0usize;
    let mut updated = false;
    for job in jobs {
        let key = job.key();
        let mut report = |state: TaskState| send(DriverEvent::Task(key.clone(), state));
        let mut history_changed = false;
        let mut stale_backups: Vec<PathBuf> = Vec::new();
        let result: Result<TaskState, Failure> = match &job {
            InstallJob::Driver(device, offer) => install_driver(device, offer, &stamp, &mut report)
                .map(|(outcome, entry)| {
                    if let Some(mut entry) = entry {
                        for old in history.iter().filter(|old| old.instance_id == entry.instance_id) {
                            let Some(dir) = old.backup_dir.clone() else {
                                continue;
                            };
                            if entry.backup_dir.is_none()
                                && old.old_version == entry.old_version
                                && old.old_date == entry.old_date
                            {
                                entry.backup_dir = Some(dir);
                            } else if entry.backup_dir.as_ref() != Some(&dir) {
                                stale_backups.push(dir);
                            }
                        }
                        history.retain(|old| old.instance_id != entry.instance_id);
                        history.push(entry);
                        history_changed = true;
                    }
                    match outcome {
                        InstallOutcome::Updated { reboot } => {
                            forget_kept(&device.instance_id);
                            TaskState::Done { reboot }
                        }
                        InstallOutcome::Kept => {
                            remember_kept(device, offer);
                            TaskState::Kept
                        }
                        InstallOutcome::Failed(err) => TaskState::Failed(err),
                    }
                }),
            InstallJob::Component(id) => {
                runtimes::install(*id, &mut report).map(|reboot| TaskState::Done { reboot })
            }
            InstallJob::Rollback(entry) => {
                report(TaskState::Installing);
                rollback(entry).map(|reboot| {
                    stale_backups.extend(
                        history
                            .iter()
                            .filter(|old| old.instance_id == entry.instance_id)
                            .filter_map(|old| old.backup_dir.clone()),
                    );
                    stale_backups.extend(entry.backup_dir.clone());
                    history.retain(|old| old.instance_id != entry.instance_id);
                    history_changed = true;
                    TaskState::Done { reboot }
                })
            }
        };
        if history_changed {
            let saved = save_history(&history).is_ok();
            history_saved &= saved;
            if saved {
                for dir in &stale_backups {
                    remove_backup(dir);
                }
            }
            send(DriverEvent::History(history.clone()));
        }
        let state = result.unwrap_or_else(TaskState::Failed);
        if matches!(state, TaskState::Failed(_)) {
            failed += 1;
            reboot_any |= matches!(state, TaskState::Failed(Failure::RebootPending));
        }
        if let TaskState::Done { reboot } = state {
            reboot_any |= reboot;
            updated = true;
        }
        send(DriverEvent::Task(key.clone(), state));
        match &key {
            TaskKey::Device(id) | TaskKey::Rollback(id) => {
                if let Some(device) = read_device_by_id(id) {
                    send(DriverEvent::DeviceRefreshed(device));
                }
            }
            TaskKey::Component(id) => {
                send(DriverEvent::ComponentRefreshed(runtimes::detect_one(*id)))
            }
        }
    }
    send(DriverEvent::BatchFinished {
        reboot: reboot_any,
        failed,
        updated,
        history_saved,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn live_device_icons_at_multiple_dpis() {
        let devices = scan_devices();
        assert!(!devices.is_empty());
        assert!(load_device_icon("", 28).is_none());
        let app_source = super::super::apps::IconSource::Resource {
            path: std::env::current_exe().unwrap(),
            index: 0,
        };

        for px in [28, 42] {
            let app_icon = super::super::apps::load_app_icon(&app_source, px)
                .expect("application resource icon");
            assert_eq!(app_icon.dimensions(), (px, px));
            let started = Instant::now();
            let mut loaded = 0;
            for device in &devices {
                if let Some(icon) = load_device_icon(&device.instance_id, px) {
                    assert_eq!(icon.dimensions(), (px, px));
                    assert!(icon.pixels().all(|pixel| {
                        pixel.0[..3].iter().all(|&value| value <= pixel[3])
                    }));
                    loaded += 1;
                }
            }
            assert!(loaded > 0);
            println!(
                "{loaded}/{} icons at {px}px in {:?}",
                devices.len(),
                started.elapsed()
            );
        }
    }

    fn device(hwids: &[&str], matching: &str, version: &str, date: Option<DriverDate>) -> Device {
        Device {
            instance_id: "PCI\\TEST".into(),
            name: "Test".into(),
            class: "Net".into(),
            manufacturer: String::new(),
            hardware_ids: hwids.iter().map(|s| s.to_string()).collect(),
            compatible_ids: vec!["PCI\\CC_0280".into()],
            version: version.into(),
            date,
            provider: String::new(),
            inf: "oem12.inf".into(),
            matching_id: matching.into(),
            problem: 0,
        }
    }

    fn date(year: u16, month: u8, day: u8) -> Option<DriverDate> {
        Some(DriverDate { year, month, day })
    }

    fn catalog_fixture(ids: &[&str]) -> (CatalogGroup, CatalogContext) {
        let model = "PCI\\VEN_8086&DEV_2725";
        let d = device(&[model], model, "1.0", date(2024, 1, 1));
        let mut group = CatalogGroup::new(model.into(), vec![d]);
        let mut details = HashMap::new();
        group.has_next = false;
        group.rows = ids.iter().map(|&id| {
            let result = if id == "invalid" {
                Err(Failure::UnexpectedPage)
            } else {
                Ok(Arc::new(CatalogDetails {
                    title: "Test".into(), arch: "AMD64".into(), version: id.into(),
                    version_date: date(2025, 1, 1),
                    hardware_ids: HashSet::from([model.to_ascii_lowercase()]),
                }))
            };
            details.insert(id.to_owned(), Arc::new(OnceLock::from(result)));
            CatalogRow {
                update_id: id.into(), title: "Test".into(), products: "Windows 11".into(),
                classification: "Drivers".into(), published: date(2025, 1, 2), size_bytes: 1,
            }
        }).collect::<Vec<_>>().into_iter();
        (group, CatalogContext {
            build: 26100, arch: "amd64", deadline: Instant::now() + Duration::from_secs(5),
            cancel: Arc::new(AtomicBool::new(false)), details: Mutex::new(details), kept: Vec::new(),
        })
    }

    #[test]
    fn catalog_publishes_early_then_resumes_and_only_improves_offers() {
        let (mut group, ctx) = catalog_fixture(&["2.0", "2.0", "3.0", "2.5"]);
        let mut versions = Vec::new();
        assert_eq!(group.advance(&ctx, |o| versions.push(o.version.clone())), Ok(CatalogStep::More));
        assert_eq!(versions, ["2.0"]);
        assert_eq!(group.seen.len(), 1);
        assert_eq!(group.advance(&ctx, |o| versions.push(o.version.clone())), Ok(CatalogStep::Finished));
        assert_eq!(versions, ["2.0", "3.0"]);
        assert_eq!(group.fetched, 3);
        assert_eq!(group.best[0].as_ref().unwrap().version, "3.0");
    }

    #[test]
    fn catalog_preserves_verified_offers_on_partial_results_and_cancellation() {
        let (mut group, ctx) = catalog_fixture(&["2.0", "invalid"]);
        assert_eq!(group.advance(&ctx, |_| {}), Ok(CatalogStep::More));
        assert_eq!(group.advance(&ctx, |_| panic!()), Ok(CatalogStep::Partial));
        assert_eq!(group.best[0].as_ref().unwrap().version, "2.0");
        let (mut group, ctx) = catalog_fixture(&["2.0", "3.0"]);
        assert_eq!(group.advance(&ctx, |_| {}), Ok(CatalogStep::More));
        ctx.cancel.store(true, Ordering::Relaxed);
        assert_eq!(group.advance(&ctx, |_| panic!()), Err(Failure::Timeout));
        assert_eq!(group.seen.len(), 1);
        assert_eq!(group.best[0].as_ref().unwrap().version, "2.0");
    }

    #[test]
    fn missing_catalog_date_keeps_an_existing_offer_but_marks_the_group_partial() {
        let (mut group, ctx) = catalog_fixture(&["2.0", "3.0"]);
        let mut later = (*ctx.details("3.0", ctx.deadline).unwrap()).clone();
        later.version_date = None;
        ctx.details.lock().unwrap().insert("3.0".into(), Arc::new(OnceLock::from(Ok(Arc::new(later)))));
        assert_eq!(group.advance(&ctx, |_| {}), Ok(CatalogStep::More));
        assert_eq!(group.advance(&ctx, |_| panic!()), Ok(CatalogStep::Partial));
        assert_eq!(group.best[0].as_ref().unwrap().version, "2.0");
    }

    #[test]
    fn catalog_cache_expires_and_replacing_metadata_keeps_size_accurate() {
        let (_, ctx) = catalog_fixture(&["2.0"]);
        let details = ctx.details("2.0", ctx.deadline).unwrap();
        let mut cache = MetadataCache::default();
        let now = Instant::now();
        let end = now + Duration::from_secs(3);
        cache.insert("id", now, end, Arc::clone(&details));
        let bytes = cache.bytes;
        assert!(bytes > 0);
        assert!(Arc::ptr_eq(&cache.lookup("id", now).unwrap(), &details));
        assert!(cache.lookup("id", end).is_none());
        cache.insert("id", now, end, Arc::clone(&details));
        assert_eq!(cache.bytes, bytes);
        let stale = Arc::new(CatalogDetails { version: "0.1".into(), ..(*details).clone() });
        cache.insert("id", now - Duration::from_millis(1), end, stale);
        assert!(Arc::ptr_eq(&cache.lookup("id", now).unwrap(), &details));
    }

    #[test]
    fn incomplete_or_late_metadata_cannot_validate_a_search() {
        let title = r#"<span id="ScopedViewHandler_titleText">Test</span>"#;
        let arch = r#"<div id="archDiv">Architecture: AMD64</div>"#;
        let ids = r#"<div id="driverhwIDs"><div>PCI\VEN_8086</div></div>"#;
        for page in [title.to_owned(), format!("{title}{arch}"), format!("{title}{ids}")] {
            assert!(matches!(parse_catalog_details(&page), Err(Failure::UnexpectedPage)));
        }
        assert!(matches!(parse_catalog_details(&format!("{title}{arch}{ids}")), Err(Failure::UnexpectedPage)));
        let version = r#"<span id="ScopedViewHandler_version">2.0.0</span>"#;
        assert!(parse_catalog_details(&format!("{title}{arch}{ids}{version}")).is_ok());
        let (mut group, ctx) = catalog_fixture(&["2.0"]);
        group.remaining = Duration::ZERO;
        assert_eq!(group.advance(&ctx, |_| panic!()), Err(Failure::Timeout));
        assert!(matches!(ctx.details("2.0", Instant::now()), Err(Failure::Timeout)));
    }

    #[test]
    fn filetime_converts_to_calendar_date() {
        assert_eq!(filetime_to_date(132_539_328_000_000_000), date(2021, 1, 1));
        assert_eq!(filetime_to_date(0), None);
    }

    #[test]
    fn newer_rule_follows_date_then_version() {
        let d = device(
            &["PCI\\VEN_8086&DEV_2725"],
            "PCI\\VEN_8086&DEV_2725",
            "23.10.0.8",
            date(2025, 3, 1),
        );
        assert!(is_newer(&d, date(2026, 4, 13), "24.40.0.4"));
        assert!(!is_newer(&d, date(2024, 1, 1), "99.0.0.0"));
        assert!(is_newer(&d, date(2025, 3, 1), "23.10.0.9"));
        assert!(!is_newer(&d, date(2025, 3, 1), "23.10.0.8"));
    }

    #[test]
    fn compatible_match_is_generic() {
        let d = device(
            &["PCI\\VEN_8086&DEV_2725"],
            "PCI\\CC_0280",
            "1.0",
            date(2006, 6, 21),
        );
        assert!(d.is_generic());
        assert!(!is_newer(&d, date(2001, 1, 1), "0.1"));
    }

    #[test]
    fn rank_blocks_less_specific_driver() {
        let d = device(
            &[
                "PCI\\VEN_8086&DEV_2725&SUBSYS_00248086",
                "PCI\\VEN_8086&DEV_2725",
            ],
            "PCI\\VEN_8086&DEV_2725&SUBSYS_00248086",
            "1.0",
            date(2025, 1, 1),
        );
        let generic: HashSet<String> = ["pci\\ven_8086&dev_2725".to_string()].into_iter().collect();
        assert_eq!(d.match_rank(&generic), Some(1));
        assert_eq!(d.current_rank(), 0);
    }

    #[test]
    fn pci_model_compatible_id_is_specific() {
        let mut device = device(
            &[
                "PCI\\VEN_14E4&DEV_43A0&SUBSYS_0000106B",
                "PCI\\VEN_14E4&DEV_43A0&CC_0280",
            ],
            "PCI\\VEN_14E4&DEV_43A0",
            "7.77.119.0",
            date(2020, 4, 21),
        );
        device.compatible_ids = vec!["PCI\\VEN_14E4&DEV_43A0".into(), "PCI\\CC_0280".into()];
        assert_eq!(device.current_rank(), 2);
        assert_eq!(
            device.match_rank(&HashSet::from(["pci\\ven_14e4&dev_43a0".into()])),
            Some(2)
        );
        assert_eq!(
            device.match_rank(&HashSet::from(["pci\\cc_0280".into()])),
            None
        );
        assert!(!is_newer(&device, date(2016, 10, 17), "7.35.351.0"));
        assert!(supports_arch("AMD64 , X86", "amd64"));
        assert!(!supports_arch("AMD64 , X86", "arm64"));
    }

    #[test]
    #[ignore]
    fn live_legacy_catalog_offer_and_download() {
        let mut broadcom = device(&["PCI\\VEN_14E4&DEV_43A0&SUBSYS_0000106B"], "", "", None);
        broadcom.inf.clear();
        broadcom.compatible_ids = vec!["PCI\\VEN_14E4&DEV_43A0".into()];
        let context = CatalogContext {
            build: 26100,
            arch: "amd64",
            deadline: Instant::now() + CATALOG_TIME_BUDGET,
            cancel: Arc::new(AtomicBool::new(false)),
            details: Mutex::new(HashMap::new()),
            kept: Vec::new(),
        };
        let offers = catalog_offers("PCI\\VEN_14E4&DEV_43A0", &[broadcom], &context).unwrap();
        let offer = offers.first().expect("BCM4360 driver");
        let OfferPayload::Package { update_id, .. } = &offer.payload else {
            panic!("Catalog package");
        };
        let (url, digest) = catalog_download_url(update_id).expect("BCM4360 CAB link");
        assert!(url.starts_with("https://"));
        assert!(matches!(digest, CabDigest::Sha256(_)));
        println!("BCM4360 {} · {}", offer.version, update_id);

        let mut intel = device(&["PCI\\VEN_8086&DEV_2725&SUBSYS_00248086"], "", "", None);
        intel.inf.clear();
        let offers = catalog_offers("PCI\\VEN_8086&DEV_2725", &[intel], &context).unwrap();
        assert_eq!(offers.first().expect("AX210 driver").match_rank, 0);
        assert!(!scan_devices().is_empty());
    }

    #[test]
    #[ignore]
    fn live_package_preflight_matches_an_installed_driver_copy() {
        let windows = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let work = std::env::temp_dir().join(format!("overload-preflight-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&work).unwrap();
        let matching = scan_devices().into_iter().take(32).any(|device| {
            let Some(version) = parse_version(&device.version) else { return false };
            let source = Path::new(&device.inf);
            let Some(name) = source.file_name().filter(|_| source.components().count() == 1) else {
                return false;
            };
            let copy = work.join(name);
            if std::fs::copy(windows.join("INF").join(name), &copy).is_err() {
                return false;
            }
            let result = package_has_matching_driver(&work, &device, version, device.date);
            std::fs::remove_file(copy).unwrap();
            result.unwrap_or(false)
        });
        std::fs::remove_dir(work).unwrap();
        assert!(matching);
    }

    #[test]
    #[ignore]
    fn live_windows_update_search() {
        let devices = scan_devices();
        match wu_offers(&devices, &AtomicBool::new(false)) {
            Ok(offers) => {
                for offer in &offers {
                    println!("WU {} {} {:?}", offer.title, offer.version, offer.date);
                }
                println!("{} offers for {} devices", offers.len(), devices.len());
            }
            Err(failure) => {
                println!("WU failure {failure:?}");
                assert!(!matches!(failure, Failure::Tool { .. } | Failure::UnexpectedPage));
            }
        }
        assert_eq!(wu_install("not-a-guid", 1), Err(Failure::UpdateGone));
    }

    #[test]
    fn nvidia_version_mapping() {
        assert_eq!(
            nvidia_installed_version("32.0.16.2147").as_deref(),
            Some("621.47")
        );
        assert_eq!(
            nvidia_installed_version("31.0.15.5222").as_deref(),
            Some("552.22")
        );
        assert_eq!(
            nvidia_installed_version("32.0.15.6094").as_deref(),
            Some("560.94")
        );
        assert_eq!(parse_nvidia_date("Tue Dec 01, 2026"), date(2026, 12, 1));
    }

    #[test]
    fn products_respect_build() {
        let win10 = "Windows 10, version 1809 and later, Servicing Drivers, Windows 10 S, version 1809 and later, Servicing Drivers";
        let win11_25h2 = "Windows 11 Client, version 25H2 and later, Servicing Drivers";
        assert!(product_fits(win10, 19045));
        assert!(product_fits(win10, 26100));
        assert!(!product_fits(win10, 17134));
        assert!(!product_fits(win11_25h2, 26100));
        assert!(product_fits(win11_25h2, 26200));
        assert!(!product_fits(win11_25h2, 19045));
        assert!(!product_fits(
            "Windows Server 2016 and Later Servicing Drivers",
            26100
        ));
        assert!(!product_fits(
            "Windows 11 Client, version 26H1 and later, Servicing Drivers",
            26200
        ));
        assert!(product_fits(
            "Windows 11 Client, version 26H1 and later, Servicing Drivers",
            28000
        ));
        assert!(!product_fits(
            "Windows 11 Client, version 27H1 and later, Servicing Drivers",
            28000
        ));
        assert!(!product_fits("Windows 10 IoT Enterprise, version 1809 and later", 26100));
        assert!(product_fits(
            "Windows 10, version 1809 and later, Servicing Drivers, Windows Server 2019 and later, Servicing Drivers",
            19045
        ));
        assert!(!product_fits(
            "Windows - Server, version 21H2 and later, Servicing Drivers",
            26100
        ));
        assert!(product_fits(
            "Windows 10 Mobile, version 1607, Windows 10, version 1607 and later, Servicing Drivers",
            19045
        ));
    }

    #[test]
    fn extension_packages_are_detected() {
        let extension = "[Version]\r\nSignature=\"$WINDOWS NT$\"\r\nClass=Extension\r\nClassGuid={E2F84CE7-8EFA-411C-AA69-97454CA4CB57} ; extension\r\nDriverVer=05/14/2026,27.0.4.28\r\n[Manufacturer]\r\nClass=Display\r\n";
        let base = "[Version]\r\nClass=Display\r\nClassGuid={4d36e968-e325-11ce-bfc1-08002be10318}\r\nDriverVer=05/14/2026,27.0.4.28\r\n";
        assert!(is_extension_inf(extension));
        assert!(!is_extension_inf(base));
        assert_eq!(
            inf_version_value(extension, "DriverVer").as_deref(),
            Some("05/14/2026,27.0.4.28")
        );
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(base.encode_utf16().flat_map(|unit| unit.to_le_bytes()))
            .collect();
        assert_eq!(inf_text(&utf16), base);
        assert!(extension_title("Huawei Device Co., Ltd. - Extension - 27.0.1.1"));
        assert!(extension_title("Contoso Extension Driver Update (1.2.3.4)"));
        assert!(!extension_title("Intel(R) PROSet/Wireless WiFi Software extension"));
        assert!(!extension_title("Intel(R) Software Guard Extensions Device"));
        assert!(!extension_title("Intel Corporation - System - 2.25.100.3"));
        assert!(!extension_title("Intel Corporation SoftwareComponent Driver Update (24.1070.0.1)"));
        assert!(!extension_title("Intel - Net - 24.40.0.4"));
    }

    #[test]
    fn setup_errors_map_to_reasons() {
        let code = |value: u32| os_failure(std::io::Error::from_raw_os_error(value as i32));
        assert_eq!(code(0xE000_0248), Failure::DriverBlocked);
        assert_eq!(code(0xE000_0247), Failure::DriverStoreFailed);
        assert_eq!(code(0xE000_020B), Failure::DeviceGone);
        assert_eq!(code(0xE000_0235), Failure::Wow64);
        assert_eq!(code(0xE000_0246), Failure::Setup(0xE000_0246));
        assert_eq!(code(112), Failure::DiskFull);
        assert!(matches!(code(5), Failure::Windows(_)));
    }

    #[test]
    fn catalog_dialog_digest_is_parsed() {
        let html = "downloadInformation[0].files[0].url = 'https://x';\ndownloadInformation[0].files[0].digest = 'SYKVw3JspTrRSl4kqueomilz+Xk=';\ndownloadInformation[0].files[0].sha256 = 'Hzq7ZoCUfWGVjPUtbFopfqJU9TfqtaLioIb1E54JrtY=';";
        assert_eq!(
            dialog_value(html, "downloadInformation[0].files[0].sha256").as_deref(),
            Some("Hzq7ZoCUfWGVjPUtbFopfqJU9TfqtaLioIb1E54JrtY=")
        );
        assert_eq!(dialog_value(html, "downloadInformation[0].files[1].sha256"), None);
    }

    #[test]
    fn catalog_keys_for_common_buses() {
        let mut d = device(
            &["PCI\\VEN_14E4&DEV_43A0&SUBSYS_0000106B&REV_03"],
            "",
            "",
            None,
        );
        assert_eq!(catalog_key(&d).as_deref(), Some("PCI\\VEN_14E4&DEV_43A0"));
        d.hardware_ids = vec!["USB\\VID_0BDA&PID_8771&REV_0200".into()];
        assert_eq!(catalog_key(&d).as_deref(), Some("USB\\VID_0BDA&PID_8771"));
        d.hardware_ids = vec!["HDAUDIO\\FUNC_01&VEN_10EC&DEV_0897&SUBSYS_1458A0C3&REV_1003".into()];
        assert_eq!(
            catalog_key(&d).as_deref(),
            Some("HDAUDIO\\FUNC_01&VEN_10EC&DEV_0897")
        );
        d.hardware_ids = vec!["ACPI\\PNP0C0A".into()];
        assert_eq!(catalog_key(&d), None);
        d.hardware_ids = vec!["ACPI\\VEN_PNP&DEV_0501".into(), "ACPI\\PNP0501".into()];
        assert_eq!(catalog_key(&d), None);
        d.hardware_ids = vec!["ACPI\\VEN_INT&DEV_33A0".into(), "ACPI\\INT33A0".into()];
        assert_eq!(catalog_key(&d).as_deref(), Some("ACPI\\INT33A0"));
        d.hardware_ids = vec!["SDIO\\VID_02D0&PID_A9A6&FN_1".into()];
        assert_eq!(catalog_key(&d).as_deref(), Some("SDIO\\VID_02D0&PID_A9A6"));
        d.hardware_ids = vec!["SD\\VID_02D0&PID_4329".into()];
        assert_eq!(catalog_key(&d).as_deref(), Some("SD\\VID_02D0&PID_4329"));
        d.hardware_ids = vec!["SD\\VID_03&OID_5344&PID_SD32G&REV_8.0".into()];
        assert_eq!(catalog_key(&d), None);
        d.hardware_ids = vec!["HID\\VID_046D&PID_C52B&MI_00".into()];
        assert_eq!(catalog_key(&d), None);
        d.hardware_ids = vec!["MONITOR\\SAM0F9C".into()];
        assert_eq!(catalog_key(&d), None);
    }

    #[test]
    fn version_found_in_titles() {
        assert_eq!(
            version_in_text("Intel - Net - 24.40.0.4").as_deref(),
            Some("24.40.0.4")
        );
        assert_eq!(
            version_in_text("Intel net Driver Update (24.40.0.4)").as_deref(),
            Some("24.40.0.4")
        );
        assert_eq!(version_in_text("Realtek 2.5GbE Family Controller"), None);
        assert_eq!(parse_size_text("23.3 MB"), (23.3 * 1024.0 * 1024.0) as u64);
        assert_eq!(
            parse_size_text("1.04 GB"),
            (1.04 * 1024.0 * 1024.0 * 1024.0) as u64
        );
    }

    #[test]
    fn failure_codes_map_to_reasons() {
        assert_eq!(wu_failure("0x80070422"), Failure::WindowsUpdateOff);
        assert_eq!(wu_failure("NOTFOUND"), Failure::UpdateGone);
        assert_eq!(wu_failure("0x80072EE2"), Failure::Offline);
        assert_eq!(
            wu_failure("0x80246007"),
            Failure::WindowsUpdate("0x80246007".into())
        );
        assert_eq!(wu_failure("RESULT4"), Failure::WindowsUpdate(String::new()));
        assert_eq!(restore_issue("1058"), RestoreIssue::Disabled);
        assert_eq!(restore_issue("112"), RestoreIssue::LowDisk);
        assert_eq!(restore_issue("MISSING"), RestoreIssue::NotCreated);
        assert_eq!(
            restore_issue("0x80042308"),
            RestoreIssue::Failed(Failure::Windows("0x80042308".into()))
        );
    }

    #[test]
    fn windows_update_requires_a_revision_only_for_valid_rows() {
        assert_eq!(parse_wu_offers(&[], "[null]"), Ok(Vec::new()));
        let json = r#"[{
            "id":"12345678-9abc-def0-1234-56789abcdef0",
            "hwid":"PCI\\VEN_8086&DEV_2725", "class":"Net"
        }]"#;
        assert_eq!(parse_wu_offers(&[], json), Err(Failure::UnexpectedPage));
    }

    #[test]
    fn windows_update_requires_an_unambiguous_success() {
        assert_eq!(wu_install_result(0, "DONE 0"), Ok(false));
        assert_eq!(wu_install_result(0, "DONE 1"), Ok(true));
        assert_eq!(
            wu_install_result(0, "ERR RESULT3\nDONE 0"),
            Err(Failure::WindowsUpdate("ResultCode 3".into()))
        );
        assert!(wu_install_result(0, "DONE 3").is_err());
        assert!(wu_install_result(1, "DONE 0").is_err());
        assert!(wu_install_result(0, "").is_err());
    }

    fn driver_update() -> (Device, DriverOffer) {
        let before = device(
            &["PCI\\VEN_8086&DEV_2725"],
            "PCI\\VEN_8086&DEV_2725",
            "23.10.0.8",
            date(2025, 3, 1),
        );
        let json = r#"[{
            "id":"12345678-9abc-def0-1234-56789abcdef0", "revision":100,
            "hwid":"PCI\\VEN_8086&DEV_2725", "class":"Net",
            "title":"Intel - Net - 24.40.0.4", "date":"2026-04-13"
        }]"#;
        let mut offers = parse_wu_offers(std::slice::from_ref(&before), json).unwrap();
        (before, offers.pop().unwrap())
    }

    #[test]
    fn kept_offer_only_hides_the_same_revision() {
        let (before, offer) = driver_update();
        assert_eq!(offer.wu_revision, Some(100));
        let encoded = serde_json::to_vec(&KeptOffer::new(&before, &offer)).unwrap();
        let kept: KeptOffer = serde_json::from_slice(&encoded).unwrap();
        assert!(kept.still_current(&before));
        assert!(kept.hides(&offer));
        let mut other = offer.clone();
        other.wu_revision = Some(101);
        assert!(!kept.hides(&other));
        other = offer.clone();
        other.date = date(2026, 4, 14);
        assert!(!kept.hides(&other));
        other = offer.clone();
        other.payload = OfferPayload::Package {
            update_id: "12345678-9abc-def0-1234-56789abcdef1".into(),
        };
        assert!(!kept.hides(&other));
        other = offer.clone();
        other.source = DriverSource::Catalog;
        assert!(!kept.hides(&other));

        let legacy: KeptOffer = serde_json::from_value(serde_json::json!({
            "instance_id": before.instance_id,
            "version": offer.version,
            "current_version": before.version,
            "current_date": before.date,
        }))
        .unwrap();
        assert!(!legacy.still_current(&before));
        assert!(!legacy.hides(&offer));
    }

    #[test]
    fn driver_success_requires_the_offered_change() {
        let (before, offer) = driver_update();
        let outcome = |now: Option<&Device>, reboot| {
            driver_install_outcome(&before, now, &offer, reboot)
        };
        assert_eq!(outcome(Some(&before), false), InstallOutcome::Kept);
        assert_eq!(
            outcome(Some(&before), true),
            InstallOutcome::Failed(Failure::RebootPending)
        );
        assert_eq!(
            outcome(None, false),
            InstallOutcome::Failed(Failure::DeviceGone)
        );
        let mut now = before.clone();
        now.date = offer.date;
        now.version = "24.40.0.5".into();
        assert_eq!(
            outcome(Some(&now), false),
            InstallOutcome::Failed(Failure::PackageMismatch)
        );
        now.version = offer.version.clone();
        assert_eq!(
            outcome(Some(&now), false),
            InstallOutcome::Updated { reboot: false }
        );
        assert_eq!(
            outcome(Some(&now), true),
            InstallOutcome::Updated { reboot: true }
        );
        let mut missing = now.clone();
        missing.inf.clear();
        assert_eq!(
            outcome(Some(&missing), false),
            InstallOutcome::Failed(Failure::PackageMismatch)
        );
        let mut different = now.clone();
        different.hardware_ids.clear();
        assert_eq!(
            outcome(Some(&different), false),
            InstallOutcome::Failed(Failure::DeviceChanged)
        );
        let mut renamed = now.clone();
        renamed.inf = "oem13.inf".into();
        assert_eq!(
            driver_install_outcome(&now, Some(&renamed), &offer, false),
            InstallOutcome::Failed(Failure::PackageMismatch)
        );
        let mut older = now.clone();
        older.date = before.date;
        assert_eq!(
            driver_install_outcome(&older, Some(&now), &offer, false),
            InstallOutcome::Updated { reboot: false }
        );
    }

    #[test]
    fn changed_device_is_accepted_only_with_offered_driver() {
        let (mut now, offer) = driver_update();
        now.version = "24.40.0.4".into();
        now.date = date(2026, 4, 13);
        assert!(device_has_offer(&now, &offer));
        now.date = date(2026, 4, 14);
        assert!(!device_has_offer(&now, &offer));
        let dated = DriverOffer {
            version: String::new(),
            date: date(2026, 4, 14),
            ..offer.clone()
        };
        assert!(device_has_offer(&now, &dated));
        now.provider = "NVIDIA".into();
        now.version = "32.0.16.2147".into();
        let nvidia = DriverOffer {
            source: DriverSource::Nvidia,
            version: "621.47".into(),
            wu_revision: None,
            payload: OfferPayload::Nvidia { url: String::new() },
            ..offer
        };
        assert!(device_has_offer(&now, &nvidia));
    }

    #[test]
    fn nvidia_offer_wins_only_when_newer() {
        let catalog = DriverOffer {
            instance_id: "x".into(),
            source: DriverSource::Catalog,
            title: String::new(),
            version: "32.0.16.2147".into(),
            date: date(2026, 11, 28),
            size_bytes: 0,
            match_rank: 0,
            wu_revision: None,
            payload: OfferPayload::Package {
                update_id: String::new(),
            },
        };
        let mut nvidia = DriverOffer {
            source: DriverSource::Nvidia,
            version: "621.47".into(),
            date: date(2026, 12, 1),
            payload: OfferPayload::Nvidia { url: String::new() },
            ..catalog.clone()
        };
        assert!(!better_offer(&nvidia, &catalog));
        assert!(better_offer(&catalog, &nvidia));
        nvidia.version = "625.10".into();
        assert!(better_offer(&nvidia, &catalog));
    }

    #[test]
    fn progressive_driver_choice_is_independent_of_arrival_order() {
        let (_, base) = driver_update();
        let specific = DriverOffer {
            source: DriverSource::Catalog, match_rank: 0, version: "32.0.16.2147".into(), ..base
        };
        let generic = DriverOffer { match_rank: 1, version: "32.0.16.2510".into(), ..specific.clone() };
        let nvidia = DriverOffer {
            source: DriverSource::Nvidia, version: "623.00".into(),
            payload: OfferPayload::Nvidia { url: String::new() }, ..specific.clone()
        };
        let all = [&specific, &generic, &nvidia];
        for order in [[0,1,2], [0,2,1], [1,0,2], [1,2,0], [2,0,1], [2,1,0]] {
            let mut candidates = DriverCandidates::default();
            for index in order {
                candidates.consider(all[index].clone());
            }
            assert_eq!(candidates.preferred(), Some(&nvidia));
        }
    }

    #[test]
    #[ignore]
    fn live_scan_and_catalog() {
        let devices = scan_devices();
        assert!(!devices.is_empty());
        let ctx = CatalogContext {
            build: 26100,
            arch: native_arch(),
            deadline: Instant::now() + CATALOG_TIME_BUDGET,
            cancel: Arc::new(AtomicBool::new(false)),
            details: Mutex::new(HashMap::new()),
            kept: Vec::new(),
        };
        let mut keys = HashSet::new();
        for device in &devices {
            println!(
                "{} | {} | {} | {:?} | {}",
                device.display_name(),
                device.class,
                device.version,
                device.date,
                device.hardware_ids.first().cloned().unwrap_or_default()
            );
            if let Some(key) = catalog_key(device) {
                if keys.insert(key.clone()) {
                    match catalog_offers(&key, std::slice::from_ref(device), &ctx) {
                        Ok(offers) => {
                            for offer in offers {
                                println!(
                                    "    OFFER {} {} {:?} {}",
                                    offer.title, offer.version, offer.date, offer.size_bytes
                                );
                            }
                        }
                        Err(err) => println!("    ERR {:?}", err),
                    }
                }
            }
            if is_nvidia_gpu(device) {
                println!(
                    "    NVIDIA {:?}",
                    nvidia_offer(device, 26100, &AtomicBool::new(false))
                );
            }
        }
    }
}
