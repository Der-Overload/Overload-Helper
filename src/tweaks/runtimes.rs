use crate::system::exec::{read_dword, run_command, run_process, Hive};
use crate::system::http::{self, HttpError};
use crate::tweaks::drivers::{
    native_arch, parse_version, system_tool, tool_failure, Failure, TaskState,
};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

const WINGET_API: &str = "https://api.github.com/repos/microsoft/winget-pkgs/contents/manifests/";
const WINGET_RAW: &str =
    "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/";
const DOTNET_INDEX: &str =
    "https://builds.dotnet.microsoft.com/dotnet/release-metadata/releases-index.json";
const VC_RUNTIME_FILES: &[&str] = &["vcruntime140.dll", "msvcp140.dll"];
const PHYSX_KEY: &str = "{B2FE1952-0186-46C3-BAEC-A80AA35AC5B8}_Display.PhysX";
const XNA_KEY: &str = "SOFTWARE\\WOW6432Node\\Microsoft\\XNA\\Framework\\v4.0";
const DIRECTX_URL: &str = "https://download.microsoft.com/download/8/4/A/84A35BF1-DAFE-4AE8-82AF-AD2AE20B6B14/directx_Jun2010_redist.exe";
const XNA_URL: &str = "https://download.microsoft.com/download/A/C/2/AC2C903B-E6E8-42C2-9FD7-BEBAC362A930/xnafx40_redist.msi";
const OPENAL_URL: &str = "https://www.openal.org/downloads/oalinst.zip";
const DIRECTX_FILES: &[&str] = &[
    "d3dx9_43.dll",
    "d3dx10_43.dll",
    "d3dx11_43.dll",
    "D3DCompiler_43.dll",
    "XAudio2_7.dll",
    "xinput1_3.dll",
    "XAPOFX1_5.dll",
];
const INSTALL_TIMEOUT: Duration = Duration::from_secs(1200);
const ICON_VC: &[u8] = include_bytes!("../../assets/component-vc.png");
const ICON_DIRECTX: &[u8] = include_bytes!("../../assets/component-directx.png");
const ICON_DOTNET: &[u8] = include_bytes!("../../assets/component-dotnet.png");
const ICON_XNA: &[u8] = include_bytes!("../../assets/component-xna.png");
const ICON_OPENAL: &[u8] = include_bytes!("../../assets/component-openal.png");
const ICON_PHYSX: &[u8] = include_bytes!("../../assets/component-physx.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentId {
    VcModern,
    VcLegacy,
    DirectX,
    DotNet,
    Xna,
    OpenAl,
    PhysX,
}

impl ComponentId {
    pub const ALL: [ComponentId; 7] = [
        ComponentId::VcModern,
        ComponentId::VcLegacy,
        ComponentId::DirectX,
        ComponentId::DotNet,
        ComponentId::Xna,
        ComponentId::OpenAl,
        ComponentId::PhysX,
    ];
}

