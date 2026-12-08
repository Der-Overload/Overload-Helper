use crate::backup::{BackupStore, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_tree, delete_reg_value, key_exists, read_dword, run_hidden, run_powershell,
    snapshot_dword, snapshot_string, spawn_detached, write_dword, write_string, Hive,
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
const USER_RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const MACHINE_RUN_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";

const CLASSIC_CLSID_1: &str = "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CLASSIC_CLSID_1_INPROC: &str =
    "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32";
const CLASSIC_CLSID_2: &str = "Software\\Classes\\CLSID\\{51668040-5e31-4023-bbe3-149163bd80f1}";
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
        backup.record_if_absent("disable_widgets", bk);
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
        backup.record_if_absent("disable_start_bing_search", bk);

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
    key_exists(Hive::Hkcu, CLASSIC_CLSID_1_INPROC)
}

pub fn set_classic_context_menu(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        backup.record_if_absent("classic_context_menu", TweakBackup::default());
        write_string(Hive::Hkcu, CLASSIC_CLSID_1_INPROC, "", "")?;
        write_string(Hive::Hkcu, CLASSIC_CLSID_2_INPROC, "", "")?;
        Ok(String::new())
    } else {
        delete_reg_tree(Hive::Hkcu, CLASSIC_CLSID_1)?;
        delete_reg_tree(Hive::Hkcu, CLASSIC_CLSID_2)?;
        Ok(String::new())
    }
}

