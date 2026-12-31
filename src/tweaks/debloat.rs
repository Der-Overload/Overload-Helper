use super::TweakIssue;
use crate::backup::{BackupStore, RegBackupEntry, RegKeyBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_tree, delete_reg_value, read_dword, read_string, reg_key_exists,
    reg_key_is_empty_tree, run_powershell, snapshot_dword, snapshot_string, write_dword,
    write_string, Hive,
};
use std::path::PathBuf;

const POLICY_DSH: &str = "SOFTWARE\\Policies\\Microsoft\\Dsh";
const POLICY_WIN_FEEDS: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Feeds";
const POLICY_EXPLORER_USER: &str = "Software\\Policies\\Microsoft\\Windows\\Explorer";
const SEARCH_USER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Search";
const CONTENT_DELIVERY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager";
const EXPLORER_ADV: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
const POLICY_EDGE: &str = "SOFTWARE\\Policies\\Microsoft\\Edge";
const POLICY_ONEDRIVE: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\OneDrive";
const ONEDRIVE_CLSID: &str = "Software\\Classes\\CLSID\\{018D5C66-4533-4307-9B53-224DE2ED1FE6}";
const ONEDRIVE_CLSID_WOW: &str =
    "Software\\Classes\\Wow6432Node\\CLSID\\{018D5C66-4533-4307-9B53-224DE2ED1FE6}";

const CLASSIC_CLSID_1: &str = "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CLASSIC_CLSID_2: &str = "Software\\Classes\\CLSID\\{51668040-5e31-4023-bbe3-149163bd80f1}";
const CLASSIC_CLSID_1_INPROC: &str =
    "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32";
const CLASSIC_CLSID_2_INPROC: &str =
    "Software\\Classes\\CLSID\\{51668040-5e31-4023-bbe3-149163bd80f1}\\InprocServer32";

const CONTENT_DELIVERY_KEYS: &[&str] = &[
    "SubscribedContent-338388Enabled",
    "SubscribedContent-338389Enabled",
    "SubscribedContent-353694Enabled",
    "SubscribedContent-353696Enabled",
    "SystemPaneSuggestionsEnabled",
    "SilentInstalledAppsEnabled",
    "RotatingLockScreenOverlayEnabled",
];

pub const CURATED_BLOATWARE: &[&str] = &[
    "Microsoft.BingNews",
    "Microsoft.BingWeather",
    "Microsoft.BingSearch",
    "Microsoft.GetHelp",
    "Microsoft.Getstarted",
    "Microsoft.MicrosoftOfficeHub",
    "Microsoft.OutlookForWindows",
    "MSTeams",
    "Microsoft.MicrosoftSolitaireCollection",
    "Microsoft.People",
    "Microsoft.WindowsFeedbackHub",
    "Microsoft.YourPhone",
    "Clipchamp.Clipchamp",
    "Microsoft.Todos",
    "Microsoft.PowerAutomateDesktop",
    "MicrosoftCorporationII.QuickAssist",
    "Microsoft.ZuneMusic",
    "Microsoft.ZuneVideo",
    "Microsoft.549981C3F5F10",
];

pub fn detect_disable_widgets() -> bool {
    read_dword(Hive::Hklm, POLICY_DSH, "AllowNewsAndInterests") == Some(0)
        || read_dword(Hive::Hklm, POLICY_WIN_FEEDS, "EnableFeeds") == Some(0)
}

pub fn set_disable_widgets(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POLICY_DSH.to_string(),
            name: "AllowNewsAndInterests".to_string(),
            original: snapshot_dword(Hive::Hklm, POLICY_DSH, "AllowNewsAndInterests"),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POLICY_WIN_FEEDS.to_string(),
            name: "EnableFeeds".to_string(),
            original: snapshot_dword(Hive::Hklm, POLICY_WIN_FEEDS, "EnableFeeds"),
        });
        backup.record_if_absent("disable_widgets", bk)?;
        write_dword(Hive::Hklm, POLICY_DSH, "AllowNewsAndInterests", 0)?;
        write_dword(Hive::Hklm, POLICY_WIN_FEEDS, "EnableFeeds", 0)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_DSH, "AllowNewsAndInterests")?;
        delete_reg_value(Hive::Hklm, POLICY_WIN_FEEDS, "EnableFeeds")?;
        Ok(String::new())
    }
}

pub fn detect_disable_start_bing_search() -> bool {
    read_dword(Hive::Hkcu, POLICY_EXPLORER_USER, "DisableSearchBoxSuggestions") == Some(1)
}

pub fn set_disable_start_bing_search(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: POLICY_EXPLORER_USER.to_string(),
            name: "DisableSearchBoxSuggestions".to_string(),
            original: snapshot_dword(
                Hive::Hkcu,
                POLICY_EXPLORER_USER,
                "DisableSearchBoxSuggestions",
            ),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: SEARCH_USER.to_string(),
            name: "BingSearchEnabled".to_string(),
            original: snapshot_dword(Hive::Hkcu, SEARCH_USER, "BingSearchEnabled"),
        });
        backup.record_if_absent("disable_start_bing_search", bk)?;

        write_dword(Hive::Hkcu, POLICY_EXPLORER_USER, "DisableSearchBoxSuggestions", 1)?;
        write_dword(Hive::Hkcu, SEARCH_USER, "BingSearchEnabled", 0)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hkcu, POLICY_EXPLORER_USER, "DisableSearchBoxSuggestions")?;
        delete_reg_value(Hive::Hkcu, SEARCH_USER, "BingSearchEnabled")?;
        Ok(String::new())
    }
}