pub fn component_icon(id: ComponentId, px: u32) -> Option<image::RgbaImage> {
    let bytes = match id {
        ComponentId::VcModern | ComponentId::VcLegacy => ICON_VC,
        ComponentId::DirectX => ICON_DIRECTX,
        ComponentId::DotNet => ICON_DOTNET,
        ComponentId::Xna => ICON_XNA,
        ComponentId::OpenAl => ICON_OPENAL,
        ComponentId::PhysX => ICON_PHYSX,
    };
    let decoded = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    super::apps::fit_icon(decoded.into_rgba8(), px)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentState {
    Ready,
    Unverified,
    Outdated,
    Missing,
    Partial { installed: usize, total: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentStatus {
    pub id: ComponentId,
    pub state: ComponentState,
    pub installed: String,
    pub latest: String,
}

impl ComponentStatus {
    pub fn needs_action(&self) -> bool {
        !matches!(
            self.state,
            ComponentState::Ready | ComponentState::Unverified
        )
    }
}

struct LegacyVc {
    year: &'static str,
    x64: bool,
    url: &'static str,
    args: &'static [&'static str],
}

const LEGACY_VC: &[LegacyVc] = &[
    LegacyVc { year: "2005", x64: true, url: "https://download.microsoft.com/download/8/B/4/8B42259F-5D70-43F4-AC2E-4B208FD8D66A/vcredist_x64.EXE", args: &["/q"] },
    LegacyVc { year: "2005", x64: false, url: "https://download.microsoft.com/download/8/B/4/8B42259F-5D70-43F4-AC2E-4B208FD8D66A/vcredist_x86.EXE", args: &["/q"] },
    LegacyVc { year: "2008", x64: true, url: "https://download.microsoft.com/download/5/D/8/5D8C65CB-C849-4025-8E95-C3966CAFD8AE/vcredist_x64.exe", args: &["/q"] },
    LegacyVc { year: "2008", x64: false, url: "https://download.microsoft.com/download/5/D/8/5D8C65CB-C849-4025-8E95-C3966CAFD8AE/vcredist_x86.exe", args: &["/q"] },
    LegacyVc { year: "2010", x64: true, url: "https://download.microsoft.com/download/1/6/5/165255E7-1014-4D0A-B094-B6A430A6BFFC/vcredist_x64.exe", args: &["/q", "/norestart"] },
    LegacyVc { year: "2010", x64: false, url: "https://download.microsoft.com/download/1/6/5/165255E7-1014-4D0A-B094-B6A430A6BFFC/vcredist_x86.exe", args: &["/q", "/norestart"] },
    LegacyVc { year: "2012", x64: true, url: "https://download.microsoft.com/download/1/6/B/16B06F60-3B20-4FF2-B699-5E9B7962F9AE/VSU_4/vcredist_x64.exe", args: &["/install", "/quiet", "/norestart"] },
    LegacyVc { year: "2012", x64: false, url: "https://download.microsoft.com/download/1/6/B/16B06F60-3B20-4FF2-B699-5E9B7962F9AE/VSU_4/vcredist_x86.exe", args: &["/install", "/quiet", "/norestart"] },
    LegacyVc { year: "2013", x64: true, url: "https://aka.ms/highdpimfc2013x64enu", args: &["/install", "/quiet", "/norestart"] },
    LegacyVc { year: "2013", x64: false, url: "https://aka.ms/highdpimfc2013x86enu", args: &["/install", "/quiet", "/norestart"] },
];

pub fn supported() -> bool {
    native_arch() == "amd64"
}

fn version_text(version: [u32; 4]) -> String {
    let base = format!("{}.{}.{}", version[0], version[1], version[2]);
    if version[3] == 0 {
        base
    } else {
        format!("{base}.{}", version[3])
    }
}

fn file_version(path: &Path) -> Option<[u32; 4]> {
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
    };
    let name: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut handle = 0u32;
    let size = unsafe { GetFileVersionInfoSizeW(name.as_ptr(), &mut handle) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0u8; size as usize];
    if unsafe { GetFileVersionInfoW(name.as_ptr(), 0, size, block.as_mut_ptr().cast()) } == 0 {
        return None;
    }
    let root = [u16::from(b'\\'), 0];
    let mut info = std::ptr::null_mut();
    let mut length = 0u32;
    if unsafe { VerQueryValueW(block.as_ptr().cast(), root.as_ptr(), &mut info, &mut length) } == 0
        || info.is_null()
        || (length as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
    {
        return None;
    }
    let fixed = unsafe { std::ptr::read_unaligned(info as *const VS_FIXEDFILEINFO) };
    (fixed.dwSignature == 0xFEEF_04BD).then_some([
        fixed.dwFileVersionMS >> 16,
        fixed.dwFileVersionMS & 0xffff,
        fixed.dwFileVersionLS >> 16,
        fixed.dwFileVersionLS & 0xffff,
    ])
}

fn vc_runtime_version(directory: &Path) -> Option<[u32; 4]> {
    VC_RUNTIME_FILES
        .iter()
        .map(|file| file_version(&directory.join(file)))
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .min()
}

fn winget_latest(path: &str) -> Result<([u32; 4], String), Failure> {
    const CACHE_TTL: Duration = Duration::from_secs(3600);
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, ([u32; 4], String))>>> =
        OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(found) = cache.lock().ok().and_then(|map| {
        map.get(path)
            .filter(|(stored, _)| stored.elapsed() < CACHE_TTL)
            .map(|(_, latest)| latest.clone())
    }) {
        return Ok(found);
    }
    let text = http::get_text(&format!("{}{}", WINGET_API, path)).map_err(|err| match err {
        HttpError::Status(403 | 429) => Failure::RateLimited,
        other => Failure::from(other),
    })?;
    let items: Vec<serde_json::Value> =
        serde_json::from_str(&text).map_err(|_| Failure::UnexpectedPage)?;
    let latest = items
        .iter()
        .filter(|item| item.get("type").and_then(|t| t.as_str()) == Some("dir"))
        .filter_map(|item| item.get("name").and_then(|n| n.as_str()))
        .filter_map(|name| parse_version(name).map(|version| (version, name.to_string())))
        .max_by_key(|(version, _)| *version)
        .ok_or(Failure::UnexpectedPage)?;
    if let Ok(mut map) = cache.lock() {
        map.insert(path.to_string(), (Instant::now(), latest.clone()));
    }
    Ok(latest)
}

fn vc_latest(arch: &str) -> Result<([u32; 4], String), Failure> {
    winget_latest(&format!("m/Microsoft/VCRedist/2015+/{arch}"))
}

fn vc_installer_url(arch: &str, version: &str) -> Result<String, Failure> {
    let text = http::get_text(&format!(
        "{WINGET_RAW}m/Microsoft/VCRedist/2015%2B/{arch}/{version}/Microsoft.VCRedist.2015%2B.{arch}.installer.yaml"
    ))?;
    manifest_installer_url(&text, arch).ok_or(Failure::PackageUnavailable)
}

fn manifest_installer_url(text: &str, arch: &str) -> Option<String> {
    let mut item_arch = String::new();
    let mut item_url = String::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("- ") {
            item_arch.clear();
            item_url.clear();
        }
        let line = trimmed.trim_start_matches('-').trim();
        let value = |prefix: &str| {
            line.strip_prefix(prefix)
                .map(|rest| rest.trim().trim_matches(|c| c == '\'' || c == '"').to_string())
        };
        if let Some(architecture) = value("Architecture:") {
            item_arch = architecture;
        } else if let Some(url) = value("InstallerUrl:") {
            item_url = url;
        }
        if item_arch.eq_ignore_ascii_case(arch) && item_url.starts_with("https://") {
            return Some(item_url);
        }
    }
    None
}

