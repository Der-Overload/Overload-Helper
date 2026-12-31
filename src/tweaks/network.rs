use super::ActionIssue;
use crate::backup::{BackupStore, DnsBackupEntry, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, read_dword, run_powershell_timeout, run_process, snapshot_dword, write_dword,
    CmdOutput, Hive, RunError,
};
use std::net::{Ipv4Addr, SocketAddrV6};
use std::time::Duration;

const NETWORK_COMMAND_TIMEOUT: Duration = Duration::from_secs(120);

const DELIVERY_OPT: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization";
pub const DNS_BACKUP_KEY: &str = "dns_servers";
const ACTIVE_ADAPTERS: &str = "Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface -eq $true }";
const DNS_HELPERS: &str = r#"$ErrorActionPreference = 'Stop'
function Get-DnsFamily($adapter, $family) {
  $client = @(Get-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -AddressFamily $family)
  if ($client.Count -ne 1 -or $client[0].InterfaceIndex -ne $adapter.ifIndex) { throw 'DNS family unavailable' }
  $client[0]
}
function Read-StaticDns($adapter, $family) {
  $client = Get-DnsFamily $adapter $family
  $protocol = if ($family -eq 'IPv4') { 'Tcpip' } else { 'Tcpip6' }
  $path = 'HKLM:\SYSTEM\CurrentControlSet\Services\' + $protocol + '\Parameters\Interfaces\' + ([guid]$adapter.InterfaceGuid).ToString('B')
  $key = Get-Item -LiteralPath $path
  $raw = $key.GetValue('NameServer', '')
  if ($raw -isnot [string]) { throw 'Invalid DNS configuration' }
  $manual = @($raw -split '[,\s]+' | Where-Object { $_ })
  if ($manual.Count -and (([ipaddress[]]$manual -join ',') -ne ([ipaddress[]]$client.ServerAddresses -join ','))) {
    throw 'DNS server addresses do not match'
  }
  $manual
}
function Read-DnsSnapshot($adapters) {
  $result = @(foreach ($adapter in $adapters) {
    [pscustomobject]@{
      interface_guid = ([guid]$adapter.InterfaceGuid).ToString('B')
      ipv4 = @(Read-StaticDns $adapter 'IPv4')
      ipv6 = @(Read-StaticDns $adapter 'IPv6')
    }
  })
  ConvertTo-Json -InputObject $result -Depth 4 -Compress
}"#;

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

fn dns_output(result: Result<CmdOutput, RunError>) -> Result<String, String> {
    let out = result.map_err(|e| e.to_string())?;
    if !out.stderr.is_empty() {
        return Err(out.stderr);
    }
    if !out.success || out.stdout.trim().is_empty() {
        return Err("DNS query failed".to_string());
    }
    Ok(out.stdout)
}

fn dns_display(result: Result<CmdOutput, RunError>) -> String {
    let Ok(output) = dns_output(result) else {
        return String::new();
    };
    let mut addresses = Vec::new();
    for line in output.lines().map(str::trim) {
        if line.parse::<Ipv4Addr>().is_err() {
            return String::new();
        }
        if !addresses.contains(&line) {
            addresses.push(line);
        }
    }
    addresses.join(", ")
}

pub fn detect_current_dns() -> String {
    adapter_dns().unwrap_or_else(query_dns)
}

