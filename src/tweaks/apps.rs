use crate::system::exec::run_powershell;
use crate::tweaks::debloat::CURATED_BLOATWARE;
use serde::Deserialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY, KEY_WRITE,
};
use winreg::RegKey;

const UNINSTALL_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
const JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO: u32 = 4;
const MAX_UNINSTALL_WAIT: Duration = Duration::from_secs(30 * 60);
const CAUTION_PATTERNS: &[&str] = &[
    "visual c++",
    "redistributable",
    ".net",
    "runtime",
    "driver",
    "nvidia",
    "realtek",
    "radeon",
    "amd software",
    "chipset",
    "intel(r)",
    "intel®",
    "directx",
];
const PROTECTED_STORE_APPS: &[&str] = &["Microsoft.WindowsStore"];
const HIDDEN_STORE_PREFIXES: &[&str] = &["Microsoft.MicrosoftEdge"];
const CAUTION_STORE_PREFIXES: &[&str] = &[
    "Microsoft.LanguageExperiencePack",
    "Microsoft.Ink.Handwriting",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.Winget.Source",
    "Microsoft.StorePurchaseApp",
    "Microsoft.XboxIdentityProvider",
    "MicrosoftCorporationII.WinAppRuntime",
    "MicrosoftCorporationII.WindowsAppRuntime",
    "Microsoft.WinAppRuntime.DDLM",
    "Microsoft.WindowsAppRuntime",
    "Microsoft.WidgetsPlatformRuntime",
];
const STORE_ERROR_MARKER: &str = "OVERLOAD_APPX_ERROR=";
const STORE_STILL_MARKER: &str = "OVERLOAD_APPX_STILL";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UninstallError {
    Locked,
    UninstallerMissing,
    StartFailed(String),
    StoreRefused(Option<String>),
    StillInstalled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegScope {
    Machine64,
    Machine32,
    User,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remover {
    Command {
        scope: RegScope,
        subkey: String,
        command: String,
    },
    Msi {
        scope: RegScope,
        subkey: String,
        product_code: String,
    },
    Store {
        full_name: String,
    },
    Edge {
        scope: RegScope,
    },
    Locked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconSource {
    Resource { path: PathBuf, index: i32 },
    Image { path: PathBuf, plate: Option<[u8; 3]> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub size_kb: u64,
    pub caution: bool,
    pub bloat: bool,
    pub remover: Remover,
    pub icon: Option<IconSource>,
}

impl InstalledApp {
    pub fn is_store(&self) -> bool {
        self.id.starts_with("store:")
    }

    pub fn can_uninstall(&self) -> bool {
        self.remover != Remover::Locked
    }

    pub fn is_factory_utility(&self) -> bool {
        let publisher = self.publisher.trim().to_ascii_lowercase();
        ["dell", "hp inc", "hp development", "hewlett-packard", "lenovo", "asustek",
            "acer", "micro-star", "samsung electronics", "mcafee", "nortonlifelock"]
            .iter()
            .any(|name| {
                publisher.strip_prefix(name).is_some_and(|suffix| {
                    suffix.is_empty() || suffix.starts_with([' ', ',', '.'])
                })
            })
    }
}

#[derive(Debug, Deserialize)]
struct StoreRow {
    n: String,
    p: Option<String>,
    f: String,
    i: String,
    l: Option<String>,
    b: Option<String>,
}

fn open_uninstall_root(scope: RegScope) -> Option<RegKey> {
    match scope {
        RegScope::Machine64 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(UNINSTALL_KEY, KEY_READ | KEY_WOW64_64KEY)
            .ok(),
        RegScope::Machine32 => RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(UNINSTALL_KEY, KEY_READ | KEY_WOW64_32KEY)
            .ok(),
        RegScope::User => RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(UNINSTALL_KEY, KEY_READ)
            .ok(),
    }
}

fn uninstall_entry_exists(scope: RegScope, subkey: &str) -> bool {
    open_uninstall_root(scope)
        .map(|root| root.open_subkey_with_flags(subkey, KEY_READ).is_ok())
        .unwrap_or(false)
}

fn read_text(key: &RegKey, name: &str) -> String {
    key.get_value::<String, _>(name)
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}

fn read_flag(key: &RegKey, name: &str) -> bool {
    key.get_value::<u32, _>(name).map(|v| v == 1).unwrap_or(false)
}

fn is_guid(text: &str) -> bool {
    let t = text.trim();
    t.len() == 38
        && t.starts_with('{')
        && t.ends_with('}')
        && t[1..37]
            .chars()
            .enumerate()
            .all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == '-' } else { c.is_ascii_hexdigit() })
}

fn is_caution(name: &str) -> bool {
    let lower = name.to_lowercase();
    CAUTION_PATTERNS.iter().any(|p| lower.contains(p))
}

fn starts_with_any(text: &str, prefixes: &[&str]) -> bool {
    let lower = text.to_lowercase();
    prefixes.iter().any(|p| lower.starts_with(&p.to_lowercase()))
}

fn parse_display_icon(raw: &str) -> Option<IconSource> {
    let text = expand_env(raw.trim()).replace('"', "");
    let (file, index) = match text.rsplit_once(',') {
        Some((head, tail)) => match tail.trim().parse::<i32>() {
            Ok(index) => (head, index),
            Err(_) => (text.as_str(), 0),
        },
        None => (text.as_str(), 0),
    };
    let file = file.trim();
    if file.is_empty() {
        return None;
    }
    let path = PathBuf::from(file);
    let is_png = path
        .extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("png"))
        .unwrap_or(false);
    Some(if is_png {
        IconSource::Image { path, plate: None }
    } else {
        IconSource::Resource { path, index }
    })
}

fn packed_product_code(guid: &str) -> Option<String> {
    let hex: Vec<char> = guid
        .trim()
        .trim_matches(|c| c == '{' || c == '}')
        .chars()
        .filter(|c| *c != '-')
        .collect();
    if hex.len() != 32 {
        return None;
    }
    let mut out = String::with_capacity(32);
    out.extend(hex[0..8].iter().rev());
    out.extend(hex[8..12].iter().rev());
    out.extend(hex[12..16].iter().rev());
    for pair in hex[16..32].chunks(2) {
        out.push(pair[1]);
        out.push(pair[0]);
    }
    Some(out.to_uppercase())
}

fn msi_product_icon(product_code: &str) -> Option<IconSource> {
    let packed = packed_product_code(product_code)?;
    [
        (HKEY_LOCAL_MACHINE, format!("SOFTWARE\\Classes\\Installer\\Products\\{}", packed)),
        (HKEY_CURRENT_USER, format!("SOFTWARE\\Microsoft\\Installer\\Products\\{}", packed)),
    ]
    .iter()
    .find_map(|(hive, path)| {
        let key = RegKey::predef(*hive).open_subkey_with_flags(path, KEY_READ).ok()?;
        parse_display_icon(&read_text(&key, "ProductIcon"))
    })
}

fn scan_desktop_apps(out: &mut Vec<InstalledApp>, seen: &mut HashSet<String>) {
    for scope in [RegScope::Machine64, RegScope::Machine32, RegScope::User] {
        let Some(root) = open_uninstall_root(scope) else {
            continue;
        };
        for subkey in root.enum_keys().flatten() {
            let Ok(key) = root.open_subkey_with_flags(&subkey, KEY_READ) else {
                continue;
            };
            let name = read_text(&key, "DisplayName");
            if name.is_empty()
                || read_flag(&key, "SystemComponent")
                || !read_text(&key, "ParentKeyName").is_empty()
                || !read_text(&key, "ReleaseType").is_empty()
            {
                continue;
            }
            let uninstall = read_text(&key, "UninstallString");
            let quiet = read_text(&key, "QuietUninstallString");
            let msi = read_flag(&key, "WindowsInstaller") && is_guid(&subkey);
            if uninstall.is_empty() && quiet.is_empty() && !msi {
                continue;
            }
            let version = read_text(&key, "DisplayVersion");
            let dedup = format!("{}|{}", name.to_lowercase(), version.to_lowercase());
            if !seen.insert(dedup) {
                continue;
            }

            let lower_key = subkey.to_lowercase();
            let lower_name = name.to_lowercase();
            let is_edge = lower_key == "microsoft edge";
            let is_webview = lower_key == "microsoft edgewebview" || lower_name.contains("webview2");
            let remover = if is_edge {
                Remover::Edge { scope }
            } else if is_webview || read_flag(&key, "NoRemove") {
                Remover::Locked
            } else if msi {
                Remover::Msi {
                    scope,
                    subkey: subkey.clone(),
                    product_code: subkey.trim().to_string(),
                }
            } else {
                Remover::Command {
                    scope,
                    subkey: subkey.clone(),
                    command: if uninstall.is_empty() { quiet } else { uninstall },
                }
            };

            out.push(InstalledApp {
                id: format!("{:?}:{}", scope, subkey),
                caution: is_caution(&name) || is_webview,
                publisher: read_text(&key, "Publisher"),
                size_kb: key.get_value::<u32, _>("EstimatedSize").map(u64::from).unwrap_or(0),
                bloat: false,
                remover,
                icon: parse_display_icon(&read_text(&key, "DisplayIcon"))
                    .or_else(|| if msi { msi_product_icon(&subkey) } else { None }),
                name,
            });
        }
    }
}

fn scan_store_apps(out: &mut Vec<InstalledApp>) {
    let script = "$ErrorActionPreference = 'SilentlyContinue'; [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; $meta = @{}; Get-AppxPackage | ForEach-Object { $meta[$_.PackageFullName] = $_ }; [void][Windows.Management.Deployment.PackageManager, Windows.Management.Deployment, ContentType = WindowsRuntime]; $pm = New-Object Windows.Management.Deployment.PackageManager; $rows = foreach ($p in $pm.FindPackagesForUserWithPackageTypes('', [Windows.Management.Deployment.PackageTypes]::Main)) { $m = $meta[$p.Id.FullName]; if (-not $m -or $m.NonRemovable -or $m.IsFramework -or $m.SignatureKind -eq 'System') { continue }; $d = $null; try { $d = $p.DisplayName } catch {}; if ([string]::IsNullOrWhiteSpace($d) -or $d -like 'ms-resource:*') { $d = $p.Id.Name }; $pub = ''; try { $pub = [string]$p.PublisherDisplayName } catch {}; if ($pub -like 'ms-resource:*') { $pub = '' }; $logo = ''; $bg = ''; try { $loc = $p.InstalledLocation.Path; $mx = [xml](Get-Content -LiteralPath (Join-Path $loc 'AppxManifest.xml') -Raw); $ve = @($mx.Package.Applications.Application)[0].VisualElements; $rel = $ve.Square44x44Logo; if (-not $rel) { $rel = $mx.Package.Properties.Logo }; if ($rel) { $logo = Join-Path $loc $rel }; $bg = [string]$ve.BackgroundColor } catch {}; [pscustomobject]@{ n = [string]$d; p = $pub; f = [string]$p.Id.FullName; i = [string]$p.Id.Name; l = [string]$logo; b = $bg } }; ConvertTo-Json -InputObject @($rows) -Compress";
    let Ok(res) = run_powershell(script) else {
        return;
    };
    let json = res.stdout.trim_start_matches('\u{feff}').trim();
    let Ok(rows) = serde_json::from_str::<Vec<StoreRow>>(json) else {
        return;
    };
    for row in rows {
        let name = row.n.trim().to_string();
        let package = row.i.trim();
        if name.is_empty() || row.f.trim().is_empty() || starts_with_any(package, HIDDEN_STORE_PREFIXES) {
            continue;
        }
        let protected = PROTECTED_STORE_APPS
            .iter()
            .any(|p| p.eq_ignore_ascii_case(package));
        out.push(InstalledApp {
            id: format!("store:{}", row.f.trim()),
            caution: is_caution(&name) || starts_with_any(package, CAUTION_STORE_PREFIXES),
            publisher: row.p.unwrap_or_default().trim().to_string(),
            size_kb: 0,
            bloat: CURATED_BLOATWARE
                .iter()
                .any(|b| b.eq_ignore_ascii_case(package)),
            remover: if protected {
                Remover::Locked
            } else {
                Remover::Store {
                    full_name: row.f.trim().to_string(),
                }
            },
            icon: row
                .l
                .as_deref()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| IconSource::Image {
                    path: PathBuf::from(l),
                    plate: row.b.as_deref().and_then(parse_hex_color),
                }),
            name,
        });
    }
}