fn uninstall_entries() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    for path in [
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    ] {
        let Ok(key) = root.open_subkey(path) else {
            continue;
        };
        for name in key.enum_keys().flatten() {
            let Ok(sub) = key.open_subkey(&name) else {
                continue;
            };
            let display: String = sub.get_value("DisplayName").unwrap_or_default();
            let version: String = sub.get_value("DisplayVersion").unwrap_or_default();
            out.push((name, display, version));
        }
    }
    out
}

fn legacy_installed(item: &LegacyVc, entries: &[(String, String, String)]) -> bool {
    let arch = if item.x64 { "x64" } else { "x86" };
    let registry = |base: &str, leaf: &str| {
        [
            format!(
                "SOFTWARE\\Microsoft\\VisualStudio\\{}\\VC\\{}\\{}",
                base, leaf, arch
            ),
            format!(
                "SOFTWARE\\WOW6432Node\\Microsoft\\VisualStudio\\{}\\VC\\{}\\{}",
                base, leaf, arch
            ),
        ]
        .iter()
        .any(|path| read_dword(Hive::Hklm, path, "Installed") == Some(1))
    };
    match item.year {
        "2013" => registry("12.0", "Runtimes"),
        "2012" => registry("11.0", "Runtimes"),
        "2010" => registry("10.0", "VCRedist"),
        year => {
            let prefix = format!("microsoft visual c++ {} redistributable", year);
            entries.iter().any(|(_, display, _)| {
                let lower = display.to_ascii_lowercase();
                lower.starts_with(&prefix) && (lower.contains("x64") == item.x64)
            })
        }
    }
}

fn system_dirs() -> (PathBuf, PathBuf) {
    let root =
        PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string()));
    (root.join("System32"), root.join("SysWOW64"))
}

fn count_files(files: &[&str]) -> (usize, usize) {
    let (native, wow) = system_dirs();
    let present = files
        .iter()
        .map(|file| native.join(file).is_file() as usize + wow.join(file).is_file() as usize)
        .sum();
    (present, files.len() * 2)
}

fn files_state(present: usize, total: usize) -> ComponentState {
    if present == total {
        ComponentState::Ready
    } else if present == 0 {
        ComponentState::Missing
    } else {
        ComponentState::Partial {
            installed: present,
            total,
        }
    }
}

fn dotnet_installed(x64: bool) -> Vec<[u32; 4]> {
    let base = if x64 {
        std::env::var("ProgramW6432").or_else(|_| std::env::var("ProgramFiles"))
    } else {
        std::env::var("ProgramFiles(x86)")
    };
    let Ok(base) = base else {
        return Vec::new();
    };
    let dir = Path::new(&base)
        .join("dotnet")
        .join("shared")
        .join("Microsoft.WindowsDesktop.App");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .join("Microsoft.WindowsDesktop.App.deps.json")
                .is_file()
        })
        .filter_map(|entry| entry.file_name().to_str().and_then(parse_version))
        .collect()
}

#[derive(Debug, Clone)]
struct DotnetChannel {
    channel: [u32; 2],
    latest: [u32; 4],
    latest_text: String,
    lts: bool,
    releases_url: String,
}