pub fn detect_disable_ads_suggestions() -> bool {
    let sync_off = read_dword(Hive::Hkcu, EXPLORER_ADV, "ShowSyncProviderNotifications") == Some(0);
    let silent_off =
        read_dword(Hive::Hkcu, CONTENT_DELIVERY, "SilentInstalledAppsEnabled") == Some(0);
    sync_off && silent_off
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
        backup.record_if_absent("disable_ads_and_suggestions", bk);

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

pub fn detect_remove_onedrive() -> bool {
    read_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC") == Some(1)
}

pub fn spawn_onedrive_reinstall() {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let setup_wow64 = PathBuf::from(&sys_root).join("SysWOW64\\OneDriveSetup.exe");
    let setup_sys32 = PathBuf::from(&sys_root).join("System32\\OneDriveSetup.exe");

    if setup_wow64.exists() {
        if let Some(p) = setup_wow64.to_str() {
            let _ = spawn_detached(p, &[]);
        }
    } else if setup_sys32.exists() {
        if let Some(p) = setup_sys32.to_str() {
            let _ = spawn_detached(p, &[]);
        }
    }
}

pub fn set_remove_onedrive(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| format!("{}\\Windows", sys_drive));
    let prog_files =
        std::env::var("ProgramFiles").unwrap_or_else(|_| format!("{}\\Program Files", sys_drive));
    let prog_files_x86 = std::env::var("ProgramFiles(x86)")
        .unwrap_or_else(|_| format!("{}\\Program Files (x86)", sys_drive));
    let prog_data =
        std::env::var("ProgramData").unwrap_or_else(|_| format!("{}\\ProgramData", sys_drive));

    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POLICY_ONEDRIVE.to_string(),
            name: "DisableFileSyncNGSC".to_string(),
            original: snapshot_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC"),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POLICY_ONEDRIVE.to_string(),
            name: "DisableFileSync".to_string(),
            original: snapshot_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSync"),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: ONEDRIVE_CLSID.to_string(),
            name: "System.IsPinnedToNameSpaceTree".to_string(),
            original: snapshot_dword(Hive::Hkcu, ONEDRIVE_CLSID, "System.IsPinnedToNameSpaceTree"),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: ONEDRIVE_CLSID_WOW.to_string(),
            name: "System.IsPinnedToNameSpaceTree".to_string(),
            original: snapshot_dword(
                Hive::Hkcu,
                ONEDRIVE_CLSID_WOW,
                "System.IsPinnedToNameSpaceTree",
            ),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hkcu,
            path: USER_RUN_KEY.to_string(),
            name: "OneDrive".to_string(),
            original: snapshot_string(Hive::Hkcu, USER_RUN_KEY, "OneDrive"),
        });
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: MACHINE_RUN_KEY.to_string(),
            name: "OneDrive".to_string(),
            original: snapshot_string(Hive::Hklm, MACHINE_RUN_KEY, "OneDrive"),
        });
        backup.record_if_absent("remove_onedrive", bk);

        for proc_name in [
            "OneDrive.exe",
            "OneDriveStandaloneUpdater.exe",
            "FileCoAuth.exe",
            "OneDrive.Sync.Service.exe",
            "OneDriveLauncher.exe",
        ] {
            let _ = run_hidden("taskkill.exe", &["/f", "/im", proc_name]);
        }

        let mut setup_candidates = vec![
            PathBuf::from(&sys_root).join("SysWOW64\\OneDriveSetup.exe"),
            PathBuf::from(&sys_root).join("System32\\OneDriveSetup.exe"),
            PathBuf::from(&prog_files).join("Microsoft OneDrive\\OneDriveSetup.exe"),
            PathBuf::from(&prog_files_x86).join("Microsoft OneDrive\\OneDriveSetup.exe"),
        ];
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            setup_candidates.push(PathBuf::from(&local_app).join("Microsoft\\OneDrive\\OneDriveSetup.exe"));
        }

        for sp in &setup_candidates {
            if sp.exists() {
                if let Some(p) = sp.to_str() {
                    let _ = run_hidden(p, &["/uninstall"]);
                    let _ = run_hidden(p, &["/uninstall", "/allusers"]);
                    break;
                }
            }
        }

        let _ = run_powershell(
            "Get-AppxPackage -AllUsers *OneDriveSync* | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-ScheduledTask | Where-Object { $_.TaskName -like '*OneDrive*' } | Unregister-ScheduledTask -Confirm:$false -ErrorAction SilentlyContinue",
        );

        let mut leftover_dirs = vec![
            PathBuf::from(&prog_data).join("Microsoft OneDrive"),
            PathBuf::from(format!("{}\\OneDriveTemp", sys_drive)),
            PathBuf::from(&prog_files).join("Microsoft OneDrive"),
            PathBuf::from(&prog_files_x86).join("Microsoft OneDrive"),
            PathBuf::from(format!(
                "{}\\Users\\Default\\AppData\\Local\\Microsoft\\OneDrive",
                sys_drive
            )),
        ];
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            leftover_dirs.push(PathBuf::from(local_app).join("Microsoft\\OneDrive"));
        }
        for dir in leftover_dirs {
            if dir.exists() {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }

        let mut shortcut_files = vec![PathBuf::from(format!(
            "{}\\Users\\Default\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\OneDrive.lnk",
            sys_drive
        ))];
        if let Ok(app_data) = std::env::var("APPDATA") {
            shortcut_files.push(
                PathBuf::from(app_data)
                    .join("Microsoft\\Windows\\Start Menu\\Programs\\OneDrive.lnk"),
            );
        }
        for lnk in shortcut_files {
            if lnk.exists() {
                let _ = std::fs::remove_file(&lnk);
            }
        }

        let ntuser_path = format!("{}\\Users\\Default\\NTUSER.DAT", sys_drive);
        if let Ok(load_out) = run_hidden(
            "reg.exe",
            &["load", "HKU\\OverloadDefaultTemp", &ntuser_path],
        ) {
            if load_out.success {
                let _ = run_hidden(
                    "reg.exe",
                    &[
                        "delete",
                        "HKU\\OverloadDefaultTemp\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                        "/v",
                        "OneDriveSetup",
                        "/f",
                    ],
                );
                let _ = run_hidden(
                    "reg.exe",
                    &[
                        "delete",
                        "HKU\\OverloadDefaultTemp\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                        "/v",
                        "OneDrive",
                        "/f",
                    ],
                );
                let _ = run_hidden("reg.exe", &["unload", "HKU\\OverloadDefaultTemp"]);
            }
        }

        write_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC", 1)?;
        write_dword(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSync", 1)?;
        write_dword(Hive::Hkcu, ONEDRIVE_CLSID, "System.IsPinnedToNameSpaceTree", 0)?;
        write_dword(
            Hive::Hkcu,
            ONEDRIVE_CLSID_WOW,
            "System.IsPinnedToNameSpaceTree",
            0,
        )?;
        let _ = delete_reg_value(Hive::Hkcu, USER_RUN_KEY, "OneDrive");
        let _ = delete_reg_value(Hive::Hklm, MACHINE_RUN_KEY, "OneDrive");
        let _ = delete_reg_tree(Hive::Hkcu, "Software\\Microsoft\\OneDrive");

        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSyncNGSC")?;
        delete_reg_value(Hive::Hklm, POLICY_ONEDRIVE, "DisableFileSync")?;
        write_dword(Hive::Hkcu, ONEDRIVE_CLSID, "System.IsPinnedToNameSpaceTree", 1)?;
        write_dword(
            Hive::Hkcu,
            ONEDRIVE_CLSID_WOW,
            "System.IsPinnedToNameSpaceTree",
            1,
        )?;
        spawn_onedrive_reinstall();
        Ok(String::new())
    }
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
        backup.record_if_absent("disable_edge_background", bk);
        write_dword(Hive::Hklm, POLICY_EDGE, "StartupBoostEnabled", 0)?;
        write_dword(Hive::Hklm, POLICY_EDGE, "BackgroundModeEnabled", 0)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_EDGE, "StartupBoostEnabled")?;
        delete_reg_value(Hive::Hklm, POLICY_EDGE, "BackgroundModeEnabled")?;
        Ok(String::new())
    }
}