pub fn scan_installed_apps() -> Vec<InstalledApp> {
    let mut list = Vec::new();
    let mut seen = HashSet::new();
    scan_desktop_apps(&mut list, &mut seen);
    scan_store_apps(&mut list);
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

fn expand_env(text: &str) -> String {
    use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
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

fn system32_path(file: &str) -> PathBuf {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    PathBuf::from(root).join("System32").join(file)
}

fn resolve_program(candidate: &str) -> Option<PathBuf> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = Path::new(trimmed);
    if path.is_file() {
        return Some(path.to_path_buf());
    }
    if !trimmed.contains('\\') && !trimmed.contains('/') {
        let in_system = system32_path(trimmed);
        if in_system.is_file() {
            return Some(in_system);
        }
    }
    None
}

fn split_command(raw: &str) -> Option<(PathBuf, String)> {
    let text = expand_env(raw.trim());
    if let Some(rest) = text.strip_prefix('"') {
        let close = rest.find('"')?;
        let program = resolve_program(&rest[..close])?;
        return Some((program, rest[close + 1..].trim().to_string()));
    }
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(pos) = lower[from..].find(".exe") {
        let end = from + pos + 4;
        let boundary = text[end..]
            .chars()
            .next()
            .map(|c| c.is_whitespace() || c == '"')
            .unwrap_or(true);
        if boundary {
            if let Some(program) = resolve_program(&text[..end]) {
                return Some((program, text[end..].trim().to_string()));
            }
        }
        from = end;
    }
    None
}

fn msi_command(product_code: &str) -> (PathBuf, String) {
    (system32_path("msiexec.exe"), format!("/x {}", product_code))
}

fn wide_z(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn run_and_wait(program: &Path, args: &str, still_installed: &dyn Fn() -> bool) -> Result<(), UninstallError> {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectAssociateCompletionPortInformation,
        SetInformationJobObject, JOBOBJECT_ASSOCIATE_COMPLETION_PORT,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, ResumeThread, WaitForSingleObject, CREATE_SUSPENDED, PROCESS_INFORMATION,
        STARTUPINFOW,
    };
    use windows_sys::Win32::System::IO::{CreateIoCompletionPort, GetQueuedCompletionStatus, OVERLAPPED};

    let program_text = program.to_string_lossy().to_string();
    let app_name = wide_z(&program_text);
    let mut command_line = wide_z(&if args.is_empty() {
        format!("\"{}\"", program_text)
    } else {
        format!("\"{}\" {}", program_text, args)
    });

    let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
    startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

    let created = unsafe {
        CreateProcessW(
            app_name.as_ptr(),
            command_line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_SUSPENDED,
            std::ptr::null(),
            std::ptr::null(),
            &startup,
            &mut info,
        )
    };
    if created == 0 {
        return Err(UninstallError::StartFailed(std::io::Error::last_os_error().to_string()));
    }

    let job: HANDLE = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    let port: HANDLE = if job.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, std::ptr::null_mut(), 0, 1) }
    };
    let mut tracked = false;
    if !job.is_null() && !port.is_null() {
        let link = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
            CompletionKey: job,
            CompletionPort: port,
        };
        let linked = unsafe {
            SetInformationJobObject(
                job,
                JobObjectAssociateCompletionPortInformation,
                &link as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_ASSOCIATE_COMPLETION_PORT>() as u32,
            )
        };
        tracked = linked != 0 && unsafe { AssignProcessToJobObject(job, info.hProcess) } != 0;
    }
    unsafe {
        ResumeThread(info.hThread);
        CloseHandle(info.hThread);
    }

    let started = Instant::now();
    loop {
        if started.elapsed() > MAX_UNINSTALL_WAIT || !still_installed() {
            break;
        }
        if tracked {
            let mut message: u32 = 0;
            let mut key: usize = 0;
            let mut overlapped: *mut OVERLAPPED = std::ptr::null_mut();
            let got = unsafe { GetQueuedCompletionStatus(port, &mut message, &mut key, &mut overlapped, 500) };
            if got != 0 && key == job as usize && message == JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO {
                break;
            }
        } else if unsafe { WaitForSingleObject(info.hProcess, 500) } == WAIT_OBJECT_0 {
            break;
        }
    }

    unsafe {
        CloseHandle(info.hProcess);
        if !port.is_null() {
            CloseHandle(port);
        }
        if !job.is_null() {
            CloseHandle(job);
        }
    }
    Ok(())
}