fn dotnet_channels() -> Result<Vec<DotnetChannel>, Failure> {
    let text = http::get_text(DOTNET_INDEX)?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| Failure::UnexpectedPage)?;
    let list = json
        .get("releases-index")
        .and_then(|list| list.as_array())
        .ok_or(Failure::UnexpectedPage)?;
    let mut out = Vec::new();
    for item in list {
        let field = |key: &str| {
            item.get(key)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let phase = field("support-phase");
        if phase != "active" && phase != "maintenance" {
            continue;
        }
        let Some(channel) = parse_version(&field("channel-version")) else {
            continue;
        };
        let latest_text = field("latest-runtime");
        let Some(latest) = parse_version(&latest_text) else {
            continue;
        };
        out.push(DotnetChannel {
            channel: [channel[0], channel[1]],
            latest,
            latest_text,
            lts: field("release-type") == "lts",
            releases_url: field("releases.json"),
        });
    }
    if out.is_empty() {
        return Err(Failure::UnexpectedPage);
    }
    Ok(out)
}

fn dotnet_version(installed: &[[u32; 4]], channel: &DotnetChannel) -> Option<[u32; 4]> {
    installed
        .iter()
        .copied()
        .filter(|v| [v[0], v[1]] == channel.channel)
        .max()
}

fn detect_vc_modern() -> ComponentStatus {
    let (native, wow) = system_dirs();
    let x64 = vc_runtime_version(&native);
    let x86 = vc_runtime_version(&wow);
    let latest_x64 = vc_latest("x64").ok().map(|(version, _)| version);
    let latest_x86 = vc_latest("x86").ok().map(|(version, _)| version);
    let lowest = [x64, x86].iter().flatten().min().copied();
    let state = match (x64, x86) {
        (None, None) => ComponentState::Missing,
        (Some(_), None) | (None, Some(_)) => ComponentState::Partial {
            installed: 1,
            total: 2,
        },
        (Some(a), Some(b)) => match (latest_x64, latest_x86) {
            (Some(new_x64), Some(new_x86)) if a < new_x64 || b < new_x86 => {
                ComponentState::Outdated
            }
            (Some(_), Some(_)) => ComponentState::Ready,
            _ => ComponentState::Unverified,
        },
    };
    ComponentStatus {
        id: ComponentId::VcModern,
        state,
        installed: lowest.map(version_text).unwrap_or_default(),
        latest: latest_x64
            .max(latest_x86)
            .map(version_text)
            .unwrap_or_default(),
    }
}

fn detect_vc_legacy(entries: &[(String, String, String)]) -> ComponentStatus {
    let present = LEGACY_VC
        .iter()
        .filter(|item| legacy_installed(item, entries))
        .count();
    ComponentStatus {
        id: ComponentId::VcLegacy,
        state: files_state(present, LEGACY_VC.len()),
        installed: String::new(),
        latest: String::new(),
    }
}

fn detect_directx() -> ComponentStatus {
    let (present, total) = count_files(DIRECTX_FILES);
    ComponentStatus {
        id: ComponentId::DirectX,
        state: files_state(present, total),
        installed: String::new(),
        latest: String::new(),
    }
}

fn detect_dotnet() -> ComponentStatus {
    let installed = [dotnet_installed(true), dotnet_installed(false)];
    let highest = installed.iter().flatten().max().copied();
    let mut status = ComponentStatus {
        id: ComponentId::DotNet,
        state: if highest.is_some() {
            ComponentState::Unverified
        } else {
            ComponentState::Missing
        },
        installed: highest.map(version_text).unwrap_or_default(),
        latest: String::new(),
    };
    let Ok(channels) = dotnet_channels() else {
        return status;
    };
    let mut newest_supported = None;
    for channel in &channels {
        for architecture in &installed {
            let Some(version) = dotnet_version(architecture, channel) else {
                continue;
            };
            if version < channel.latest {
                status.state = ComponentState::Outdated;
                status.installed = version_text(version);
                status.latest = version_text(channel.latest);
                return status;
            }
            newest_supported = newest_supported.max(Some(version));
        }
    }
    if let Some(version) = newest_supported {
        status.state = ComponentState::Ready;
        status.installed = version_text(version);
    } else {
        status.state = ComponentState::Missing;
        status.installed.clear();
        status.latest = channels
            .iter()
            .filter(|c| c.lts)
            .map(|c| c.latest)
            .max()
            .map(version_text)
            .unwrap_or_default();
    }
    status
}

fn detect_xna() -> ComponentStatus {
    let installed = read_dword(Hive::Hklm, XNA_KEY, "Installed") == Some(1)
        || read_dword(Hive::Hklm, XNA_KEY, "Refresh1Installed") == Some(1);
    ComponentStatus {
        id: ComponentId::Xna,
        state: if installed {
            ComponentState::Ready
        } else {
            ComponentState::Missing
        },
        installed: String::new(),
        latest: String::new(),
    }
}

