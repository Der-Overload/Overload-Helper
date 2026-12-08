use crate::system::exec::{
    read_service_start, run_hidden, run_powershell, start_service, stop_service, write_dword, Hive,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn clean_directory_contents(dir: &Path) -> (u64, u64) {
    let mut freed_bytes: u64 = 0;
    let mut removed_items: u64 = 0;

    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            let size = dir_size(&path);
            if fs::remove_dir_all(&path).is_ok() {
                freed_bytes = freed_bytes.saturating_add(size);
                removed_items += 1;
            }
        } else if let Ok(meta) = entry.metadata() {
            let size = meta.len();
            if fs::remove_file(&path).is_ok() {
                freed_bytes = freed_bytes.saturating_add(size);
                removed_items += 1;
            }
        }
    }
    (freed_bytes, removed_items)
}

fn dir_size(dir: &Path) -> u64 {
    let mut total: u64 = 0;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            total = total.saturating_add(dir_size(&path));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

fn format_size(bytes: u64) -> String {
    let mb = (bytes as f64) / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{:.1} MB", mb)
    }
}

pub fn clean_temp_files() -> Result<String, String> {
    let mut total_bytes: u64 = 0;
    let mut total_items: u64 = 0;

    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let mut targets = Vec::new();
    if let Ok(user_temp) = std::env::var("TEMP") {
        targets.push(PathBuf::from(user_temp));
    }
    targets.push(PathBuf::from(sys_root).join("Temp"));

    for target in targets {
        let (b, c) = clean_directory_contents(&target);
        total_bytes = total_bytes.saturating_add(b);
        total_items += c;
    }

    Ok(format!("{} ({})", format_size(total_bytes), total_items))
}

pub fn clean_update_cache() -> Result<String, String> {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let wuauserv_disabled = read_service_start("wuauserv") == Some(4);
    let bits_disabled = read_service_start("BITS") == Some(4);

    stop_service("wuauserv");
    stop_service("BITS");
    std::thread::sleep(Duration::from_millis(600));

    let target = PathBuf::from(sys_root).join("SoftwareDistribution\\Download");
    let (bytes, items) = clean_directory_contents(&target);

    if !wuauserv_disabled {
        start_service("wuauserv");
    }
    if !bits_disabled {
        start_service("BITS");
    }

    Ok(format!("{} ({})", format_size(bytes), items))
}

#[cfg(target_os = "windows")]
pub fn empty_recycle_bin() -> Result<String, String> {
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
    };

    let hr = unsafe {
        SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    if hr == 0 || hr == -2147418113 {
        Ok(String::new())
    } else {
        Err(format!("SHEmptyRecycleBinW (0x{:08X})", hr as u32))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn empty_recycle_bin() -> Result<String, String> {
    Ok(String::new())
}

pub fn cleanup_winsxs() -> Result<String, String> {
    let out = run_hidden(
        "dism.exe",
        &["/Online", "/Cleanup-Image", "/StartComponentCleanup"],
    )?;
    if out.success {
        Ok(String::new())
    } else {
        Err(if out.stderr.is_empty() {
            out.stdout
        } else {
            out.stderr
        })
    }
}

pub fn create_restore_point() -> Result<String, String> {
    let _ = write_dword(
        Hive::Hklm,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore",
        "SystemRestorePointCreationFrequency",
        0,
    );
    let out = run_powershell(
        "Enable-ComputerRestore -Drive ($env:SystemDrive + '\\') -ErrorAction SilentlyContinue; Checkpoint-Computer -Description 'Overload Optimizer' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop",
    )?;
    if out.success {
        Ok(String::new())
    } else {
        Err(if out.stderr.is_empty() {
            "System Protection error".to_string()
        } else {
            out.stderr
        })
    }
}
