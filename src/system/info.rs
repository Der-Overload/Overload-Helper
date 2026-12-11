use serde::{Deserialize, Serialize};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub is_windows_11: bool,
    pub build_number: u32,
    pub edition_id: String,
    pub total_ram_gb: f64,
    pub used_ram_percent: u32,
    pub is_admin: bool,
    pub system_dark_mode: bool,
    pub tamper_protection_on: bool,
}

impl Default for SystemInfo {
    fn default() -> Self {
        Self::detect()
    }
}

impl SystemInfo {
    pub fn detect() -> Self {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let cur_ver = hklm
            .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
            .ok();

        let build_number: u32 = cur_ver
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber").ok())
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(19045);

        let is_windows_11 = build_number >= 22000;

        let edition_id = cur_ver
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("EditionID").ok())
            .unwrap_or_else(|| "Unknown".to_string());

        let (total_ram_gb, used_ram_percent) = detect_memory();
        let is_admin = detect_is_admin();
        let system_dark_mode = detect_personalization();
        let tamper_protection_on = detect_tamper_protection();

        Self {
            is_windows_11,
            build_number,
            edition_id,
            total_ram_gb,
            used_ram_percent,
            is_admin,
            system_dark_mode,
            tamper_protection_on,
        }
    }

    pub fn refresh_dynamic(&mut self) {
        let (total_ram_gb, used_ram_percent) = detect_memory();
        self.total_ram_gb = total_ram_gb;
        self.used_ram_percent = used_ram_percent;
        self.system_dark_mode = detect_personalization();
        self.tamper_protection_on = detect_tamper_protection();
    }

    pub fn enterprise_policy_edition(&self) -> bool {
        ["Enterprise", "Education", "IoTEnterprise", "Server"]
            .iter()
            .any(|prefix| self.edition_id.starts_with(prefix))
    }
}

fn detect_personalization() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .ok();
    key.as_ref()
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme").ok())
        .map(|v| v == 0)
        .unwrap_or(true)
}

pub fn detect_tamper_protection() -> bool {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    hklm.open_subkey("SOFTWARE\\Microsoft\\Windows Defender\\Features")
        .ok()
        .and_then(|k| k.get_value::<u32, _>("TamperProtection").ok())
        .map(|v| v == 1 || v == 5)
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
fn detect_memory() -> (f64, u32) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok != 0 {
        let gb = (status.ullTotalPhys as f64) / (1024.0 * 1024.0 * 1024.0);
        (gb, status.dwMemoryLoad)
    } else {
        (0.0, 0)
    }
}

#[cfg(not(target_os = "windows"))]
fn detect_memory() -> (f64, u32) {
    (0.0, 0)
}

#[cfg(target_os = "windows")]
fn detect_is_admin() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut std::ffi::c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned_len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(target_os = "windows"))]
fn detect_is_admin() -> bool {
    false
}