fn detect_openal() -> ComponentStatus {
    let (present, total) = count_files(&["OpenAL32.dll"]);
    ComponentStatus {
        id: ComponentId::OpenAl,
        state: files_state(present, total),
        installed: String::new(),
        latest: String::new(),
    }
}

fn physx_installed(entries: &[(String, String, String)]) -> Option<[u32; 4]> {
    entries
        .iter()
        .filter(|(key, _, _)| key.eq_ignore_ascii_case(PHYSX_KEY))
        .filter_map(|(_, _, version)| parse_version(version))
        .max()
}

fn detect_physx(entries: &[(String, String, String)]) -> ComponentStatus {
    let installed = physx_installed(entries);
    let latest = winget_latest("n/Nvidia/PhysX").ok().map(|(version, _)| version);
    let state = match (installed, latest) {
        (None, _) => ComponentState::Missing,
        (Some(have), Some(newest)) if have < newest => ComponentState::Outdated,
        (_, Some(_)) => ComponentState::Ready,
        (_, None) => ComponentState::Unverified,
    };
    let show = |v: [u32; 4]| format!("{}.{}.{:04}", v[0], v[1], v[2]);
    ComponentStatus {
        id: ComponentId::PhysX,
        state,
        installed: installed.map(show).unwrap_or_default(),
        latest: latest.map(show).unwrap_or_default(),
    }
}

pub fn detect_all() -> Vec<ComponentStatus> {
    if !supported() {
        return Vec::new();
    }
    let entries = uninstall_entries();
    vec![
        detect_vc_modern(),
        detect_vc_legacy(&entries),
        detect_directx(),
        detect_dotnet(),
        detect_xna(),
        detect_openal(),
        detect_physx(&entries),
    ]
}

fn work_directory() -> Result<http::DownloadDirectory, Failure> {
    http::DownloadDirectory::new().map_err(Failure::Disk)
}

fn verify(path: &Path) -> Result<(), Failure> {
    http::verify_installer(path).map_err(|_| Failure::BadSignature)
}

fn fetch(url: &str, target: &Path, report: &mut dyn FnMut(TaskState)) -> Result<(), HttpError> {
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

fn run_installer(program: &Path, args: &[&str]) -> Result<bool, Failure> {
    let (code, _) = run_process(
        &program.to_string_lossy(),
        args,
        false,
        INSTALL_TIMEOUT,
        None,
    )?;
    installer_result(code)
}

fn installer_result(code: i32) -> Result<bool, Failure> {
    match code {
        0 => Ok(false),
        3010 | 1641 => Ok(true),
        _ => Err(Failure::Installer(code)),
    }
}

fn install_vc_modern(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let work = work_directory()?;
    let dir = work.path();
    let (native, wow) = system_dirs();
    let mut reboot = false;
    for (arch, system) in [("x64", native), ("x86", wow)] {
        let (latest, folder) = vc_latest(arch)?;
        if vc_runtime_version(&system).is_some_and(|have| have >= latest) {
            continue;
        }
        let url = vc_installer_url(arch, &folder)?;
        let file = dir.join(format!("vc_redist.{}.exe", arch));
        fetch(&url, &file, report)?;
        report(TaskState::Installing);
        verify(&file)?;
        reboot |= run_installer(&file, &["/install", "/quiet", "/norestart"])?;
    }
    Ok(reboot)
}

fn install_vc_legacy(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let entries = uninstall_entries();
    let work = work_directory()?;
    let dir = work.path();
    let mut reboot = false;
    for (index, item) in LEGACY_VC.iter().enumerate() {
        if legacy_installed(item, &entries) {
            continue;
        }
        let file = dir.join(format!("vcredist_{}_{}.exe", item.year, index));
        fetch(item.url, &file, report)?;
        report(TaskState::Installing);
        verify(&file)?;
        reboot |= run_installer(&file, item.args)?;
    }
    Ok(reboot)
}

fn install_directx(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let work = work_directory()?;
    let dir = work.path();
    let package = dir.join("directx_redist.exe");
    let files = dir.join("files");
    std::fs::create_dir_all(&files).map_err(|e| Failure::Disk(e.to_string()))?;
    fetch(DIRECTX_URL, &package, report)?;
    report(TaskState::Installing);
    verify(&package)?;
    let mut extract = Command::new(&package);
    extract
        .args(["/Q", "/C"])
        .raw_arg(format!("/T:\"{}\"", files.display()));
    let (code, _) = run_command(extract, false, INSTALL_TIMEOUT)?;
    let setup = files.join("DXSETUP.exe");
    if code != 0 || !setup.is_file() {
        return Err(Failure::Installer(code));
    }
    verify(&setup)?;
    let (code, _) = run_process(
        &setup.to_string_lossy(),
        &["/silent"],
        false,
        INSTALL_TIMEOUT,
        None,
    )?;
    if code == 0 {
        Ok(false)
    } else {
        Err(Failure::Installer(code))
    }
}

fn dotnet_installer_url(channel: &DotnetChannel, x64: bool) -> Result<String, Failure> {
    let text = http::get_text(&channel.releases_url)?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| Failure::UnexpectedPage)?;
    dotnet_release_url(&json, &channel.latest_text, x64)
}

