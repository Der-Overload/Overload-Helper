use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_READ, KEY_WRITE, REG_DWORD};
use winreg::{RegKey, RegValue};

const CREATE_NO_WINDOW: u32 = 0x08000000;

const PS_ENABLE_PRIVILEGES: &str = r#"$def='using System; using System.Runtime.InteropServices; public class TokPriv { [StructLayout(LayoutKind.Sequential, Pack=1)] struct LUID { public uint LowPart; public int HighPart; } [StructLayout(LayoutKind.Sequential, Pack=1)] struct TP { public int Count; public LUID Luid; public int Attr; } [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess(); [DllImport("advapi32.dll", SetLastError=true)] static extern bool OpenProcessToken(IntPtr h, int acc, ref IntPtr tok); [DllImport("advapi32.dll", SetLastError=true)] static extern bool LookupPrivilegeValue(string host, string name, ref LUID luid); [DllImport("advapi32.dll", SetLastError=true)] static extern bool AdjustTokenPrivileges(IntPtr tok, bool dis, ref TP newSt, int len, IntPtr prev, IntPtr ret); public static void Enable(string priv) { IntPtr tok = IntPtr.Zero; if (!OpenProcessToken(GetCurrentProcess(), 0x28, ref tok)) return; LUID luid = new LUID(); if (!LookupPrivilegeValue(null, priv, ref luid)) return; TP tp = new TP { Count = 1, Luid = luid, Attr = 2 }; AdjustTokenPrivileges(tok, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero); } }'; if (-not ([System.Management.Automation.PSTypeName]'TokPriv').Type) { Add-Type -TypeDefinition $def }; [TokPriv]::Enable('SeTakeOwnershipPrivilege'); [TokPriv]::Enable('SeRestorePrivilege'); [TokPriv]::Enable('SeBackupPrivilege');"#;

#[derive(Debug, Clone)]
pub struct CmdOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hive {
    Hkcu,
    Hklm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegValueSnapshot {
    Dword(u32),
    String(String),
    Missing,
}

pub fn run_hidden(program: &str, args: &[&str]) -> Result<CmdOutput, String> {
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("{}: {}", program, e))?;

    Ok(CmdOutput {
        success: output.status.success(),
        stdout: decode_console_output(&output.stdout),
        stderr: decode_console_output(&output.stderr),
    })
}

fn decode_console_output(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.trim().to_string(),
        Err(_) => decode_oem(bytes).trim().to_string(),
    }
}

fn decode_oem(bytes: &[u8]) -> String {
    use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_OEMCP};
    let Ok(len) = i32::try_from(bytes.len()) else {
        return String::from_utf8_lossy(bytes).into_owned();
    };
    let needed = unsafe {
        MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0)
    };
    if needed <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut wide = vec![0u16; needed as usize];
    let written = unsafe {
        MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), needed)
    };
    if written <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    wide.truncate(written as usize);
    String::from_utf16_lossy(&wide)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    Start(String, String),
    Timeout(String),
    Cancelled(String),
    Wait(String, String),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Start(program, detail) | RunError::Wait(program, detail) => {
                write!(f, "{program}: {detail}")
            }
            RunError::Timeout(program) => write!(f, "{program}: timeout"),
            RunError::Cancelled(program) => write!(f, "{program}: cancelled"),
        }
    }
}