fn adapter_dns() -> Option<String> {
    use std::mem::{size_of, MaybeUninit};
    use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetAdaptersAddresses, GetIfEntry2, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_FRIENDLY_NAME,
        GAA_FLAG_SKIP_MULTICAST, GAA_FLAG_SKIP_UNICAST, IP_ADAPTER_ADDRESSES_LH, MIB_IF_ROW2,
    };
    use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN};

    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_UNICAST | GAA_FLAG_SKIP_FRIENDLY_NAME;
    let mut bytes = 15_360u32;
    for _ in 0..3 {
        let len = (bytes as usize).div_ceil(size_of::<IP_ADAPTER_ADDRESSES_LH>());
        let mut buffer = vec![MaybeUninit::<IP_ADAPTER_ADDRESSES_LH>::uninit(); len];
        let mut ptr = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        let result = unsafe { GetAdaptersAddresses(AF_UNSPEC as u32, flags, std::ptr::null(), ptr, &mut bytes) };
        match result {
            ERROR_BUFFER_OVERFLOW if bytes > 0 && bytes <= 16 * 1024 * 1024 => continue,
            NO_ERROR => {}
            _ => return None,
        }
        let mut addresses = Vec::new();
        while let Some(adapter) = unsafe { ptr.as_ref() } {
            ptr = adapter.Next;
            if adapter.OperStatus != IfOperStatusUp {
                continue;
            }
            let mut row: MIB_IF_ROW2 = unsafe { std::mem::zeroed() };
            row.InterfaceLuid = adapter.Luid;
            if unsafe { GetIfEntry2(&mut row) } != NO_ERROR {
                return None;
            }
            if row.InterfaceAndOperStatusFlags._bitfield & 1 == 0 {
                continue;
            }
            let mut server = adapter.FirstDnsServerAddress;
            let mut has_v4 = false;
            while let Some(entry) = unsafe { server.as_ref() } {
                server = entry.Next;
                let addr = entry.Address;
                if addr.lpSockaddr.is_null() || addr.iSockaddrLength < size_of::<SOCKADDR_IN>() as i32 {
                    return None;
                }
                if unsafe { (*addr.lpSockaddr).sa_family } == AF_INET {
                    let ip = unsafe { (*addr.lpSockaddr.cast::<SOCKADDR_IN>()).sin_addr.S_un.S_addr };
                    let value = Ipv4Addr::from(ip.to_ne_bytes()).to_string();
                    has_v4 = true;
                    if !addresses.contains(&value) {
                        addresses.push(value);
                    }
                }
            }
            if !has_v4 {
                return None;
            }
        }
        return (!addresses.is_empty()).then(|| addresses.join(", "));
    }
    None
}

fn query_dns() -> String {
    let script = format!(
        r#"{DNS_HELPERS}
foreach ($a in @({ACTIVE_ADAPTERS})) {{
  $dns = Get-DnsFamily $a 'IPv4'
  if (-not $dns.ServerAddresses) {{ throw 'DNS addresses unavailable' }}
  $dns.ServerAddresses
}}"#
    );
    dns_display(run_powershell_timeout(&script, Duration::from_secs(12)))
}

fn dns_ipv6(value: &str) -> Option<SocketAddrV6> {
    format!("[{value}]:0").parse().ok()
}

fn valid_dns_entries(entries: &[DnsBackupEntry]) -> bool {
    entries.iter().enumerate().all(|(index, entry)| {
        let guid = &entry.interface_guid;
        guid.len() == 38
            && guid.bytes().enumerate().all(|(i, b)| match i {
                0 => b == b'{',
                37 => b == b'}',
                9 | 14 | 19 | 24 => b == b'-',
                _ => b.is_ascii_hexdigit(),
            })
            && !entries[..index]
                .iter()
                .any(|e| e.interface_guid.eq_ignore_ascii_case(guid))
            && entry.ipv4.iter().all(|s| s.parse::<Ipv4Addr>().is_ok())
            && entry.ipv6.iter().all(|s| dns_ipv6(s).is_some())
    })
}

fn read_dns_snapshot(script: &str) -> Result<Vec<DnsBackupEntry>, String> {
    let output = dns_output(run_powershell_timeout(script, NETWORK_COMMAND_TIMEOUT))?;
    parse_dns_snapshot(&output)
}

fn parse_dns_snapshot(output: &str) -> Result<Vec<DnsBackupEntry>, String> {
    let entries: Vec<DnsBackupEntry> = serde_json::from_str(output).map_err(|e| e.to_string())?;
    if !valid_dns_entries(&entries) {
        return Err("Invalid DNS snapshot".to_string());
    }
    Ok(entries)
}

fn snapshot_active_dns() -> Result<Vec<DnsBackupEntry>, ActionIssue> {
    let script = format!("{DNS_HELPERS}\nRead-DnsSnapshot @({ACTIVE_ADAPTERS})");
    read_dns_snapshot(&script).map_err(|_| ActionIssue::BackupFailed)
}

fn dns_matches(expected: &[DnsBackupEntry], actual: &[DnsBackupEntry]) -> bool {
    !expected.is_empty()
        && expected.len() == actual.len()
        && expected.iter().zip(actual).all(|(saved, current)| {
            saved.interface_guid.eq_ignore_ascii_case(&current.interface_guid)
                && saved.ipv4 == current.ipv4
                && saved.ipv6.len() == current.ipv6.len()
                && saved.ipv6.iter().zip(&current.ipv6)
                    .all(|(a, b)| dns_ipv6(a).is_some_and(|ip| dns_ipv6(b) == Some(ip)))
        })
}