fn dotnet_release_url(
    json: &serde_json::Value,
    version: &str,
    x64: bool,
) -> Result<String, Failure> {
    let releases = json
        .get("releases")
        .and_then(|r| r.as_array())
        .ok_or(Failure::UnexpectedPage)?;
    let release = releases
        .iter()
        .find(|r| {
            r.get("windowsdesktop")
                .and_then(|w| w.get("version"))
                .and_then(|v| v.as_str())
                == Some(version)
        })
        .ok_or(Failure::PackageUnavailable)?;
    let rid = if x64 { "win-x64" } else { "win-x86" };
    release
        .get("windowsdesktop")
        .and_then(|w| w.get("files"))
        .and_then(|f| f.as_array())
        .and_then(|files| {
            files.iter().find(|file| {
                file.get("rid").and_then(|v| v.as_str()) == Some(rid)
                    && file
                        .get("name")
                        .and_then(|v| v.as_str())
                        .map(|n| n.ends_with(".exe"))
                        .unwrap_or(false)
            })
        })
        .and_then(|file| file.get("url").and_then(|v| v.as_str()))
        .filter(|url| url.starts_with("https://"))
        .map(|url| url.to_string())
        .ok_or(Failure::PackageUnavailable)
}

fn install_dotnet(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let channels = dotnet_channels()?;
    let mut plan = Vec::new();
    let mut any_supported = false;
    for x64 in [true, false] {
        let installed = dotnet_installed(x64);
        for channel in &channels {
            if let Some(version) = dotnet_version(&installed, channel) {
                any_supported = true;
                if version < channel.latest {
                    plan.push((channel, x64));
                }
            }
        }
    }
    if !any_supported {
        let lts = channels
            .iter()
            .filter(|c| c.lts)
            .max_by_key(|c| c.channel)
            .ok_or(Failure::PackageUnavailable)?;
        plan.push((lts, true));
    }
    if plan.is_empty() {
        return Ok(false);
    }
    let work = work_directory()?;
    let dir = work.path();
    let mut reboot = false;
    for (index, &(channel, x64)) in plan.iter().enumerate() {
        let url = dotnet_installer_url(channel, x64)?;
        let file = dir.join(format!("windowsdesktop-runtime-{}.exe", index));
        fetch(&url, &file, report)?;
        report(TaskState::Installing);
        verify(&file)?;
        reboot |= run_installer(&file, &["/install", "/quiet", "/norestart"])?;
    }
    verify_dotnet_targets(
        &plan,
        &dotnet_installed(true),
        &dotnet_installed(false),
        reboot,
    )
}

fn verify_dotnet_targets(
    plan: &[(&DotnetChannel, bool)],
    x64: &[[u32; 4]],
    x86: &[[u32; 4]],
    reboot: bool,
) -> Result<bool, Failure> {
    for &(channel, native) in plan {
        match dotnet_version(if native { x64 } else { x86 }, channel) {
            Some(version) if version >= channel.latest => {}
            _ if reboot => return Err(Failure::RebootPending),
            Some(version) => {
                return Err(Failure::StillOutdated {
                    installed: version_text(version),
                    latest: channel.latest_text.clone(),
                });
            }
            None => return Err(Failure::StillMissing),
        }
    }
    Ok(reboot)
}

fn install_xna(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let work = work_directory()?;
    let dir = work.path();
    let msi = dir.join("xnafx40_redist.msi");
    fetch(XNA_URL, &msi, report)?;
    report(TaskState::Installing);
    let msiexec = system_tool("msiexec.exe");
    let msi_text = msi.to_string_lossy().to_string();
    verify(&msi)?;
    let reboot = run_installer(Path::new(&msiexec), &["/i", &msi_text, "/qn", "/norestart"])?;
    Ok(reboot)
}