pub fn run_process(
    program: &str,
    args: &[&str],
    capture: bool,
    timeout: std::time::Duration,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(i32, String), RunError> {
    let mut command = Command::new(program);
    command.args(args);
    run_command_inner(command, capture, timeout, cancel)
}

pub fn run_command(
    command: Command,
    capture: bool,
    timeout: std::time::Duration,
) -> Result<(i32, String), RunError> {
    run_command_inner(command, capture, timeout, None)
}

fn run_command_inner(
    command: Command,
    capture: bool,
    timeout: std::time::Duration,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(i32, String), RunError> {
    let (code, stdout, stderr) = run_command_split(command, capture, timeout, cancel)?;
    let text = match (stdout.is_empty(), stderr.is_empty()) {
        (_, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stdout}\n{stderr}"),
    };
    Ok((code, text))
}

pub fn run_hidden_timeout(
    program: &str,
    args: &[&str],
    timeout: std::time::Duration,
) -> Result<CmdOutput, RunError> {
    let mut command = Command::new(program);
    command.args(args);
    let (code, stdout, stderr) = run_command_split(command, true, timeout, None)?;
    Ok(CmdOutput {
        success: code == 0,
        stdout,
        stderr,
    })
}

pub fn run_powershell_timeout(
    script: &str,
    timeout: std::time::Duration,
) -> Result<CmdOutput, RunError> {
    let script = format!("$ProgressPreference='SilentlyContinue'; {}", script);
    run_hidden_timeout(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ],
        timeout,
    )
}

fn run_command_split(
    mut command: Command,
    capture: bool,
    timeout: std::time::Duration,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(i32, String, String), RunError> {
    use std::io::Read;
    use std::process::Stdio;
    let program = command.get_program().to_string_lossy().into_owned();
    command
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null());
    if capture {
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
    } else {
        command.stdout(Stdio::null()).stderr(Stdio::null());
    }
    let mut child = command
        .spawn()
        .map_err(|e| RunError::Start(program.clone(), e.to_string()))?;
    let job = ProcessJob::attach(&child);
    let readers: Vec<Option<std::thread::JoinHandle<Vec<u8>>>> = [
        child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
        child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .map(|stream| {
        stream.map(|mut stream| {
            std::thread::spawn(move || {
                let mut buffer = Vec::new();
                let _ = stream.read_to_end(&mut buffer);
                buffer
            })
        })
    })
    .collect();
    let started = std::time::Instant::now();
    let status = loop {
        let cancelled = cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed));
        if cancelled || started.elapsed() >= timeout {
            if let Some(job) = &job {
                job.terminate();
            }
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancelled {
                RunError::Cancelled(program)
            } else {
                RunError::Timeout(program)
            });
        }
        match child.try_wait() {
            Ok(Some(exit)) if readers.iter().flatten().all(std::thread::JoinHandle::is_finished) => break exit,
            Ok(_) => {}
            Err(e) => {
                if let Some(job) = &job {
                    job.terminate();
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(RunError::Wait(program, e.to_string()));
            }
        }
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::Threading::WaitForSingleObject;
        let remaining = timeout.saturating_sub(started.elapsed());
        let wait_ms = remaining.as_millis().min(if cancel.is_some() { 60 } else { 1000 }) as u32;
        let signaled = unsafe { WaitForSingleObject(child.as_raw_handle(), wait_ms) };
        if signaled != windows_sys::Win32::Foundation::WAIT_TIMEOUT {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    };
    let mut streams = readers.into_iter().map(|reader| {
        reader
            .and_then(|handle| handle.join().ok())
            .map(|bytes| decode_console_output(&bytes))
            .unwrap_or_default()
    });
    let stdout = streams.next().unwrap_or_default();
    let stderr = streams.next().unwrap_or_default();
    Ok((status.code().unwrap_or(-1), stdout, stderr))
}

struct ProcessJob(windows_sys::Win32::Foundation::HANDLE);

impl ProcessJob {
    fn attach(child: &std::process::Child) -> Option<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return None;
        }
        let job = Self(raw);
        (unsafe { AssignProcessToJobObject(raw, child.as_raw_handle()) } != 0).then_some(job)
    }

    fn terminate(&self) {
        unsafe {
            windows_sys::Win32::System::JobObjects::TerminateJobObject(self.0, 1);
        }
    }
}