fn remember_original_dns(backup: &mut BackupStore, snapshot: Vec<DnsBackupEntry>) -> Result<(), ActionIssue> {
    if backup.load_error().is_some() {
        return Err(ActionIssue::BackupFailed);
    }
    if snapshot.is_empty() {
        return Err(ActionIssue::NoActiveAdapter);
    }
    let previous = backup.entries.get(DNS_BACKUP_KEY).cloned();
    if previous.as_ref().is_some_and(|e| !valid_dns_entries(&e.dns)) {
        return Err(ActionIssue::BackupFailed);
    }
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

fn dns_change_script(entries: &[DnsBackupEntry], active_only: bool) -> Result<String, String> {
    if entries.is_empty() || !valid_dns_entries(entries) {
        return Err("Invalid DNS targets".to_string());
    }
    let scope = if active_only {
        ACTIVE_ADAPTERS
    } else {
        "Get-NetAdapter"
    };
    let mut script = format!("{DNS_HELPERS}\n$adapters = @({scope})\n$targets = @(\n");
    for entry in entries {
        script.push_str(&format!(
            "@{{ Guid = '{}'; IPv4 = {}; IPv6 = {} }}\n",
            entry.interface_guid,
            ps_string_array(&entry.ipv4),
            ps_string_array(&entry.ipv6)
        ));
    }
    script.push_str(")\n");
    if active_only {
        script.push_str("if ($adapters.Count -ne $targets.Count) { throw 'Active adapters changed' }\n");
    }
    script.push_str(
        r#"function Get-TargetAdapter($guid) {
  $matchesForGuid = @($adapters | Where-Object { ([guid]$_.InterfaceGuid).ToString('B') -eq $guid })
  if ($matchesForGuid.Count -ne 1) { throw 'DNS adapter unavailable' }
  $matchesForGuid[0]
}
$jobs = @(foreach ($target in $targets) {
  $adapter = Get-TargetAdapter $target.Guid
  foreach ($family in 'IPv4','IPv6') {
    @{ Client = (Get-DnsFamily $adapter $family); Servers = $target[$family] }
  }
})
foreach ($job in $jobs) {
  if ($job.Servers.Count) {
    Set-DnsClientServerAddress -InputObject $job.Client -ServerAddresses $job.Servers
  } else {
    Set-DnsClientServerAddress -InputObject $job.Client -ResetServerAddresses
  }
}
"#,
    );
    script.push_str(&format!(
        "$adapters = @({scope})\nRead-DnsSnapshot @(foreach ($target in $targets) {{ Get-TargetAdapter $target.Guid }})"
    ));
    Ok(script)
}

fn apply_dns(entries: &[DnsBackupEntry], active_only: bool) -> Result<(), String> {
    let script = dns_change_script(entries, active_only)?;
    let actual = read_dns_snapshot(&script)?;
    if !dns_matches(entries, &actual) {
        return Err("DNS change could not be verified".to_string());
    }
    let _ = flush_dns();
    Ok(())
}

pub fn restore_dns_entries(entries: &[DnsBackupEntry]) -> Result<(), String> {
    apply_dns(entries, false)
}

pub fn restore_original_dns(backup: &mut BackupStore) -> Result<String, ActionIssue> {
    if backup.load_error().is_some()
        || !backup.entries.get(DNS_BACKUP_KEY).is_some_and(|e| !e.dns.is_empty())
    {
        return Err(ActionIssue::BackupFailed);
    }
    backup
        .restore_entry(DNS_BACKUP_KEY)
        .map_err(|_| ActionIssue::DnsChangeFailed)?;
    Ok(detect_current_dns())
}

fn change_dns(v4: &[&str], v6: &[&str], backup: &mut BackupStore) -> Result<(), ActionIssue> {
    let snapshot = snapshot_active_dns()?;
    let targets: Vec<_> = snapshot
        .iter()
        .map(|entry| DnsBackupEntry {
            interface_guid: entry.interface_guid.clone(),
            ipv4: v4.iter().map(|s| s.to_string()).collect(),
            ipv6: v6.iter().map(|s| s.to_string()).collect(),
        })
        .collect();
    remember_original_dns(backup, snapshot)?;
    apply_dns(&targets, true).map_err(|_| ActionIssue::DnsChangeFailed)
}

pub fn set_dns_servers(v4: &[&str], v6: &[&str], backup: &mut BackupStore) -> Result<String, ActionIssue> {
    change_dns(v4, v6, backup)?;
    Ok(v4.join(", "))
}