pub fn detect_classic_context_menu() -> bool {
    read_string(Hive::Hkcu, CLASSIC_CLSID_1_INPROC, "").as_deref() == Some("")
}

pub fn set_classic_context_menu(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        let mut created_keys = Vec::new();
        for (key, path) in [
            (CLASSIC_CLSID_1, CLASSIC_CLSID_1_INPROC),
            (CLASSIC_CLSID_2, CLASSIC_CLSID_2_INPROC),
        ] {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hkcu,
                path: path.into(),
                name: String::new(),
                original: snapshot_string(Hive::Hkcu, path, ""),
            });
            let created = if !reg_key_exists(Hive::Hkcu, key) {
                Some(key)
            } else if !reg_key_exists(Hive::Hkcu, path) {
                Some(path)
            } else {
                None
            };
            if let Some(created) = created {
                created_keys.push(RegKeyBackupEntry {
                    hive: Hive::Hkcu,
                    path: created.into(),
                });
            }
        }
        bk.created_keys = Some(created_keys);
        backup.record_if_absent("classic_context_menu", bk)?;
        write_string(Hive::Hkcu, CLASSIC_CLSID_1_INPROC, "", "")?;
        write_string(Hive::Hkcu, CLASSIC_CLSID_2_INPROC, "", "")?;
        Ok(String::new())
    } else {
        for (key, path) in [
            (CLASSIC_CLSID_1, CLASSIC_CLSID_1_INPROC),
            (CLASSIC_CLSID_2, CLASSIC_CLSID_2_INPROC),
        ] {
            if read_string(Hive::Hkcu, path, "").as_deref() == Some("") {
                delete_reg_value(Hive::Hkcu, path, "")?;
            }
            if reg_key_is_empty_tree(Hive::Hkcu, key) {
                delete_reg_tree(Hive::Hkcu, key)?;
            }
        }
        Ok(String::new())
    }
}

pub fn ads_suggestions_status() -> super::TweakStatus {
    let disabled = CONTENT_DELIVERY_KEYS.iter()
        .filter(|name| read_dword(Hive::Hkcu, CONTENT_DELIVERY, name) == Some(0))
        .count()
        + usize::from(read_dword(Hive::Hkcu, EXPLORER_ADV, "ShowSyncProviderNotifications") == Some(0));
    if disabled == CONTENT_DELIVERY_KEYS.len() + 1 {
        super::TweakStatus::On
    } else if disabled == 0 {
        super::TweakStatus::Off
    } else {
        super::TweakStatus::Partial
    }
}

pub fn set_disable_ads_suggestions(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for &name in CONTENT_DELIVERY_KEYS {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hkcu,
                path: CONTENT_DELIVERY.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hkcu, CONTENT_DELIVERY, name),
            });
        }
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: EXPLORER_ADV.to_string(),
            name: "ShowSyncProviderNotifications".to_string(),
            original: snapshot_dword(Hive::Hkcu, EXPLORER_ADV, "ShowSyncProviderNotifications"),
        });
        backup.record_if_absent("disable_ads_and_suggestions", bk)?;

        for &name in CONTENT_DELIVERY_KEYS {
            write_dword(Hive::Hkcu, CONTENT_DELIVERY, name, 0)?;
        }
        write_dword(Hive::Hkcu, EXPLORER_ADV, "ShowSyncProviderNotifications", 0)?;
        Ok(String::new())
    } else {
        for &name in CONTENT_DELIVERY_KEYS {
            write_dword(Hive::Hkcu, CONTENT_DELIVERY, name, 1)?;
        }
        write_dword(Hive::Hkcu, EXPLORER_ADV, "ShowSyncProviderNotifications", 1)?;
        Ok(String::new())
    }
}

pub fn detect_disable_edge_background() -> bool {
    read_dword(Hive::Hklm, POLICY_EDGE, "StartupBoostEnabled") == Some(0)
        && read_dword(Hive::Hklm, POLICY_EDGE, "BackgroundModeEnabled") == Some(0)
}

#[derive(Debug, Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct OneDriveInstall {
    user: bool,
    machine: bool,
}

fn onedrive_install() -> OneDriveInstall {
    OneDriveInstall {
        user: std::env::var_os("LOCALAPPDATA").is_some_and(|path| {
            PathBuf::from(path).join(r"Microsoft\OneDrive\OneDrive.exe").is_file()
        }),
        machine: ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"].into_iter().any(|name| {
            std::env::var_os(name).is_some_and(|path| {
                PathBuf::from(path).join(r"Microsoft OneDrive\OneDrive.exe").is_file()
            })
        }),
    }
}