impl Drop for ProcessJob {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

pub fn spawn_detached(program: &str, args: &[&str]) -> Result<(), String> {
    Command::new(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {}", program, e))
}

pub fn run_powershell(script: &str) -> Result<CmdOutput, String> {
    run_hidden(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
    )
}

fn root_key(hive: Hive) -> RegKey {
    match hive {
        Hive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
        Hive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
    }
}

pub fn read_dword(hive: Hive, path: &str, name: &str) -> Option<u32> {
    let root = root_key(hive);
    let key = root.open_subkey_with_flags(path, KEY_READ).ok()?;
    key.get_value::<u32, _>(name).ok()
}

fn decode_dword(result: std::io::Result<RegValue>) -> std::io::Result<RegValueSnapshot> {
    use std::io::ErrorKind;
    let value = match result {
        Ok(value) => value,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(RegValueSnapshot::Missing),
        Err(err) => return Err(err),
    };
    if value.vtype != REG_DWORD {
        return Err(ErrorKind::InvalidData.into());
    }
    let bytes = value.bytes.as_slice().try_into().map_err(|_| ErrorKind::InvalidData)?;
    Ok(RegValueSnapshot::Dword(u32::from_le_bytes(bytes)))
}

pub(crate) fn checked_dword_snapshot(hive: Hive, path: &str, name: &str) -> std::io::Result<RegValueSnapshot> {
    decode_dword(root_key(hive).open_subkey_with_flags(path, KEY_QUERY_VALUE)
        .and_then(|key| key.get_raw_value(name)))
}

pub fn read_string(hive: Hive, path: &str, name: &str) -> Option<String> {
    let root = root_key(hive);
    let key = root.open_subkey_with_flags(path, KEY_READ).ok()?;
    key.get_value::<String, _>(name).ok()
}

pub fn snapshot_dword(hive: Hive, path: &str, name: &str) -> RegValueSnapshot {
    match read_dword(hive, path, name) {
        Some(v) => RegValueSnapshot::Dword(v),
        None => RegValueSnapshot::Missing,
    }
}

pub fn snapshot_string(hive: Hive, path: &str, name: &str) -> RegValueSnapshot {
    match read_string(hive, path, name) {
        Some(v) => RegValueSnapshot::String(v),
        None => RegValueSnapshot::Missing,
    }
}

pub fn write_dword(hive: Hive, path: &str, name: &str, value: u32) -> Result<(), String> {
    let root = root_key(hive);
    let (key, _) = root
        .create_subkey(path)
        .map_err(|e| format!("Reg create {}: {}", path, e))?;
    key.set_value(name, &value)
        .map_err(|e| format!("Reg set {}\\{}: {}", path, name, e))
}

pub fn write_string(hive: Hive, path: &str, name: &str, value: &str) -> Result<(), String> {
    let root = root_key(hive);
    let (key, _) = root
        .create_subkey(path)
        .map_err(|e| format!("Reg create {}: {}", path, e))?;
    key.set_value(name, &value)
        .map_err(|e| format!("Reg set {}\\{}: {}", path, name, e))
}

pub fn delete_reg_value(hive: Hive, path: &str, name: &str) -> Result<(), String> {
    let root = root_key(hive);
    match root.open_subkey_with_flags(path, KEY_WRITE) {
        Ok(key) => match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Reg del {}\\{}: {}", path, name, e)),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Reg open {}: {}", path, e)),
    }
}

pub fn reg_key_exists(hive: Hive, path: &str) -> bool {
    root_key(hive).open_subkey_with_flags(path, KEY_READ).is_ok()
}

pub fn reg_key_is_empty_tree(hive: Hive, path: &str) -> bool {
    fn empty(key: &RegKey) -> bool {
        let Ok(info) = key.query_info() else {
            return false;
        };
        info.values == 0
            && key.enum_keys().all(|name| {
                name.ok()
                    .and_then(|name| key.open_subkey_with_flags(name, KEY_READ).ok())
                    .is_some_and(|sub| empty(&sub))
            })
    }
    root_key(hive)
        .open_subkey_with_flags(path, KEY_READ)
        .is_ok_and(|key| empty(&key))
}

pub fn delete_reg_tree(hive: Hive, path: &str) -> Result<(), String> {
    match root_key(hive).delete_subkey_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Reg del {}: {}", path, e)),
    }
}

pub fn restore_reg_snapshot(
    hive: Hive,
    path: &str,
    name: &str,
    snapshot: &RegValueSnapshot,
) -> Result<(), String> {
    match snapshot {
        RegValueSnapshot::Dword(v) => write_dword(hive, path, name, *v),
        RegValueSnapshot::String(s) => write_string(hive, path, name, s),
        RegValueSnapshot::Missing => delete_reg_value(hive, path, name),
    }
}

pub fn read_service_start(service_name: &str) -> Option<u32> {
    let path = format!("SYSTEM\\CurrentControlSet\\Services\\{}", service_name);
    read_dword(Hive::Hklm, &path, "Start")
}

pub fn set_service_start(service_name: &str, start_type: u32) -> Result<(), String> {
    let sc_mode = match start_type {
        2 => "auto",
        3 => "demand",
        4 => "disabled",
        _ => "demand",
    };
    let out = run_hidden("sc.exe", &["config", service_name, "start=", sc_mode])?;
    if out.success {
        return Ok(());
    }
    let path = format!("SYSTEM\\CurrentControlSet\\Services\\{}", service_name);
    write_dword(Hive::Hklm, &path, "Start", start_type)
}