fn ps_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn uninstall_store(full_name: &str) -> Result<(), UninstallError> {
    let (name, _) = full_name.split_once('_').ok_or(UninstallError::UninstallerMissing)?;
    let (_, publisher) = full_name.rsplit_once('_').ok_or(UninstallError::UninstallerMissing)?;
    let family = ps_quote(&format!("{name}_{publisher}"));
    let package = ps_quote(full_name);
    let script = format!(
        "$ErrorActionPreference = 'Stop'; [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; try {{ Remove-AppxPackage -Package {package} }} catch {{ $m = [regex]::Match([string]$_.Exception.Message, '0x[0-9A-Fa-f]{{8}}'); if ($m.Success) {{ $c = $m.Value }} else {{ $c = '0x{{0:X8}}' -f $_.Exception.HResult }}; Write-Output ('{STORE_ERROR_MARKER}' + $c); exit 1 }}; if (Get-AppxPackage | Where-Object PackageFamilyName -eq {family}) {{ Write-Output '{STORE_STILL_MARKER}'; exit 1 }}"
    );
    let out = run_powershell(&script).map_err(UninstallError::StartFailed)?;
    if out.success {
        return Ok(());
    }
    if out.stdout.lines().any(|line| line.trim() == STORE_STILL_MARKER) {
        return Err(UninstallError::StillInstalled);
    }
    let code = out
        .stdout
        .lines()
        .find_map(|line| line.trim().strip_prefix(STORE_ERROR_MARKER))
        .map(|code| code.trim().to_ascii_uppercase().replacen("0X", "0x", 1))
        .filter(|code| code.len() == 10);
    Err(UninstallError::StoreRefused(code))
}