pub fn installed_bloatware_names() -> Vec<String> {
    let list_ps = CURATED_BLOATWARE
        .iter()
        .map(|s| format!("'{}'", s))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$ErrorActionPreference = 'SilentlyContinue'; [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; $names=@({}); [void][Windows.Management.Deployment.PackageManager, Windows.Management.Deployment, ContentType = WindowsRuntime]; $pm = New-Object Windows.Management.Deployment.PackageManager; Get-AppxPackage -AllUsers | Where-Object {{ $names -contains $_.Name }} | Sort-Object Name -Unique | ForEach-Object {{ $d = $null; try {{ $p = $pm.FindPackagesForUser('', $_.PackageFamilyName) | Select-Object -First 1; if (-not $p) {{ $p = $pm.FindPackages($_.PackageFamilyName) | Select-Object -First 1 }}; if ($p) {{ $d = $p.DisplayName }} }} catch {{}}; if ([string]::IsNullOrWhiteSpace($d) -or $d -like 'ms-resource:*') {{ $d = $_.Name }}; $d }}",
        list_ps
    );
    let mut names: Vec<String> = run_powershell(&script)
        .map(|o| {
            o.stdout
                .lines()
                .map(|l| l.trim_start_matches('\u{feff}').trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

pub fn remove_bloatware_appx() -> Result<String, String> {
    let list_ps = CURATED_BLOATWARE
        .iter()
        .map(|s| format!("'{}'", s))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$names=@({}); $removed=0; foreach($n in $names){{ $pkgs=Get-AppxPackage -AllUsers -Name $n -ErrorAction SilentlyContinue; foreach($p in $pkgs){{ Remove-AppxPackage -Package $p.PackageFullName -AllUsers -ErrorAction SilentlyContinue; $removed++ }}; Get-AppxProvisionedPackage -Online | Where-Object {{ $_.DisplayName -eq $n }} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null }}; Write-Output $removed",
        list_ps
    );
    let out = run_powershell(&script)?;
    if out.success {
        let count = out.stdout.trim().parse::<usize>().unwrap_or(0);
        Ok(format!("{}", count))
    } else {
        Err(if out.stderr.is_empty() {
            "Appx removal failed".to_string()
        } else {
            out.stderr
        })
    }
}