pub fn onedrive_status() -> super::TweakStatus {
    use super::TweakStatus;
    let removed = read_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC") == Some(1);
    let installed = onedrive_install();
    match (removed, installed.machine || installed.user) {
        (true, false) => TweakStatus::On,
        (true, true) => TweakStatus::Partial,
        (false, _) => TweakStatus::Off,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneDriveIssue {
    SetupMissing,
    SetupUntrusted,
    SetupNotStarted,
    SetupTimeout,
    SetupFailed(i32),
    StillInstalled,
    ReinstallUnverified,
}

impl std::fmt::Display for OneDriveIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SetupMissing => f.write_str("Windows did not include OneDriveSetup.exe on this PC"),
            Self::SetupUntrusted => f.write_str("OneDriveSetup.exe has no valid digital signature"),
            Self::SetupNotStarted => f.write_str("OneDriveSetup could not be started"),
            Self::SetupTimeout => f.write_str("OneDriveSetup took too long"),
            Self::SetupFailed(code) => write!(f, "OneDriveSetup ({code})"),
            Self::StillInstalled => f.write_str("OneDrive removal could not be verified"),
            Self::ReinstallUnverified => f.write_str("OneDrive reinstallation could not be verified"),
        }
    }
}

fn run_onedrive_setup(args: &[&str]) -> Result<(), OneDriveIssue> {
    let root = std::env::var_os("SystemRoot").ok_or(OneDriveIssue::SetupMissing)?;
    let path = ["SysWOW64", "System32"].iter()
        .map(|dir| PathBuf::from(&root).join(dir).join("OneDriveSetup.exe"))
        .find(|path| path.is_file())
        .ok_or(OneDriveIssue::SetupMissing)?;
    crate::system::http::verify_installer(&path).map_err(|_| OneDriveIssue::SetupUntrusted)?;
    let exe = path.to_str().ok_or(OneDriveIssue::SetupMissing)?;
    let (code, _) = crate::system::exec::run_process(
        exe, args, false, std::time::Duration::from_secs(120), None,
    )
    .map_err(|error| match error {
        crate::system::exec::RunError::Timeout(_) | crate::system::exec::RunError::Cancelled(_) => {
            OneDriveIssue::SetupTimeout
        }
        _ => OneDriveIssue::SetupNotStarted,
    })?;
    if matches!(code, 0 | 3010) {
        Ok(())
    } else {
        Err(OneDriveIssue::SetupFailed(code))
    }
}

pub fn restore_onedrive_install(original: OneDriveInstall) -> Result<(), OneDriveIssue> {
    let current = onedrive_install();
    if original.machine && !current.machine {
        run_onedrive_setup(&["/silent", "/allusers"])?;
    } else if original.user && !current.user && !current.machine {
        run_onedrive_setup(&["/silent"])?;
    }
    let after = onedrive_install();
    if (original.machine && !after.machine) || (original.user && !after.user && !after.machine) {
        return Err(OneDriveIssue::ReinstallUnverified);
    }
    Ok(())
}

pub fn set_remove_onedrive(enable: bool, backup: &mut BackupStore) -> Result<String, TweakIssue> {
    let settings = [
        (Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC", 1),
        (Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSync", 1),
        (Hive::Hkcu, ONEDRIVE_CLSID, "System.IsPinnedToNameSpaceTree", 0),
        (Hive::Hkcu, ONEDRIVE_CLSID_WOW, "System.IsPinnedToNameSpaceTree", 0),
    ];
    if enable {
        let installed = onedrive_install();
        let registry = settings.iter().map(|&(hive, path, name, _)| RegBackupEntry {
            hive,
            path: path.into(),
            name: name.into(),
            original: snapshot_dword(hive, path, name),
        }).collect();
        backup.record_if_absent("remove_onedrive", TweakBackup {
            registry,
            onedrive_install: Some(installed),
            ..TweakBackup::default()
        })?;
        if installed.user {
            run_onedrive_setup(&["/uninstall"]).map_err(TweakIssue::OneDrive)?;
        }
        if installed.machine {
            run_onedrive_setup(&["/uninstall", "/allusers"]).map_err(TweakIssue::OneDrive)?;
        }
        let after = onedrive_install();
        if after.user || after.machine {
            return Err(TweakIssue::OneDrive(OneDriveIssue::StillInstalled));
        }
        for (hive, path, name, value) in settings {
            write_dword(hive, path, name, value)?;
        }
    } else {
        for (hive, path, name, value) in settings {
            if read_dword(hive, path, name) == Some(value) {
                delete_reg_value(hive, path, name)?;
            }
        }
    }
    Ok(String::new())
}

pub fn set_disable_edge_background(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for name in ["StartupBoostEnabled", "BackgroundModeEnabled"] {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: POLICY_EDGE.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, POLICY_EDGE, name),
            });
        }
        backup.record_if_absent("disable_edge_background", bk)?;
        write_dword(Hive::Hklm, POLICY_EDGE, "StartupBoostEnabled", 0)?;
        write_dword(Hive::Hklm, POLICY_EDGE, "BackgroundModeEnabled", 0)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_EDGE, "StartupBoostEnabled")?;
        delete_reg_value(Hive::Hklm, POLICY_EDGE, "BackgroundModeEnabled")?;
        Ok(String::new())
    }
}

const APPX_JSON_MARKER: &str = "OVERLOAD_JSON:";