pub fn uninstall_app(app: &InstalledApp) -> Result<(), UninstallError> {
    match &app.remover {
        Remover::Store { full_name } => uninstall_store(full_name),
        Remover::Msi {
            scope,
            subkey,
            product_code,
        } => {
            let (program, args) = msi_command(product_code);
            let (scope, subkey) = (*scope, subkey.clone());
            run_and_wait(&program, &args, &move || uninstall_entry_exists(scope, &subkey))
        }
        Remover::Command {
            scope,
            subkey,
            command,
        } => {
            let (program, args) = split_command(command).ok_or(UninstallError::UninstallerMissing)?;
            let is_msiexec = program
                .file_name()
                .map(|f| f.to_string_lossy().eq_ignore_ascii_case("msiexec.exe"))
                .unwrap_or(false);
            let args = if is_msiexec && (args.starts_with("/I") || args.starts_with("/i")) {
                format!("/X{}", &args[2..])
            } else {
                args
            };
            let (scope, subkey) = (*scope, subkey.clone());
            run_and_wait(&program, &args, &move || uninstall_entry_exists(scope, &subkey))
        }
        Remover::Edge { scope } => uninstall_edge(*scope),
        Remover::Locked => Err(UninstallError::Locked),
    }
}

fn edge_stub_dir() -> PathBuf {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    PathBuf::from(root)
        .join("SystemApps")
        .join("Microsoft.MicrosoftEdge_8wekyb3d8bbwe")
}