fn install_openal(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let work = work_directory()?;
    let dir = work.path();
    let zip = dir.join("oalinst.zip");
    fetch(OPENAL_URL, &zip, report)?;
    report(TaskState::Installing);
    let tar = system_tool("tar.exe");
    let zip_text = zip.to_string_lossy().to_string();
    let dir_text = dir.to_string_lossy().to_string();
    let (code, output) = run_process(
        &tar,
        &["-xf", &zip_text, "-C", &dir_text],
        true,
        INSTALL_TIMEOUT,
        None,
    )?;
    let setup = dir.join("oalinst.exe");
    if code != 0 || !setup.is_file() {
        return Err(tool_failure("tar", code, &output));
    }
    verify(&setup)?;
    let (code, _) = run_process(
        &setup.to_string_lossy(),
        &["-s", "-r"],
        false,
        INSTALL_TIMEOUT,
        None,
    )?;
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Failure::Installer(code)),
    }
}

fn install_physx(report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    let (latest, _) = winget_latest("n/Nvidia/PhysX")?;
    if physx_installed(&uninstall_entries())
        .map(|have| have >= latest)
        .unwrap_or(false)
    {
        return Ok(false);
    }
    let version = format!("{}.{}.{:04}", latest[0], latest[1], latest[2]);
    let work = work_directory()?;
    let dir = work.path();
    let file = dir.join("PhysX_SystemSoftware.exe");
    fetch(
        &format!(
            "https://us.download.nvidia.com/Windows/{0}/PhysX_{0}_SystemSoftware.exe",
            version
        ),
        &file,
        report,
    )?;
    report(TaskState::Installing);
    verify(&file)?;
    let reboot = run_installer(&file, &["/s"])?;
    Ok(reboot)
}

pub fn install(id: ComponentId, report: &mut dyn FnMut(TaskState)) -> Result<bool, Failure> {
    report(TaskState::Preparing);
    let reboot = match id {
        ComponentId::VcModern => install_vc_modern(report)?,
        ComponentId::VcLegacy => install_vc_legacy(report)?,
        ComponentId::DirectX => install_directx(report)?,
        ComponentId::DotNet => install_dotnet(report)?,
        ComponentId::Xna => install_xna(report)?,
        ComponentId::OpenAl => install_openal(report)?,
        ComponentId::PhysX => install_physx(report)?,
    };
    confirm_install(detect_one(id), reboot)
}

fn confirm_install(after: ComponentStatus, reboot: bool) -> Result<bool, Failure> {
    match after.state {
        ComponentState::Ready => Ok(reboot),
        _ if reboot => Err(Failure::RebootPending),
        ComponentState::Unverified => Err(Failure::Unchecked(1)),
        ComponentState::Outdated => Err(Failure::StillOutdated {
            installed: after.installed,
            latest: after.latest,
        }),
        ComponentState::Missing | ComponentState::Partial { .. } => Err(Failure::StillMissing),
    }
}