const PROTECTED_APPX_EXACT: &[&str] = &[
    "Microsoft.WindowsStore",
    "Microsoft.StorePurchaseApp",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.SecHealthUI",
    "Microsoft.AAD.BrokerPlugin",
    "Microsoft.AccountsControl",
    "Microsoft.BioEnrollment",
    "Microsoft.CredDialogHost",
    "Microsoft.ECApp",
    "Microsoft.LockApp",
    "Microsoft.Win32WebViewHost",
    "Microsoft.Windows.CloudExperienceHost",
    "Microsoft.Windows.Search",
    "Microsoft.Windows.ShellExperienceHost",
    "Microsoft.Windows.StartMenuExperienceHost",
    "MicrosoftWindows.UndockedDevKit",
    "Microsoft.Services.Store.Engagement",
    "Windows.CBSPreview",
    "windows.immersivecontrolpanel",
    "Windows.PrintDialog",
];

const PROTECTED_APPX_PREFIXES: &[&str] = &[
    "Microsoft.VCLibs.",
    "Microsoft.NET.Native.",
    "Microsoft.UI.Xaml.",
    "Microsoft.WindowsAppRuntime.",
    "MicrosoftCorporationII.WinAppRuntime.",
    "Microsoft.DirectXRuntime",
    "MicrosoftWindows.Client.",
    "Microsoft.LanguageExperiencePack",
    "Microsoft.WidgetsPlatformRuntime",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AppxScope {
    CurrentUser,
    AllUsers,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppxPackageState {
    pub package_id: String,
    pub display_name: String,
    pub installed: bool,
    pub provisioned: bool,
    pub installed_full_names: Vec<String>,
    pub provisioned_package_names: Vec<String>,
    pub non_removable: bool,
    pub is_framework: bool,
    pub protected: bool,
    #[serde(default)]
    pub installed_for_current_user: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppxInventory {
    pub scope: AppxScope,
    pub provisioned_checked: bool,
    pub provisioned_error: Option<String>,
    pub packages: Vec<AppxPackageState>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppxRemovalRequest {
    pub package_ids: Vec<String>,
    pub scope: AppxScope,
    pub deprovision: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AppxPackageStatus {
    Removed,
    PartiallyRemoved,
    NotInstalled,
    Protected,
    InvalidId,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppxPackageOutcome {
    pub package_id: String,
    pub display_name: String,
    pub status: AppxPackageStatus,
    pub installed_before: bool,
    pub installed_after: bool,
    pub provisioned_before: bool,
    pub provisioned_after: bool,
    pub removed_instances: usize,
    pub deprovisioned_instances: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppxRemovalReport {
    pub scope: AppxScope,
    pub deprovision_requested: bool,
    pub deprovision_available: bool,
    pub deprovision_error: Option<String>,
    pub outcomes: Vec<AppxPackageOutcome>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppxError {
    InventoryFailed,
    ProvisionedCheckFailed,
    RemovalFailed,
}

impl std::fmt::Display for AppxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InventoryFailed => "Could not read installed Appx packages",
            Self::ProvisionedCheckFailed => "Could not check provisioned Appx packages",
            Self::RemovalFailed => "Appx removal did not complete",
        })
    }
}

#[derive(serde::Deserialize)]
struct RawAppxInventoryItem {
    id: String,
    #[serde(default)]
    dn: String,
    #[serde(default, deserialize_with = "deserialize_string_vec")]
    fn_list: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_string_vec")]
    pn_list: Vec<String>,
    #[serde(default)]
    nr: bool,
    #[serde(default)]
    fw: bool,
    #[serde(default)]
    sys: bool,
    #[serde(default)]
    cu: bool,
}

#[derive(serde::Deserialize)]
struct RawAppxInventory {
    ok: bool,
    #[serde(default)]
    err: Option<String>,
    #[serde(default)]
    pc: bool,
    #[serde(default)]
    pe: Option<String>,
    #[serde(default, deserialize_with = "deserialize_inventory_items")]
    items: Vec<RawAppxInventoryItem>,
}

#[derive(serde::Deserialize)]
struct RawAppxRemovalItem {
    id: String,
    #[serde(default, deserialize_with = "deserialize_string_vec")]
    errs: Vec<String>,
}

fn deserialize_string_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        Many(Vec<String>),
        One(String),
    }
    match <Option<OneOrMany> as serde::Deserialize>::deserialize(deserializer)? {
        Some(OneOrMany::Many(v)) => Ok(v),
        Some(OneOrMany::One(s)) => Ok(if s.is_empty() { Vec::new() } else { vec![s] }),
        None => Ok(Vec::new()),
    }
}

fn deserialize_inventory_items<'de, D>(
    deserializer: D,
) -> Result<Vec<RawAppxInventoryItem>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        Many(Vec<RawAppxInventoryItem>),
        One(RawAppxInventoryItem),
    }
    match <Option<OneOrMany> as serde::Deserialize>::deserialize(deserializer)? {
        Some(OneOrMany::Many(v)) => Ok(v),
        Some(OneOrMany::One(item)) => Ok(vec![item]),
        None => Ok(Vec::new()),
    }
}

