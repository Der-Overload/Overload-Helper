use crate::backup::{BackupStore, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, read_dword, run_hidden, run_powershell, snapshot_dword, write_dword, Hive,
};

const DELIVERY_OPT: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization";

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
        backup.record_if_absent("disable_delivery_opt_p2p", bk);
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

pub fn set_dns_servers(v4: &[&str], v6: &[&str]) -> Result<String, String> {
    let all_quoted = v4
        .iter()
        .chain(v6.iter())
        .map(|s| format!("'{}'", s))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$adapters = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true }}; if (-not $adapters) {{ throw 'No active adapter' }}; foreach ($a in $adapters) {{ Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses @({}) }}",
        all_quoted
    );
    let out = run_powershell(&script)?;
    if out.success {
        let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
        Ok(v4.join(", "))
    } else {
        Err(if out.stderr.is_empty() {
            "DNS update failed".to_string()
        } else {
            out.stderr
        })
    }
}

pub fn reset_dns_dhcp() -> Result<String, String> {
    let script = "$adapters = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true }; foreach ($a in $adapters) { Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses }";
    let out = run_powershell(script)?;
    if out.success {
        let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
        Ok("DHCP".to_string())
    } else {
        Err(out.stderr)
    }
}

pub fn flush_dns() -> Result<String, String> {
    let out = run_hidden("ipconfig.exe", &["/flushdns"])?;
    if out.success {
        Ok(String::new())
    } else {
        Err(out.stderr)
    }
}

pub fn reset_network_stack() -> Result<String, String> {
    let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
    let w = run_hidden("netsh.exe", &["winsock", "reset"])?;
    let i = run_hidden("netsh.exe", &["int", "ip", "reset"])?;
    if w.success && i.success {
        Ok(String::new())
    } else {
        Err(format!("{} {}", w.stderr, i.stderr).trim().to_string())
    }
}
