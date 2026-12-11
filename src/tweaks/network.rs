use super::ActionIssue;
use crate::backup::{BackupStore, DnsBackupEntry, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, read_dword, read_string, run_hidden, run_powershell, run_process,
    snapshot_dword, write_dword, Hive, RunError,
};
use std::time::Duration;

const NETWORK_COMMAND_TIMEOUT: Duration = Duration::from_secs(120);

const DELIVERY_OPT: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization";
const TCPIP_INTERFACES: &str = "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces";
const TCPIP6_INTERFACES: &str = "SYSTEM\\CurrentControlSet\\Services\\Tcpip6\\Parameters\\Interfaces";
pub const DNS_BACKUP_KEY: &str = "dns_servers";

pub fn detect_delivery_opt_p2p_disabled() -> bool {
    matches!(
        read_dword(Hive::Hklm, DELIVERY_OPT, "DODownloadMode"),
        Some(0) | Some(99)
    )
}

pub fn set_delivery_opt_p2p_disabled(
    enable: bool,
    backup: &mut BackupStore,
) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: DELIVERY_OPT.to_string(),
            name: "DODownloadMode".to_string(),
            original: snapshot_dword(Hive::Hklm, DELIVERY_OPT, "DODownloadMode"),
        });
        backup.record_if_absent("disable_delivery_opt_p2p", bk)?;
        write_dword(Hive::Hklm, DELIVERY_OPT, "DODownloadMode", 0)?;
        Ok(String::new())
    } else {
        delete_reg_value(Hive::Hklm, DELIVERY_OPT, "DODownloadMode")?;
        Ok(String::new())
    }
}

pub fn detect_current_dns() -> String {
    let script = "$a = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true } | Select-Object -First 1; if ($a) { $d = (Get-DnsClientServerAddress -InterfaceIndex $a.ifIndex -AddressFamily IPv4).ServerAddresses; if ($d) { $d -join ', ' } else { 'DHCP' } } else { 'DHCP' }";
    run_powershell(script)
        .ok()
        .map(|o| {
            let s = o.stdout.trim().to_string();
            if s.is_empty() {
                "DHCP".to_string()
            } else {
                s
            }
        })
        .unwrap_or_else(|| "DHCP".to_string())
}