fn parse_removal_items(json: &str) -> Result<Vec<RawAppxRemovalItem>, String> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        Many(Vec<RawAppxRemovalItem>),
        One(RawAppxRemovalItem),
    }
    match serde_json::from_str::<Option<OneOrMany>>(json) {
        Ok(Some(OneOrMany::Many(v))) => Ok(v),
        Ok(Some(OneOrMany::One(item))) => Ok(vec![item]),
        Ok(None) => Ok(Vec::new()),
        Err(e) => Err(format!("Appx removal response parse error: {}", e)),
    }
}

fn ps_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn ps_string_array(values: &[String]) -> String {
    if values.is_empty() {
        "@()".to_string()
    } else {
        let joined = values
            .iter()
            .map(|v| ps_single_quote(v))
            .collect::<Vec<_>>()
            .join(",");
        format!("@({})", joined)
    }
}

fn extract_marked_json(stdout: &str) -> Option<&str> {
    stdout.lines().rev().find_map(|line| {
        line.trim_start_matches('\u{feff}')
            .trim()
            .strip_prefix(APPX_JSON_MARKER)
    })
}

pub fn is_valid_appx_package_id(package_id: &str) -> bool {
    let trimmed = package_id.trim();
    if trimmed.len() < 3 || trimmed.len() > 128 {
        return false;
    }
    if trimmed.starts_with('.') || trimmed.ends_with('.') || trimmed.contains("..") {
        return false;
    }
    trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn is_valid_appx_full_name(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.len() < 3 || trimmed.len() > 255 {
        return false;
    }
    trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'~'))
}

pub fn is_protected_appx_package(package_id: &str) -> bool {
    let trimmed = package_id.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    PROTECTED_APPX_EXACT
        .iter()
        .any(|p| p.eq_ignore_ascii_case(trimmed))
        || PROTECTED_APPX_PREFIXES
            .iter()
            .any(|prefix| lower.starts_with(&prefix.to_ascii_lowercase()))
}