fn cleanup_edge_leftovers() {
    let mut shortcuts: Vec<PathBuf> = Vec::new();
    if let Ok(data) = std::env::var("ProgramData") {
        shortcuts.push(PathBuf::from(data).join("Microsoft\\Windows\\Start Menu\\Programs\\Microsoft Edge.lnk"));
    }
    if let Ok(public) = std::env::var("PUBLIC") {
        shortcuts.push(PathBuf::from(public).join("Desktop\\Microsoft Edge.lnk"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        shortcuts.push(PathBuf::from(profile).join("Desktop\\Microsoft Edge.lnk"));
    }
    if let Ok(roaming) = std::env::var("APPDATA") {
        let quick = PathBuf::from(roaming).join("Microsoft\\Internet Explorer\\Quick Launch");
        shortcuts.push(quick.join("Microsoft Edge.lnk"));
        shortcuts.push(quick.join("User Pinned\\TaskBar\\Microsoft Edge.lnk"));
        shortcuts.push(quick.join("User Pinned\\TaskBar\\Tombstones\\Microsoft Edge.lnk"));
    }
    for path in shortcuts {
        if path.is_file() {
            let _ = std::fs::remove_file(&path);
        }
    }
    for sub in [
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
    ] {
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(sub, KEY_READ | KEY_WRITE) {
            let names: Vec<String> = key
                .enum_values()
                .flatten()
                .map(|(name, _)| name)
                .filter(|name| name.starts_with("MicrosoftEdgeAutoLaunch"))
                .collect();
            for name in names {
                let _ = key.delete_value(&name);
            }
        }
    }
}

fn uninstall_edge(scope: RegScope) -> Result<(), UninstallError> {
    let command = open_uninstall_root(scope)
        .and_then(|root| root.open_subkey_with_flags("Microsoft Edge", KEY_READ).ok())
        .map(|key| read_text(&key, "UninstallString"))
        .filter(|cmd| !cmd.is_empty())
        .ok_or(UninstallError::UninstallerMissing)?;
    let (program, args) = split_command(&command).ok_or(UninstallError::UninstallerMissing)?;
    let args = if args.contains("--force-uninstall") {
        args
    } else {
        format!("{} --force-uninstall", args)
    };

    for process in ["msedge.exe", "MicrosoftEdgeUpdate.exe"] {
        let _ = crate::system::exec::run_hidden("taskkill.exe", &["/f", "/im", process]);
    }

    let dev_flags = KEY_READ | KEY_WRITE | KEY_WOW64_32KEY;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let dev_existed = hklm
        .open_subkey_with_flags("SOFTWARE\\Microsoft\\EdgeUpdateDev", dev_flags)
        .map(|key| key.get_raw_value("AllowUninstall").is_ok())
        .unwrap_or(false);
    if !dev_existed {
        if let Ok((key, _)) = hklm.create_subkey_with_flags("SOFTWARE\\Microsoft\\EdgeUpdateDev", dev_flags) {
            let _ = key.set_value("AllowUninstall", &"");
        }
    }

    let stub_dir = edge_stub_dir();
    let stub_file = stub_dir.join("MicrosoftEdge.exe");
    let stub_dir_created = !stub_dir.exists() && std::fs::create_dir_all(&stub_dir).is_ok();
    let stub_file_created = !stub_file.exists() && std::fs::write(&stub_file, b"").is_ok();

    let result = run_and_wait(&program, &args, &|| uninstall_entry_exists(scope, "Microsoft Edge"));

    if stub_file_created {
        let _ = std::fs::remove_file(&stub_file);
    }
    if stub_dir_created {
        let _ = std::fs::remove_dir(&stub_dir);
    }
    if !dev_existed {
        if let Ok(key) = hklm.open_subkey_with_flags("SOFTWARE\\Microsoft\\EdgeUpdateDev", dev_flags) {
            let _ = key.delete_value("AllowUninstall");
        }
    }
    if result.is_ok() && !uninstall_entry_exists(scope, "Microsoft Edge") {
        cleanup_edge_leftovers();
    }
    result
}

pub fn is_still_installed(app: &InstalledApp, fresh: &[InstalledApp]) -> bool {
    fresh.iter().any(|a| a.id == app.id)
}

const MAX_ICON_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_ICON_DIMENSION: u32 = 1024;
const DARK_PLATE: [u8; 3] = [0x5A, 0x5A, 0x5A];
const LIGHT_PLATE: [u8; 3] = [0xE6, 0xE6, 0xE6];

pub fn load_app_icon(source: &IconSource, px: u32) -> Option<image::RgbaImage> {
    let px = px.clamp(16, 256);
    match source {
        IconSource::Resource { path, index } => extract_resource_icon(path, *index, px),
        IconSource::Image { path, plate } => {
            load_png_icon(&resolve_package_asset(path, px)?, px, *plate)
        }
    }
}

fn parse_hex_color(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn glyph_tone(img: &image::RgbaImage) -> Option<bool> {
    let total = img.width() * img.height();
    let (mut opaque, mut light, mut dark) = (0u32, 0u32, 0u32);
    for p in img.pixels() {
        let [r, g, b, a] = p.0;
        if a < 128 {
            continue;
        }
        opaque += 1;
        let lo = r.min(g).min(b);
        let hi = r.max(g).max(b);
        if hi - lo > 24 {
            continue;
        }
        if lo >= 220 {
            light += 1;
        } else if hi <= 60 {
            dark += 1;
        }
    }
    if opaque == 0 {
        None
    } else if light * 10 >= opaque * 9 {
        Some(true)
    } else if dark * 10 >= opaque * 9 && opaque * 5 < total * 3 {
        Some(false)
    } else {
        None
    }
}

fn plated_icon(glyph: image::RgbaImage, px: u32, plate: [u8; 3]) -> Option<image::RgbaImage> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for (x, y, p) in glyph.enumerate_pixels() {
        if p.0[3] > 8 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x0 > x1 || y0 > y1 {
        return None;
    }
    let glyph = image::imageops::crop_imm(&glyph, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let inner = ((px as f32 * 0.6).round() as u32).max(8);
    let glyph = fit_icon(glyph, inner)?;
    let mut canvas = image::RgbaImage::new(px, px);
    let half = px as f32 * 0.5;
    let radius = px as f32 * 0.22;
    for (x, y, out) in canvas.enumerate_pixels_mut() {
        let qx = ((x as f32 + 0.5) - half).abs() - (half - radius);
        let qy = ((y as f32 + 0.5) - half).abs() - (half - radius);
        let distance = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - radius;
        let cover = (0.5 - distance).clamp(0.0, 1.0);
        out.0 = [
            (plate[0] as f32 * cover).round() as u8,
            (plate[1] as f32 * cover).round() as u8,
            (plate[2] as f32 * cover).round() as u8,
            (255.0 * cover).round() as u8,
        ];
    }
    let offset = (px - inner) / 2;
    for (x, y, src) in glyph.enumerate_pixels() {
        let dst = canvas.get_pixel_mut(x + offset, y + offset);
        let inverse = 255 - src.0[3] as u16;
        for i in 0..4 {
            dst.0[i] = (src.0[i] as u16 + (dst.0[i] as u16 * inverse + 127) / 255).min(255) as u8;
        }
    }
    Some(canvas)
}

fn asset_rank(qualifiers: &str, px: u32) -> Option<(u8, u32)> {
    let mut target: Option<u32> = None;
    let mut scale: Option<u32> = None;
    let mut unplated = false;
    for q in qualifiers.split('_') {
        if let Some(v) = q.strip_prefix("targetsize-") {
            target = Some(v.parse().ok()?);
        } else if let Some(v) = q.strip_prefix("scale-") {
            scale = Some(v.parse().ok()?);
        } else if q == "altform-unplated" {
            unplated = true;
        } else if q != "contrast-standard" {
            return None;
        }
    }
    let fit = |size: u32, wanted: u32| {
        if size >= wanted {
            size - wanted
        } else {
            10_000 + wanted - size
        }
    };
    match (target, scale) {
        (Some(t), None) => Some((if unplated { 0 } else { 2 }, fit(t, px))),
        (None, Some(s)) => Some((1, fit(s, 200))),
        _ => None,
    }
}

fn resolve_package_asset(base: &Path, px: u32) -> Option<PathBuf> {
    let dir = base.parent()?;
    let stem = base.file_stem()?.to_string_lossy().to_lowercase();
    let ext = base.extension()?.to_string_lossy().to_lowercase();
    let prefix = format!("{}.", stem);
    let suffix = format!(".{}", ext);
    let mut best: Option<((u8, u32), PathBuf)> = None;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let Some(qualifiers) = name
                .strip_prefix(&prefix)
                .and_then(|rest| rest.strip_suffix(&suffix))
            else {
                continue;
            };
            let Some(rank) = asset_rank(qualifiers, px) else {
                continue;
            };
            if best.as_ref().map(|(r, _)| rank < *r).unwrap_or(true) {
                best = Some((rank, entry.path()));
            }
        }
    }
    match best {
        Some((_, path)) => Some(path),
        None if base.is_file() => Some(base.to_path_buf()),
        None => None,
    }
}

fn load_png_icon(path: &Path, px: u32, plate: Option<[u8; 3]>) -> Option<image::RgbaImage> {
    if std::fs::metadata(path).ok()?.len() > MAX_ICON_FILE_BYTES {
        return None;
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_ICON_DIMENSION);
    limits.max_image_height = Some(MAX_ICON_DIMENSION);
    limits.max_alloc = Some(MAX_ICON_FILE_BYTES * 4);
    let mut reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    reader.limits(limits);
    let decoded = reader.decode().ok()?.to_rgba8();
    match glyph_tone(&decoded) {
        Some(true) => {
            let color = plate
                .filter(|c| c.iter().any(|&v| v < 200))
                .unwrap_or(DARK_PLATE);
            plated_icon(decoded, px, color)
        }
        Some(false) => plated_icon(decoded, px, LIGHT_PLATE),
        None => fit_icon(decoded, px),
    }
}

pub(super) fn fit_icon(mut img: image::RgbaImage, px: u32) -> Option<image::RgbaImage> {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    for p in img.chunks_exact_mut(4) {
        let a = p[3] as u16;
        for c in p.iter_mut().take(3) {
            *c = ((*c as u16 * a + 127) / 255) as u8;
        }
    }
    let scale = px as f32 / w.max(h) as f32;
    let tw = ((w as f32 * scale).round() as u32).clamp(1, px);
    let th = ((h as f32 * scale).round() as u32).clamp(1, px);
    let resized = if (tw, th) == (w, h) {
        img
    } else {
        image::imageops::resize(&img, tw, th, image::imageops::FilterType::Lanczos3)
    };
    let mut canvas = image::RgbaImage::new(px, px);
    image::imageops::replace(
        &mut canvas,
        &resized,
        i64::from((px - tw) / 2),
        i64::from((px - th) / 2),
    );
    for p in canvas.chunks_exact_mut(4) {
        let a = p[3];
        p[0] = p[0].min(a);
        p[1] = p[1].min(a);
        p[2] = p[2].min(a);
    }
    Some(canvas)
}

fn extract_resource_icon(path: &Path, index: i32, px: u32) -> Option<image::RgbaImage> {
    use windows_sys::Win32::UI::Shell::SHDefExtractIconW;
    use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

    if !path.is_file() {
        return None;
    }
    let wide = wide_z(&path.to_string_lossy());
    let mut icon: HICON = std::ptr::null_mut();
    let hr = unsafe {
        SHDefExtractIconW(wide.as_ptr(), index, 0, &mut icon, std::ptr::null_mut(), px & 0xFFFF)
    };
    if hr < 0 || icon.is_null() {
        return None;
    }
    take_icon_image(icon, px)
}

pub(super) fn take_icon_image(
    icon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
    px: u32,
) -> Option<image::RgbaImage> {
    use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

    let pixels = hicon_to_rgba(icon);
    unsafe {
        DestroyIcon(icon);
    }
    fit_icon(pixels?, px)
}

fn hicon_to_rgba(icon: windows_sys::Win32::UI::WindowsAndMessaging::HICON) -> Option<image::RgbaImage> {
    use windows_sys::Win32::Graphics::Gdi::DeleteObject;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};

    let mut info: ICONINFO = unsafe { std::mem::zeroed() };
    if unsafe { GetIconInfo(icon, &mut info) } == 0 {
        return None;
    }
    let pixels = icon_info_pixels(&info);
    unsafe {
        if !info.hbmColor.is_null() {
            DeleteObject(info.hbmColor);
        }
        if !info.hbmMask.is_null() {
            DeleteObject(info.hbmMask);
        }
    }
    pixels
}

fn icon_info_pixels(info: &windows_sys::Win32::UI::WindowsAndMessaging::ICONINFO) -> Option<image::RgbaImage> {
    use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, GetObjectW, BITMAP};

    if info.hbmColor.is_null() {
        return None;
    }
    let mut bm: BITMAP = unsafe { std::mem::zeroed() };
    let got = unsafe {
        GetObjectW(
            info.hbmColor,
            std::mem::size_of::<BITMAP>() as i32,
            &mut bm as *mut BITMAP as *mut core::ffi::c_void,
        )
    };
    let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
    if got == 0 || w <= 0 || h <= 0 || w > 512 || h > 512 {
        return None;
    }
    let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
    if dc.is_null() {
        return None;
    }
    let color = read_bitmap_bgra(dc, info.hbmColor, w, h);
    let needs_mask = color
        .as_ref()
        .map(|c| c.chunks_exact(4).all(|p| p[3] == 0))
        .unwrap_or(false);
    let mask = if needs_mask && !info.hbmMask.is_null() {
        read_bitmap_bgra(dc, info.hbmMask, w, h)
    } else {
        None
    };
    unsafe {
        DeleteDC(dc);
    }
    let mut data = color?;
    if needs_mask {
        let mask = mask?;
        for (p, m) in data.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
            p[3] = if m[0] == 0 && m[1] == 0 && m[2] == 0 { 255 } else { 0 };
        }
    }
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    image::RgbaImage::from_raw(w as u32, h as u32, data)
}

fn read_bitmap_bgra(
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    w: i32,
    h: i32,
) -> Option<Vec<u8>> {
    use windows_sys::Win32::Graphics::Gdi::{
        GetDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };

    let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut data = vec![0u8; (w as usize) * (h as usize) * 4];
    let lines = unsafe {
        GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            data.as_mut_ptr() as *mut core::ffi::c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if lines == h {
        Some(data)
    } else {
        None
    }
}