pub fn stop_service(service_name: &str) {
    let _ = run_hidden("sc.exe", &["stop", service_name]);
}

pub fn start_service(service_name: &str) {
    let _ = run_hidden("sc.exe", &["start", service_name]);
}

pub fn read_registry_sddl(hklm_subpath: &str) -> Option<String> {
    let script = format!(
        "(Get-Acl -Path 'HKLM:\\{}').Sddl",
        hklm_subpath.replace('\'', "''")
    );
    let out = run_powershell(&script).ok()?;
    if out.success && !out.stdout.is_empty() {
        Some(out.stdout)
    } else {
        None
    }
}

pub fn set_protected_service_start(service_name: &str, start_type: u32) -> Result<(), String> {
    let subpath = format!("SYSTEM\\CurrentControlSet\\Services\\{}", service_name);
    if write_dword(Hive::Hklm, &subpath, "Start", start_type).is_ok() {
        return Ok(());
    }
    let escaped = subpath.replace('\'', "''");
    let script = format!(
        "{} $sub='{}'; $p='HKLM:\\'+$sub; $adm=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-32-544'); $k=[Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($sub,[Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree,[System.Security.AccessControl.RegistryRights]::TakeOwnership); if($k){{$acl=$k.GetAccessControl(); $acl.SetOwner($adm); $k.SetAccessControl($acl); $k.Close()}}; $acl=Get-Acl -Path $p; $rule=New-Object System.Security.AccessControl.RegistryAccessRule($adm,'FullControl','ContainerInherit,ObjectInherit','None','Allow'); $acl.SetAccessRule($rule); Set-Acl -Path $p -AclObject $acl; Set-ItemProperty -Path $p -Name 'Start' -Value {} -Type DWord -Force",
        PS_ENABLE_PRIVILEGES, escaped, start_type
    );
    let out = run_powershell(&script)?;
    if out.success {
        Ok(())
    } else {
        Err(format!(
            "Failed setting protected service {}: {}",
            service_name,
            if out.stderr.is_empty() { out.stdout } else { out.stderr }
        ))
    }
}

pub fn restore_registry_sddl(hklm_subpath: &str, sddl: &str) -> Result<(), String> {
    let escaped_sub = hklm_subpath.replace('\'', "''");
    let escaped_sddl = sddl.replace('\'', "''");
    let script = format!(
        "{} $sub='{}'; $k=[Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($sub,[Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree,[System.Security.AccessControl.RegistryRights]::TakeOwnership -bor [System.Security.AccessControl.RegistryRights]::ChangePermissions); if($k){{$acl=$k.GetAccessControl(); $acl.SetSecurityDescriptorSddlForm('{}'); $k.SetAccessControl($acl); $k.Close()}}",
        PS_ENABLE_PRIVILEGES, escaped_sub, escaped_sddl
    );
    let out = run_powershell(&script)?;
    if out.success {
        Ok(())
    } else {
        Err(format!("Failed restoring SDDL {}: {}", hklm_subpath, out.stderr))
    }
}

fn first_output_line(stderr: &str, stdout: &str) -> String {
    let text = if !stderr.trim().is_empty() { stderr } else { stdout };
    text.lines().next().unwrap_or("").trim().to_string()
}

pub fn reg_export_key(hklm_subpath: &str, file: &Path) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Backup folder {}: {}", parent.display(), e))?;
    }
    let target = format!("HKLM\\{}", hklm_subpath);
    let file_text = file.to_string_lossy().into_owned();
    let out = run_hidden("reg.exe", &["export", target.as_str(), file_text.as_str(), "/y"])?;
    if !out.success {
        return Err(format!(
            "reg export {}: {}",
            target,
            first_output_line(&out.stderr, &out.stdout)
        ));
    }
    let size = std::fs::metadata(file).map(|meta| meta.len()).unwrap_or(0);
    if size == 0 {
        return Err(format!("reg export {}: empty backup", target));
    }
    Ok(())
}