pub fn reset_dns_dhcp(backup: &mut BackupStore) -> Result<String, ActionIssue> {
    change_dns(&[], &[], backup)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    const GUID: &str = "{abcde012-3456-7890-abcd-ef0123456789}";
    const OTHER_GUID: &str = "{abcdef12-3456-7890-abcd-ef0123456789}";

    fn entry(guid: &str) -> DnsBackupEntry {
        DnsBackupEntry {
            interface_guid: guid.to_string(),
            ipv4: vec!["1.1.1.1".to_string(), "1.0.0.1".to_string()],
            ipv6: vec!["2001:db8::1".to_string()],
        }
    }

    fn output(success: bool, stdout: &str, stderr: &str) -> Result<CmdOutput, RunError> {
        Ok(CmdOutput {
            success,
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
        })
    }

    #[test]
    #[ignore]
    fn live_dns_matches_windows_adapter_query() {
        let native = adapter_dns().expect("No active hardware interface with IPv4 DNS");
        let windows = query_dns();
        let normalize = |s: &str| s.split(", ").map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
        assert!(!windows.is_empty());
        assert!(normalize(&native) == normalize(&windows));
    }

    #[test]
    fn dns_detection_never_invents_dhcp_or_returns_partial_output() {
        for result in [
            Err(RunError::Timeout("powershell.exe".to_string())),
            output(false, "1.1.1.1", ""),
            output(true, "1.1.1.1", "error"),
            output(true, "1.1.1.1\ninvalid", ""),
            output(true, " ", ""),
            output(true, "DHCP", ""),
        ] {
            assert!(dns_display(result).is_empty());
        }
        assert_eq!(
            dns_display(output(true, "1.1.1.1\r\n1.1.1.1\r\n9.9.9.9", "")),
            "1.1.1.1, 9.9.9.9"
        );
    }

    #[test]
    fn missing_family_is_distinct_from_automatic_dns() {
        let missing = format!(r#"[{{"interface_guid":"{GUID}","ipv4":[]}}]"#);
        let automatic = format!(r#"[{{"interface_guid":"{GUID}","ipv4":[],"ipv6":[]}}]"#);
        assert!(parse_dns_snapshot(&missing).is_err());
        let snapshot = parse_dns_snapshot(&automatic).unwrap();
        assert!(dns_matches(&snapshot, &snapshot));
        assert!(!dns_matches(&snapshot, &[entry(GUID)]));
        assert!(!dns_matches(&[entry(GUID)], &snapshot));
    }

    #[test]
    fn restoration_requires_every_adapter_and_the_ordered_servers_of_both_families() {
        let saved = [entry(GUID), entry(OTHER_GUID)];
        assert!(!dns_matches(&saved, &saved[..1]));
        assert!(!dns_matches(&[], &[]));
        let mut current = saved.clone();
        current[0].interface_guid.make_ascii_uppercase();
        current[1].ipv6[0] = "2001:0DB8:0:0:0:0:0:1".to_string();
        assert!(dns_matches(&saved, &current));
        current[1].ipv6.clear();
        assert!(!dns_matches(&saved, &current));
        current[1] = entry(OTHER_GUID);
        current[0].ipv4.reverse();
        assert!(!dns_matches(&saved, &current));
        current[0] = entry(OTHER_GUID);
        assert!(!dns_matches(&saved, &current));
    }

    #[test]
    fn invalid_or_ambiguous_backup_cannot_generate_a_change() {
        assert!(dns_change_script(&[], false).is_err());
        assert!(dns_change_script(&[entry("invalid")], false).is_err());
        let duplicate = entry(&GUID.to_ascii_uppercase());
        assert!(dns_change_script(&[entry(GUID), duplicate], false).is_err());
        let mut wrong_family = entry(GUID);
        wrong_family.ipv4.push("::1".to_string());
        assert!(dns_change_script(&[wrong_family], false).is_err());
    }

    #[test]
    fn changes_are_limited_to_snapshotted_active_adapters_and_restore_uses_saved_guids() {
        let active = dns_change_script(&[entry(GUID)], true).unwrap();
        assert!(active.contains(ACTIVE_ADAPTERS));
        assert!(active.contains(GUID));
        assert!(!active.contains(OTHER_GUID));
        let restore = dns_change_script(&[entry(GUID), entry(OTHER_GUID)], false).unwrap();
        assert!(!restore.contains(ACTIVE_ADAPTERS));
        assert!(restore.contains(GUID) && restore.contains(OTHER_GUID));
        assert!(restore.contains("$matchesForGuid.Count -ne 1"));
        assert!(restore.contains("$client.Count -ne 1"));
        assert!(restore.contains("foreach ($family in 'IPv4','IPv6')"));
        assert!(restore.contains("Set-DnsClientServerAddress -InputObject $job.Client"));
        assert!(restore.contains("Read-DnsSnapshot @(foreach ($target in $targets)"));
    }
}