pub fn detect_one(id: ComponentId) -> ComponentStatus {
    match id {
        ComponentId::VcModern => detect_vc_modern(),
        ComponentId::VcLegacy => detect_vc_legacy(&uninstall_entries()),
        ComponentId::DirectX => detect_directx(),
        ComponentId::DotNet => detect_dotnet(),
        ComponentId::Xna => detect_xna(),
        ComponentId::OpenAl => detect_openal(),
        ComponentId::PhysX => detect_physx(&uninstall_entries()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installer_version_conflict_is_not_success() {
        assert_eq!(installer_result(0), Ok(false));
        assert_eq!(installer_result(1641), Ok(true));
        assert_eq!(installer_result(3010), Ok(true));
        assert_eq!(installer_result(1638), Err(Failure::Installer(1638)));
        assert_eq!(installer_result(1603), Err(Failure::Installer(1603)));
    }

    #[test]
    fn only_ready_components_confirm_installation() {
        let status = |state| ComponentStatus {
            id: ComponentId::DotNet,
            state,
            installed: "10.0.1".into(),
            latest: "10.0.2".into(),
        };
        assert!(!status(ComponentState::Unverified).needs_action());
        assert_eq!(
            confirm_install(status(ComponentState::Unverified), false),
            Err(Failure::Unchecked(1))
        );
        assert_eq!(
            confirm_install(status(ComponentState::Outdated), false),
            Err(Failure::StillOutdated {
                installed: "10.0.1".into(),
                latest: "10.0.2".into(),
            })
        );
        for state in [
            ComponentState::Unverified,
            ComponentState::Missing,
            ComponentState::Partial {
                installed: 1,
                total: 2,
            },
            ComponentState::Outdated,
        ] {
            assert_eq!(
                confirm_install(status(state), true),
                Err(Failure::RebootPending)
            );
        }
        for reboot in [false, true] {
            assert_eq!(
                confirm_install(status(ComponentState::Ready), reboot),
                Ok(reboot)
            );
        }
    }

    #[test]
    fn dotnet_requires_every_planned_channel_and_architecture() {
        let channel = DotnetChannel {
            channel: [10, 0],
            latest: [10, 0, 2, 0],
            latest_text: "10.0.2".into(),
            lts: true,
            releases_url: String::new(),
        };
        let plan = [(&channel, true), (&channel, false)];
        let current = [channel.latest];
        let other = [[11, 0, 3, 0], [10, 1, 2, 0]];
        assert_eq!(
            verify_dotnet_targets(&plan, &current, &other, false),
            Err(Failure::StillMissing)
        );
        assert_eq!(
            verify_dotnet_targets(&plan, &[], &current, true),
            Err(Failure::RebootPending)
        );
        let older = [[10, 0, 1, 0]];
        assert_eq!(
            verify_dotnet_targets(&plan, &older, &current, false),
            Err(Failure::StillOutdated {
                installed: "10.0.1".into(),
                latest: "10.0.2".into(),
            })
        );
        let newer = [[10, 0, 1, 0], [10, 0, 3, 0]];
        assert_eq!(
            verify_dotnet_targets(&plan, &current, &newer, false),
            Ok(false)
        );
        assert_eq!(
            verify_dotnet_targets(&plan[..1], &current, &[], true),
            Ok(true)
        );
    }

    #[test]
    fn dotnet_never_substitutes_another_release_or_architecture() {
        let url = "https://builds.dotnet.microsoft.com/dotnet/WindowsDesktop/10.0.2/windowsdesktop-runtime-10.0.2-win-x64.exe";
        let metadata = serde_json::json!({
            "releases": [{
                "windowsdesktop": {
                    "version": "10.0.2",
                    "files": [{"rid": "win-x64", "name": "windowsdesktop-runtime-win-x64.exe", "url": url}]
                }
            }]
        });
        assert_eq!(dotnet_release_url(&metadata, "10.0.2", true), Ok(url.into()));
        assert_eq!(
            dotnet_release_url(&metadata, "10.0.3", true),
            Err(Failure::PackageUnavailable)
        );
        assert_eq!(
            dotnet_release_url(&metadata, "10.0.2", false),
            Err(Failure::PackageUnavailable)
        );
    }

    #[test]
    #[ignore]
    fn live_detect_components() {
        for status in detect_all() {
            println!("{:?}", status);
        }
    }

    #[test]
    fn component_icons_decode_at_every_scale() {
        for id in ComponentId::ALL {
            for px in [16, 28, 42, 56, 70] {
                let image = component_icon(id, px).expect("icon");
                assert_eq!(image.dimensions(), (px, px));
                assert!(image.pixels().any(|p| p[3] > 0));
            }
        }
    }

    #[test]
    fn reads_system_file_versions() {
        let (native, _) = system_dirs();
        let version = file_version(&native.join("kernel32.dll"));
        assert_eq!(version.map(|v| v[0]), Some(10), "Unexpected system version: {version:?}");
        assert_eq!(file_version(&native.join("overload-missing.dll")), None);
    }

    #[test]
    fn manifest_url_matches_its_own_item() {
        let manifest = "Installers:\n- Architecture: x64\n  InstallerUrl: https://download.visualstudio.microsoft.com/a/VC_redist.x64.exe\n- InstallerUrl: 'https://download.visualstudio.microsoft.com/b/VC_redist.x86.exe'\n  Architecture: x86\n";
        assert_eq!(
            manifest_installer_url(manifest, "x64").as_deref(),
            Some("https://download.visualstudio.microsoft.com/a/VC_redist.x64.exe")
        );
        assert_eq!(
            manifest_installer_url(manifest, "x86").as_deref(),
            Some("https://download.visualstudio.microsoft.com/b/VC_redist.x86.exe")
        );
        assert_eq!(manifest_installer_url(manifest, "arm64"), None);
    }

    #[test]
    #[ignore]
    fn live_vc_installer_links() {
        for arch in ["x64", "x86"] {
            let (version, folder) = vc_latest(arch).expect("winget version");
            let url = vc_installer_url(arch, &folder).expect("installer link");
            assert!(url.starts_with("https://download.visualstudio.microsoft.com/"));
            assert!(url.to_ascii_lowercase().ends_with(&format!("vc_redist.{arch}.exe")));
            println!("{arch} {version:?} {url}");
        }
        let (native, wow) = system_dirs();
        println!("{:?} {:?}", vc_runtime_version(&native), vc_runtime_version(&wow));
    }

    #[test]
    fn file_state_counts() {
        assert_eq!(files_state(14, 14), ComponentState::Ready);
        assert_eq!(files_state(0, 14), ComponentState::Missing);
        assert_eq!(
            files_state(7, 14),
            ComponentState::Partial {
                installed: 7,
                total: 14
            }
        );
    }
}