pub fn reg_import_file(file: &Path) -> Result<(), String> {
    if !file.is_file() {
        return Err(format!("Backup file not found: {}", file.display()));
    }
    let file_text = file.to_string_lossy().into_owned();
    let out = run_hidden("reg.exe", &["import", file_text.as_str()])?;
    if out.success {
        Ok(())
    } else {
        Err(format!(
            "reg import {}: {}",
            file.display(),
            first_output_line(&out.stderr, &out.stdout)
        ))
    }
}

pub fn delete_reg_key_hklm(hklm_subpath: &str) -> Result<(), String> {
    if delete_reg_tree(Hive::Hklm, hklm_subpath).is_ok() {
        return Ok(());
    }
    if let Ok(key) = root_key(Hive::Hklm).open_subkey_with_flags(hklm_subpath, KEY_READ) {
        let children: Vec<String> = key.enum_keys().flatten().collect();
        drop(key);
        for child in children {
            delete_reg_key_hklm(&format!("{}\\{}", hklm_subpath, child))?;
        }
    }
    let escaped = hklm_subpath.replace('\'', "''");
    let script = format!(
        "{} $sub='{}'; $p='HKLM:\\'+$sub; if (-not (Test-Path -LiteralPath $p)) {{ exit 0 }}; $adm=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-32-544'); try {{ $k=[Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($sub,[Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree,[System.Security.AccessControl.RegistryRights]::TakeOwnership); if($k){{ $acl=$k.GetAccessControl(); $acl.SetOwner($adm); $k.SetAccessControl($acl); $k.Close() }} }} catch {{}}; $acl=Get-Acl -Path $p; $rule=New-Object System.Security.AccessControl.RegistryAccessRule($adm,'FullControl','ContainerInherit,ObjectInherit','None','Allow'); $acl.SetAccessRule($rule); Set-Acl -Path $p -AclObject $acl; Remove-Item -LiteralPath $p -Force -ErrorAction Stop",
        PS_ENABLE_PRIVILEGES, escaped
    );
    let out = run_powershell(&script)?;
    if out.success {
        Ok(())
    } else {
        Err(format!(
            "Failed removing registry key {}: {}",
            hklm_subpath,
            first_output_line(&out.stderr, &out.stdout)
        ))
    }
}

fn quoted_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|path| format!("'{}'", path.to_string_lossy().replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn grant_admin_file_control(paths: &[PathBuf]) -> Result<(), String> {
    for chunk in paths.chunks(25) {
        let script = format!(
            "{} $adm=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-32-544'); $rule=New-Object System.Security.AccessControl.FileSystemAccessRule($adm,'FullControl','Allow'); $flags=[System.Security.AccessControl.AccessControlSections]::Access -bor [System.Security.AccessControl.AccessControlSections]::Owner; $bad=@(); foreach($f in @({})) {{ try {{ $item=Get-Item -LiteralPath $f -Force; $acl=$item.GetAccessControl($flags); $acl.SetOwner($adm); $item.SetAccessControl($acl); $acl=$item.GetAccessControl($flags); $acl.SetAccessRule($rule); $item.SetAccessControl($acl) }} catch {{ $bad+=$f }} }}; if($bad.Count -gt 0) {{ Write-Output ('FAILED:'+($bad -join '|')); exit 3 }}",
            PS_ENABLE_PRIVILEGES,
            quoted_paths(chunk)
        );
        let out = run_powershell(&script)?;
        if out.success {
            continue;
        }
        for path in chunk {
            if !path.exists() {
                continue;
            }
            let text = path.to_string_lossy().into_owned();
            let take = run_hidden("takeown.exe", &["/F", text.as_str(), "/A"])?;
            let grant = run_hidden("icacls.exe", &[text.as_str(), "/grant", "*S-1-5-32-544:F", "/Q"])?;
            if !take.success || !grant.success {
                let detail = if !grant.success {
                    first_output_line(&grant.stderr, &grant.stdout)
                } else {
                    first_output_line(&take.stderr, &take.stdout)
                };
                return Err(format!(
                    "Failed taking ownership of {}: {}",
                    path.display(),
                    detail
                ));
            }
        }
    }
    Ok(())
}

pub fn restore_trusted_installer_owner(paths: &[PathBuf]) {
    for chunk in paths.chunks(25) {
        let script = format!(
            "{} $ti=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'); $adm=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-32-544'); $rights=[System.Security.AccessControl.FileSystemRights]::ReadAndExecute -bor [System.Security.AccessControl.FileSystemRights]::Synchronize; $rule=New-Object System.Security.AccessControl.FileSystemAccessRule($adm,$rights,'Allow'); $flags=[System.Security.AccessControl.AccessControlSections]::Access -bor [System.Security.AccessControl.AccessControlSections]::Owner; foreach($f in @({})) {{ try {{ $item=Get-Item -LiteralPath $f -Force; $acl=$item.GetAccessControl($flags); $acl.SetOwner($ti); $acl.SetAccessRule($rule); $item.SetAccessControl($acl) }} catch {{}} }}",
            PS_ENABLE_PRIVILEGES,
            quoted_paths(chunk)
        );
        let _ = run_powershell(&script);
    }
}

const SESSION_MANAGER_KEY: &str = "SYSTEM\\CurrentControlSet\\Control\\Session Manager";
const PENDING_RENAMES_VALUE: &str = "PendingFileRenameOperations";

fn pending_rename_path(entry: &str) -> String {
    let mut text = entry.trim();
    loop {
        if let Some(rest) = text.strip_prefix('*') {
            let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
            text = &rest[digits..];
        } else if let Some(rest) = text.strip_prefix('!') {
            text = rest;
        } else {
            break;
        }
    }
    let text = text.strip_prefix("\\??\\").unwrap_or(text);
    text.replace('/', "\\").to_lowercase()
}

pub fn pending_rename_sources() -> Vec<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey_with_flags(SESSION_MANAGER_KEY, KEY_READ) else {
        return Vec::new();
    };
    let Ok(entries) = key.get_value::<Vec<String>, _>(PENDING_RENAMES_VALUE) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .step_by(2)
        .map(|entry| pending_rename_path(&entry))
        .collect()
}