fn static_dns_servers(interfaces_root: &str, guid: &str) -> Vec<String> {
    read_string(Hive::Hklm, &format!("{}\\{}", interfaces_root, guid), "NameServer")
        .map(|raw| {
            raw.split(|c: char| c == ',' || c.is_whitespace())
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn snapshot_active_dns() -> Vec<DnsBackupEntry> {
    let script = "Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true } | ForEach-Object { $_.InterfaceGuid }";
    let Ok(out) = run_powershell(script) else {
        return Vec::new();
    };
    out.stdout
        .lines()
        .map(str::trim)
        .filter(|line| line.len() == 38 && line.starts_with('{') && line.ends_with('}'))
        .map(|guid| DnsBackupEntry {
            interface_guid: guid.to_string(),
            ipv4: static_dns_servers(TCPIP_INTERFACES, guid),
            ipv6: static_dns_servers(TCPIP6_INTERFACES, guid),
        })
        .collect()
}

fn remember_original_dns(backup: &mut BackupStore, snapshot: Vec<DnsBackupEntry>) -> Result<(), ActionIssue> {
    if backup.load_error().is_some() {
        return Err(ActionIssue::BackupFailed);
    }
    if snapshot.is_empty() {
        return Err(ActionIssue::NoActiveAdapter);
    }
    let previous = backup.entries.get(DNS_BACKUP_KEY).cloned();
    let entry = backup.entries.entry(DNS_BACKUP_KEY.to_string()).or_default();
    let mut changed = false;
    for item in snapshot {
        let known = entry
            .dns
            .iter()
            .any(|e| e.interface_guid.eq_ignore_ascii_case(&item.interface_guid));
        if !known {
            entry.dns.push(item);
            changed = true;
        }
    }
    if changed {
        if backup.save().is_err() {
            if let Some(previous) = previous {
                backup.entries.insert(DNS_BACKUP_KEY.to_string(), previous);
            } else {
                backup.entries.remove(DNS_BACKUP_KEY);
            }
            return Err(ActionIssue::BackupFailed);
        }
    }
    Ok(())
}

fn ps_string_array(values: &[String]) -> String {
    let quoted = values
        .iter()
        .map(|v| format!("'{}'", v.replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(",");
    format!("@({})", quoted)
}

pub fn restore_dns_entries(entries: &[DnsBackupEntry]) -> Result<(), String> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut script = String::from(
        "$ErrorActionPreference = 'Stop'; function Restore-Dns([string]$Guid, [string]$Family, [string[]]$Servers) { $a = Get-NetAdapter | Where-Object { $_.InterfaceGuid -eq $Guid } | Select-Object -First 1; if (-not $a) { return }; $c = Get-DnsClientServerAddress -InterfaceIndex $a.ifIndex -AddressFamily $Family -ErrorAction SilentlyContinue; if (-not $c) { return }; if ($Servers.Count -gt 0) { $c | Set-DnsClientServerAddress -ServerAddresses $Servers } else { $c | Set-DnsClientServerAddress -ResetServerAddresses } }; ",
    );
    for entry in entries {
        let guid = entry.interface_guid.replace('\'', "''");
        script.push_str(&format!(
            "Restore-Dns '{}' 'IPv4' {}; Restore-Dns '{}' 'IPv6' {}; ",
            guid,
            ps_string_array(&entry.ipv4),
            guid,
            ps_string_array(&entry.ipv6)
        ));
    }
    let out = run_powershell(&script)?;
    if out.success {
        let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
        Ok(())
    } else {
        Err(if out.stderr.is_empty() {
            "DNS restore failed".to_string()
        } else {
            out.stderr
        })
    }
}

pub fn restore_original_dns(backup: &mut BackupStore) -> Result<String, ActionIssue> {
    if backup.load_error().is_some() {
        return Err(ActionIssue::BackupFailed);
    }
    if !backup.has_backup(DNS_BACKUP_KEY) {
        return Ok(detect_current_dns());
    }
    backup
        .restore_entry(DNS_BACKUP_KEY)
        .map_err(|_| ActionIssue::DnsChangeFailed)?;
    Ok(detect_current_dns())
}

fn change_dns(script: &str) -> Result<(), ActionIssue> {
    match run_powershell(script) {
        Ok(out) if out.success => {
            let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
            Ok(())
        }
        _ => Err(ActionIssue::DnsChangeFailed),
    }
}

pub fn set_dns_servers(v4: &[&str], v6: &[&str], backup: &mut BackupStore) -> Result<String, ActionIssue> {
    remember_original_dns(backup, snapshot_active_dns())?;
    let all_quoted = v4
        .iter()
        .chain(v6.iter())
        .map(|s| format!("'{}'", s))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $adapters = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true }}; if (-not $adapters) {{ throw 'No active adapter' }}; foreach ($a in $adapters) {{ Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses @({}) }}",
        all_quoted
    );
    change_dns(&script)?;
    Ok(v4.join(", "))
}

pub fn reset_dns_dhcp(backup: &mut BackupStore) -> Result<String, ActionIssue> {
    remember_original_dns(backup, snapshot_active_dns())?;
    let script = "$ErrorActionPreference = 'Stop'; $adapters = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true }; if (-not $adapters) { throw 'No active adapter' }; foreach ($a in $adapters) { Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses }";
    change_dns(script)?;
    Ok("DHCP".to_string())
}

fn network_command(program: &str, args: &[&str], failure: ActionIssue) -> Result<(), ActionIssue> {
    match run_process(program, args, false, NETWORK_COMMAND_TIMEOUT, None) {
        Ok((0, _)) => Ok(()),
        Ok(_) | Err(RunError::Start(..)) | Err(RunError::Wait(..)) => Err(failure),
        Err(RunError::Timeout(_)) | Err(RunError::Cancelled(_)) => Err(ActionIssue::Timeout),
    }
}

pub fn flush_dns() -> Result<String, ActionIssue> {
    network_command("ipconfig.exe", &["/flushdns"], ActionIssue::DnsFlushFailed)?;
    Ok(String::new())
}

pub fn reset_network_stack() -> Result<String, ActionIssue> {
    let _ = network_command("ipconfig.exe", &["/flushdns"], ActionIssue::DnsFlushFailed);
    let winsock = network_command("netsh.exe", &["winsock", "reset"], ActionIssue::NetworkResetFailed);
    let ip = network_command("netsh.exe", &["int", "ip", "reset"], ActionIssue::NetworkResetFailed);
    winsock?;
    ip?;
    Ok(String::new())
}