pub fn inspect_appx_packages(
    package_ids: &[&str],
    scope: AppxScope,
    include_provisioned: bool,
) -> Result<AppxInventory, String> {
    let mut seen = std::collections::HashSet::new();
    let mut ordered_ids: Vec<String> = Vec::new();
    let mut valid_ids: Vec<String> = Vec::new();
    for raw in package_ids {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_ascii_lowercase();
        if seen.insert(key) {
            ordered_ids.push(trimmed.to_string());
            if is_valid_appx_package_id(trimmed) {
                valid_ids.push(trimmed.to_string());
            }
        }
    }

    if valid_ids.is_empty() {
        let packages = ordered_ids
            .into_iter()
            .map(|id| {
                let protected = is_protected_appx_package(&id);
                AppxPackageState {
                    display_name: id.clone(),
                    package_id: id,
                    installed: false,
                    provisioned: false,
                    installed_full_names: Vec::new(),
                    provisioned_package_names: Vec::new(),
                    non_removable: false,
                    is_framework: false,
                    protected,
                    installed_for_current_user: false,
                }
            })
            .collect();
        return Ok(AppxInventory {
            scope,
            provisioned_checked: include_provisioned,
            provisioned_error: None,
            packages,
        });
    }

    let targets_ps = ps_string_array(&valid_ids);
    let get_pkg_cmd = match scope {
        AppxScope::AllUsers => "Get-AppxPackage -AllUsers -PackageTypeFilter Main,Framework,Bundle -ErrorAction Stop",
        AppxScope::CurrentUser => "Get-AppxPackage -PackageTypeFilter Main,Framework,Bundle -ErrorAction Stop",
    };
    let current_pkg_cmd = match scope {
        AppxScope::AllUsers => "Get-AppxPackage -PackageTypeFilter Main,Framework,Bundle -ErrorAction Stop",
        AppxScope::CurrentUser => "$pkgs",
    };
    let include_prov_ps = if include_provisioned { "$true" } else { "$false" };

    let script = format!(
        r#"$ProgressPreference = 'SilentlyContinue'
$WarningPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
$targets = {}
$targetSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
foreach ($target in $targets) {{ [void]$targetSet.Add($target) }}
$installedMap = @{{}}
$provMap = @{{}}
$provChecked = $false
$provErr = $null
try {{
    $pkgs = {}
    $currentSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($p in @({})) {{ [void]$currentSet.Add([string]$p.Name) }}
    $pm = $null
    try {{
        [void][Windows.Management.Deployment.PackageManager, Windows.Management.Deployment, ContentType = WindowsRuntime]
        $pm = New-Object Windows.Management.Deployment.PackageManager
    }} catch {{}}
    foreach ($p in $pkgs) {{
        $name = [string]$p.Name
        if (-not $targetSet.Contains($name)) {{ continue }}
        if (-not $installedMap.ContainsKey($name)) {{
            $displayName = $null
            if ($pm) {{
                try {{
                    $package = $pm.FindPackagesForUser('', $p.PackageFamilyName) | Select-Object -First 1
                    if (-not $package) {{ $package = $pm.FindPackages($p.PackageFamilyName) | Select-Object -First 1 }}
                    if ($package) {{ $displayName = [string]$package.DisplayName }}
                }} catch {{}}
            }}
            if ([string]::IsNullOrWhiteSpace($displayName) -or $displayName -like 'ms-resource:*') {{
                $displayName = $name
            }}
            $installedMap[$name] = @{{ d=$displayName; f=(New-Object System.Collections.ArrayList); nr=$false; fw=$false; sys=$false }}
        }}
        $entry = $installedMap[$name]
        if (-not [string]::IsNullOrWhiteSpace($p.PackageFullName)) {{
            [void]$entry.f.Add([string]$p.PackageFullName)
        }}
        if ($p.NonRemovable) {{ $entry.nr = $true }}
        if ($p.IsFramework) {{ $entry.fw = $true }}
        if ([string]$p.SignatureKind -eq 'System') {{ $entry.sys = $true }}
    }}
}} catch {{
    $errorResult = [pscustomobject]@{{ ok=$false; err=[string]$_.Exception.Message }}
    Write-Output ('{}' + (ConvertTo-Json -InputObject $errorResult -Depth 4 -Compress))
    exit 0
}}
if ({}) {{
    try {{
        $provisioned = Get-AppxProvisionedPackage -Online -ErrorAction Stop
        foreach ($package in $provisioned) {{
            $name = [string]$package.DisplayName
            if (-not $targetSet.Contains($name)) {{ continue }}
            if (-not $provMap.ContainsKey($name)) {{
                $provMap[$name] = New-Object System.Collections.ArrayList
            }}
            if (-not [string]::IsNullOrWhiteSpace($package.PackageName)) {{
                [void]$provMap[$name].Add([string]$package.PackageName)
            }}
        }}
        $provChecked = $true
    }} catch {{
        $provErr = [string]$_.Exception.Message
    }}
}}
$list = New-Object System.Collections.ArrayList
foreach ($name in $targets) {{
    $installed = $installedMap[$name]
    $provisioned = $provMap[$name]
    [void]$list.Add([pscustomobject]@{{
        id=$name
        dn=$(if ($installed) {{ $installed.d }} else {{ $name }})
        fn_list=@($installed.f | Where-Object {{ $_ }} | Sort-Object -Unique)
        pn_list=@($provisioned | Where-Object {{ $_ }} | Sort-Object -Unique)
        nr=[bool]$installed.nr
        fw=[bool]$installed.fw
        sys=[bool]$installed.sys
        cu=$currentSet.Contains([string]$name)
    }})
}}
$result = [pscustomobject]@{{ ok=$true; pc=$provChecked; pe=$provErr; items=@($list) }}
Write-Output ('{}' + (ConvertTo-Json -InputObject $result -Depth 5 -Compress))"#,
        targets_ps, get_pkg_cmd, current_pkg_cmd, APPX_JSON_MARKER, include_prov_ps, APPX_JSON_MARKER
    );

    let out = crate::system::exec::run_hidden_timeout(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        std::time::Duration::from_secs(45),
    ).map_err(|err| err.to_string())?;
    let Some(json) = extract_marked_json(&out.stdout) else {
        return Err(if out.stderr.is_empty() {
            "Appx inventory query failed".to_string()
        } else {
            out.stderr
        });
    };

    let raw: RawAppxInventory = serde_json::from_str(json)
        .map_err(|e| format!("Appx inventory parse error: {}", e))?;
    if !raw.ok {
        return Err(raw
            .err
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Appx inventory query failed".to_string()));
    }

    let mut by_key: std::collections::HashMap<String, RawAppxInventoryItem> =
        std::collections::HashMap::new();
    for item in raw.items {
        by_key.insert(item.id.to_ascii_lowercase(), item);
    }

    let packages = ordered_ids
        .into_iter()
        .map(|id| {
            let key = id.to_ascii_lowercase();
            let static_protected = is_protected_appx_package(&id);
            if let Some(item) = by_key.remove(&key) {
                let installed_full_names: Vec<String> = item
                    .fn_list
                    .into_iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let provisioned_package_names: Vec<String> = item
                    .pn_list
                    .into_iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let display_name = if item.dn.trim().is_empty() {
                    id.clone()
                } else {
                    item.dn.trim().to_string()
                };
                let installed = !installed_full_names.is_empty();
                let provisioned = !provisioned_package_names.is_empty();
                let protected = static_protected || item.nr || item.fw || item.sys;
                AppxPackageState {
                    package_id: id,
                    display_name,
                    installed,
                    provisioned,
                    installed_full_names,
                    provisioned_package_names,
                    non_removable: item.nr,
                    is_framework: item.fw,
                    protected,
                    installed_for_current_user: installed && item.cu,
                }
            } else {
                AppxPackageState {
                    display_name: id.clone(),
                    package_id: id,
                    installed: false,
                    provisioned: false,
                    installed_full_names: Vec::new(),
                    provisioned_package_names: Vec::new(),
                    non_removable: false,
                    is_framework: false,
                    protected: static_protected,
                    installed_for_current_user: false,
                }
            }
        })
        .collect();

    Ok(AppxInventory {
        scope,
        provisioned_checked: raw.pc,
        provisioned_error: raw.pe.filter(|s| !s.trim().is_empty()),
        packages,
    })
}

pub fn remove_appx_packages(request: &AppxRemovalRequest) -> Result<AppxRemovalReport, AppxError> {
    if request.package_ids.is_empty() {
        return Ok(AppxRemovalReport {
            scope: request.scope,
            deprovision_requested: request.deprovision,
            deprovision_available: request.deprovision,
            deprovision_error: None,
            outcomes: Vec::new(),
        });
    }

    let mut seen = std::collections::HashSet::new();
    let mut ordered: Vec<String> = Vec::new();
    for raw in &request.package_ids {
        let trimmed = raw.trim().to_string();
        let key = trimmed.to_ascii_lowercase();
        if seen.insert(key) {
            ordered.push(trimmed);
        }
    }

    let valid_ids: Vec<&str> = ordered
        .iter()
        .map(String::as_str)
        .filter(|id| is_valid_appx_package_id(id))
        .collect();

    if valid_ids.is_empty() {
        let outcomes = ordered
            .into_iter()
            .map(|id| AppxPackageOutcome {
                display_name: id.clone(),
                package_id: id,
                status: AppxPackageStatus::InvalidId,
                installed_before: false,
                installed_after: false,
                provisioned_before: false,
                provisioned_after: false,
                removed_instances: 0,
                deprovisioned_instances: 0,
                error: Some("Invalid Appx package ID".to_string()),
            })
            .collect();
        return Ok(AppxRemovalReport {
            scope: request.scope,
            deprovision_requested: request.deprovision,
            deprovision_available: request.deprovision,
            deprovision_error: None,
            outcomes,
        });
    }

    let before_inv = inspect_appx_packages(&valid_ids, request.scope, request.deprovision)
        .map_err(|_| AppxError::InventoryFailed)?;
    if request.deprovision && !before_inv.provisioned_checked {
        return Err(AppxError::ProvisionedCheckFailed);
    }
    let deprovision_available = request.deprovision;
    let deprovision_error = before_inv.provisioned_error.clone();

    let mut before_map: std::collections::HashMap<String, AppxPackageState> =
        std::collections::HashMap::new();
    for pkg in before_inv.packages {
        before_map.insert(pkg.package_id.to_ascii_lowercase(), pkg);
    }

    struct RemovalJob {
        id: String,
        full_names: Vec<String>,
        prov_names: Vec<String>,
    }

    let mut jobs: Vec<RemovalJob> = Vec::new();
    for id in &ordered {
        if !is_valid_appx_package_id(id) {
            continue;
        }
        let key = id.to_ascii_lowercase();
        let Some(state) = before_map.get(&key) else {
            continue;
        };
        if state.protected {
            continue;
        }
        let full_names: Vec<String> = state
            .installed_full_names
            .iter()
            .filter(|n| is_valid_appx_full_name(n))
            .cloned()
            .collect();
        let prov_names: Vec<String> = if deprovision_available {
            state
                .provisioned_package_names
                .iter()
                .filter(|n| is_valid_appx_full_name(n))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        if !full_names.is_empty() || !prov_names.is_empty() {
            jobs.push(RemovalJob {
                id: state.package_id.clone(),
                full_names,
                prov_names,
            });
        }
    }

    let mut ps_errors: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut after_map: std::collections::HashMap<String, AppxPackageState> =
        std::collections::HashMap::new();

    if !jobs.is_empty() {
        let jobs_ps = jobs
            .iter()
            .map(|job| {
                format!(
                    "@{{id={};fn_list={};pn_list={}}}",
                    ps_single_quote(&job.id),
                    ps_string_array(&job.full_names),
                    ps_string_array(&job.prov_names)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let remove_scope_flag = match request.scope {
            AppxScope::AllUsers => " -AllUsers",
            AppxScope::CurrentUser => "",
        };
        let script = format!(
            r#"$ProgressPreference = 'SilentlyContinue'
$WarningPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
$jobs = @({})
$results = New-Object System.Collections.ArrayList
foreach ($job in $jobs) {{
    $errors = New-Object System.Collections.ArrayList
    foreach ($package in $job.pn_list) {{
        try {{
            Remove-AppxProvisionedPackage -Online -PackageName $package -ErrorAction Stop | Out-Null
        }} catch {{
            [void]$errors.Add([string]$_.Exception.Message)
        }}
    }}
    $installed = $job.fn_list | Sort-Object {{ if ($_ -like '*_~_*') {{ 0 }} else {{ 1 }} }}
    foreach ($package in $installed) {{
        try {{
            Remove-AppxPackage -Package $package{} -ErrorAction Stop
        }} catch {{
            [void]$errors.Add([string]$_.Exception.Message)
        }}
    }}
    [void]$results.Add([pscustomobject]@{{ id=$job.id; errs=@($errors) }})
}}
Write-Output ('{}' + (ConvertTo-Json -InputObject @($results) -Depth 5 -Compress))"#,
            jobs_ps, remove_scope_flag, APPX_JSON_MARKER
        );

        let out = run_powershell(&script).map_err(|_| AppxError::RemovalFailed)?;
        let Some(json) = extract_marked_json(&out.stdout) else {
            return Err(AppxError::RemovalFailed);
        };
        for item in parse_removal_items(json).map_err(|_| AppxError::RemovalFailed)? {
            let errs: Vec<String> = item
                .errs
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            ps_errors.insert(item.id.to_ascii_lowercase(), errs);
        }

        let eligible_ids: Vec<&str> = jobs.iter().map(|j| j.id.as_str()).collect();
        let after_inv = inspect_appx_packages(&eligible_ids, request.scope, deprovision_available)
            .map_err(|_| AppxError::InventoryFailed)?;
        if deprovision_available && !after_inv.provisioned_checked {
            return Err(AppxError::ProvisionedCheckFailed);
        }
        for pkg in after_inv.packages {
            after_map.insert(pkg.package_id.to_ascii_lowercase(), pkg);
        }
    }

    let mut outcomes = Vec::with_capacity(ordered.len());
    for id in ordered {
        if !is_valid_appx_package_id(&id) {
            outcomes.push(AppxPackageOutcome {
                display_name: id.clone(),
                package_id: id,
                status: AppxPackageStatus::InvalidId,
                installed_before: false,
                installed_after: false,
                provisioned_before: false,
                provisioned_after: false,
                removed_instances: 0,
                deprovisioned_instances: 0,
                error: Some("Invalid Appx package ID".to_string()),
            });
            continue;
        }
        let key = id.to_ascii_lowercase();
        let Some(before) = before_map.get(&key) else {
            outcomes.push(AppxPackageOutcome {
                display_name: id.clone(),
                package_id: id,
                status: AppxPackageStatus::NotInstalled,
                installed_before: false,
                installed_after: false,
                provisioned_before: false,
                provisioned_after: false,
                removed_instances: 0,
                deprovisioned_instances: 0,
                error: None,
            });
            continue;
        };
        if before.protected {
            outcomes.push(AppxPackageOutcome {
                package_id: before.package_id.clone(),
                display_name: before.display_name.clone(),
                status: AppxPackageStatus::Protected,
                installed_before: before.installed,
                installed_after: before.installed,
                provisioned_before: before.provisioned,
                provisioned_after: before.provisioned,
                removed_instances: 0,
                deprovisioned_instances: 0,
                error: Some("Protected system package".to_string()),
            });
            continue;
        }
        let need_prov_clear = deprovision_available && before.provisioned;
        if !before.installed && !need_prov_clear {
            outcomes.push(AppxPackageOutcome {
                package_id: before.package_id.clone(),
                display_name: before.display_name.clone(),
                status: AppxPackageStatus::NotInstalled,
                installed_before: false,
                installed_after: false,
                provisioned_before: before.provisioned,
                provisioned_after: before.provisioned,
                removed_instances: 0,
                deprovisioned_instances: 0,
                error: None,
            });
            continue;
        }

        let after = after_map.get(&key);
        let installed_after = after.map(|a| a.installed).unwrap_or(before.installed);
        let provisioned_after = after.map(|a| a.provisioned).unwrap_or(before.provisioned);

        let after_fn_set: std::collections::HashSet<String> = after
            .map(|a| {
                a.installed_full_names
                    .iter()
                    .map(|s| s.to_ascii_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let removed_instances = before
            .installed_full_names
            .iter()
            .filter(|s| !after_fn_set.contains(&s.to_ascii_lowercase()))
            .count();

        let after_pn_set: std::collections::HashSet<String> = after
            .map(|a| {
                a.provisioned_package_names
                    .iter()
                    .map(|s| s.to_ascii_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let deprovisioned_instances = if need_prov_clear {
            before
                .provisioned_package_names
                .iter()
                .filter(|s| !after_pn_set.contains(&s.to_ascii_lowercase()))
                .count()
        } else {
            0
        };

        let ps_err = ps_errors
            .get(&key)
            .filter(|v| !v.is_empty())
            .map(|v| v.join(" | "));

        let install_cleared = !installed_after;
        let prov_cleared = !need_prov_clear || !provisioned_after;
        let (status, error) = if install_cleared && prov_cleared {
            (AppxPackageStatus::Removed, None)
        } else if removed_instances > 0 || deprovisioned_instances > 0 {
            (
                AppxPackageStatus::PartiallyRemoved,
                ps_err.or_else(|| Some("Package still present after removal".to_string())),
            )
        } else {
            (
                AppxPackageStatus::Failed,
                ps_err.or_else(|| Some("Package still present after removal".to_string())),
            )
        };

        outcomes.push(AppxPackageOutcome {
            package_id: before.package_id.clone(),
            display_name: before.display_name.clone(),
            status,
            installed_before: before.installed,
            installed_after,
            provisioned_before: before.provisioned,
            provisioned_after,
            removed_instances,
            deprovisioned_instances,
            error,
        });
    }

    Ok(AppxRemovalReport {
        scope: request.scope,
        deprovision_requested: request.deprovision,
        deprovision_available,
        deprovision_error,
        outcomes,
    })
}

pub fn inspect_factory_apps() -> Result<AppxInventory, String> {
    inspect_appx_packages(CURATED_BLOATWARE, AppxScope::AllUsers, true)
}

pub fn factory_store_page(package_id: &str) -> Option<&'static str> {
    match package_id {
        "Microsoft.OutlookForWindows" => Some("https://apps.microsoft.com/detail/9nrx63209r7b"),
        "Microsoft.Todos" => Some("https://apps.microsoft.com/detail/9nblggh5r558"),
        "Clipchamp.Clipchamp" => Some("https://apps.microsoft.com/detail/9p1j8s7ccwwt"),
        _ => None,
    }
}