pub fn cancel_pending_rename(src: &Path, dst: &Path) -> Result<(), String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = match hklm.open_subkey_with_flags(SESSION_MANAGER_KEY, KEY_READ | KEY_WRITE) {
        Ok(key) => key,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("Registry open {}: {}", SESSION_MANAGER_KEY, e)),
    };
    let entries: Vec<String> = match key.get_value(PENDING_RENAMES_VALUE) {
        Ok(value) => value,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("Registry read {}: {}", PENDING_RENAMES_VALUE, e)),
    };
    let src_norm = src.to_string_lossy().replace('/', "\\").to_lowercase();
    let dst_norm = dst.to_string_lossy().replace('/', "\\").to_lowercase();
    let mut kept: Vec<String> = Vec::with_capacity(entries.len());
    let mut changed = false;
    let mut index = 0usize;
    while index + 1 < entries.len() {
        let source = &entries[index];
        let target = &entries[index + 1];
        if pending_rename_path(source) == src_norm && pending_rename_path(target) == dst_norm {
            changed = true;
        } else {
            kept.push(source.clone());
            kept.push(target.clone());
        }
        index += 2;
    }
    if index < entries.len() {
        kept.push(entries[index].clone());
    }
    if !changed {
        return Ok(());
    }
    if kept.is_empty() {
        match key.delete_value(PENDING_RENAMES_VALUE) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Registry delete {}: {}", PENDING_RENAMES_VALUE, e)),
        }
    } else {
        key.set_value(PENDING_RENAMES_VALUE, &kept)
            .map_err(|e| format!("Registry write {}: {}", PENDING_RENAMES_VALUE, e))
    }
}

pub fn enable_process_privileges() {
    use windows_sys::Win32::Foundation::{CloseHandle, LUID};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let names = ["SeTakeOwnershipPrivilege", "SeRestorePrivilege", "SeBackupPrivilege"];
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return;
        }
        for name in names {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut luid: LUID = std::mem::zeroed();
            if LookupPrivilegeValueW(std::ptr::null(), wide.as_ptr(), &mut luid) == 0 {
                continue;
            }
            let privileges = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            let _ = AdjustTokenPrivileges(
                token,
                0,
                &privileges,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
        }
        CloseHandle(token);
    }
}

pub fn is_task_disabled(task_path: &str) -> Option<bool> {
    let dir = task_dir(task_path).replace('\'', "''");
    let leaf = task_leaf(task_path).replace('\'', "''");
    let script = format!(
        "$t = Get-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction SilentlyContinue; if ($t) {{ Write-Output $t.State }}",
        dir, leaf
    );
    let out = run_powershell(&script).ok()?;
    let trimmed = out.stdout.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.eq_ignore_ascii_case("Disabled"))
}

