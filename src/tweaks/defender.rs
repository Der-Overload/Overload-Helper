use crate::system::exec::run_hidden_timeout;
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ProtectionStatus {
    pub antivirus_enabled: Option<bool>,
    pub real_time_protection_enabled: Option<bool>,
    pub is_tamper_protected: Option<bool>,
}

pub fn status() -> ProtectionStatus {
    let command = "Get-MpComputerStatus -ErrorAction Stop | Select-Object AntivirusEnabled, RealTimeProtectionEnabled, IsTamperProtected | ConvertTo-Json -Compress";
    run_hidden_timeout(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", command],
        Duration::from_secs(10),
    )
    .ok()
    .filter(|out| out.success)
    .and_then(|out| serde_json::from_str(out.stdout.trim()).ok())
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_fields_never_appear_disabled_or_enabled() {
        let state: ProtectionStatus = serde_json::from_str(
            r#"{"AntivirusEnabled":true,"RealTimeProtectionEnabled":false}"#,
        ).unwrap();
        assert_eq!(state.antivirus_enabled, Some(true));
        assert_eq!(state.real_time_protection_enabled, Some(false));
        assert_eq!(state.is_tamper_protected, None);
    }
}