pub fn task_disabled_state(task_path: &str) -> Result<Option<bool>, String> {
    let dir = task_dir(task_path).replace('\'', "''");
    let leaf = task_leaf(task_path).replace('\'', "''");
    let script = format!(
        "$t = Get-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction SilentlyContinue; if ($t) {{ Write-Output $t.State }} else {{ Write-Output 'MISSING' }}",
        dir, leaf
    );
    let out = run_powershell_timeout(&script, std::time::Duration::from_secs(60))
        .map_err(|err| err.to_string())?;
    match out.stdout.trim() {
        "" => Err(format!("Task {}: {}", task_path, out.stderr)),
        "MISSING" => Ok(None),
        state => Ok(Some(state.eq_ignore_ascii_case("Disabled"))),
    }
}

pub fn set_task_enabled(task_path: &str, enabled: bool) -> Result<(), String> {
    let dir = task_dir(task_path).replace('\'', "''");
    let leaf = task_leaf(task_path).replace('\'', "''");
    let ps_cmd = if enabled {
        format!(
            "Enable-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction Stop | Out-Null",
            dir, leaf
        )
    } else {
        format!(
            "Disable-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction Stop | Out-Null",
            dir, leaf
        )
    };
    let ps = run_powershell(&ps_cmd)?;
    if ps.success {
        return Ok(());
    }
    let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
    let out = run_hidden("schtasks.exe", &["/Change", "/TN", task_path, flag])?;
    if out.success {
        Ok(())
    } else {
        Err(format!("Task {}: {}", task_path, out.stderr))
    }
}

fn task_dir(task_path: &str) -> String {
    match task_path.rfind('\\') {
        Some(idx) => format!("{}\\", &task_path[..idx]),
        None => "\\".to_string(),
    }
}

fn task_leaf(task_path: &str) -> String {
    match task_path.rfind('\\') {
        Some(idx) => task_path[idx + 1..].to_string(),
        None => task_path.to_string(),
    }
}

pub fn restart_explorer() -> Result<(), String> {
    const NO_SHELL_EXIT: i32 = 3;
    let script = "$ProgressPreference='SilentlyContinue'; $session = (Get-Process -Id $PID).SessionId; $old = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $session }); $ids = @($old | ForEach-Object { $_.Id }); $old | Stop-Process -Force -ErrorAction SilentlyContinue; $old | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue; $deadline = (Get-Date).AddSeconds(10); do { Start-Sleep -Milliseconds 250; $new = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $session -and $ids -notcontains $_.Id }) } until ($new.Count -gt 0 -or (Get-Date) -gt $deadline); if ($new.Count -eq 0) { exit 3 }";
    let outcome = run_process(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
        false,
        std::time::Duration::from_secs(30),
        None,
    );
    match outcome {
        Ok((0, _)) => Ok(()),
        Ok((NO_SHELL_EXIT, _)) => {
            let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
            spawn_detached(&format!("{}\\explorer.exe", root), &[])
        }
        _ => Err("Explorer restart was not confirmed".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;
    use winreg::enums::{REG_DWORD_BIG_ENDIAN, REG_SZ};

    #[test]
    fn only_not_found_counts_as_a_missing_dword() {
        let missing = decode_dword(Err(ErrorKind::NotFound.into()));
        assert_eq!(missing.unwrap(), RegValueSnapshot::Missing);
        let denied = decode_dword(Err(ErrorKind::PermissionDenied.into()));
        assert_eq!(denied.unwrap_err().kind(), ErrorKind::PermissionDenied);
        let data = RegValue { vtype: REG_DWORD, bytes: vec![0x78, 0x56, 0x34, 0x12] };
        assert_eq!(decode_dword(Ok(data)).unwrap(), RegValueSnapshot::Dword(0x12345678));
    }

    #[test]
    fn dword_snapshot_rejects_other_types_and_malformed_sizes() {
        for (vtype, len) in [(REG_SZ, 4), (REG_DWORD_BIG_ENDIAN, 4), (REG_DWORD, 3), (REG_DWORD, 5)] {
            let value = RegValue { vtype, bytes: vec![0; len] };
            assert_eq!(decode_dword(Ok(value)).unwrap_err().kind(), ErrorKind::InvalidData);
        }
    }
}
