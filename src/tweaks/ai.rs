use super::debloat::AppxError;
use super::TweakIssue;
use crate::backup::{BackupStore, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, read_dword, run_powershell, snapshot_dword, write_dword, Hive,
};

const POLICY_AI: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI";
const POLICY_COPILOT: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsCopilot";
const POLICY_EDGE: &str = "SOFTWARE\\Policies\\Microsoft\\Edge";

fn copilot_policy_set() -> bool {
    let policy_new = read_dword(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp") == Some(1);
    let policy_old = read_dword(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot") == Some(1);
    policy_new || policy_old
}

fn checked_powershell(script: &str) -> Result<String, String> {
    checked_output(run_powershell(script)?)
}

fn checked_output(output: crate::system::exec::CmdOutput) -> Result<String, String> {
    if output.success {
        Ok(output.stdout.trim().to_string())
    } else if !output.stderr.is_empty() {
        Err(output.stderr)
    } else {
        Err(output.stdout)
    }
}

fn copilot_present() -> Result<bool, AppxError> {
    let inventory = super::debloat::inspect_appx_packages(
        &["Microsoft.Copilot"], super::debloat::AppxScope::AllUsers, true
    )
    .map_err(|_| AppxError::InventoryFailed)?;
    if !inventory.provisioned_checked {
        return Err(AppxError::ProvisionedCheckFailed);
    }
    Ok(inventory.packages.iter().any(|pkg| pkg.installed || pkg.provisioned))
}

pub fn copilot_status() -> super::TweakStatus {
    copilot_inventory_status(copilot_present().ok())
}

pub(super) fn copilot_inventory_status(present: Option<bool>) -> super::TweakStatus {
    use super::TweakStatus;
    match (present, copilot_policy_set()) {
        (Some(false), true) => TweakStatus::On,
        (Some(false), false) => TweakStatus::Absent,
        (Some(true), true) => TweakStatus::Partial,
        (Some(true), false) => TweakStatus::Off,
        (None, _) => TweakStatus::Unverified,
    }
}

pub fn set_remove_copilot(enable: bool, backup: &mut BackupStore) -> Result<String, TweakIssue> {
    if enable {
        let mut bk = TweakBackup::default();
        for (hive, path, name) in [
            (Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp"),
            (Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp"),
            (Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot"),
            (Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot"),
        ] {
            bk.registry.push(RegBackupEntry {
                hive,
                path: path.to_string(),
                name: name.to_string(),
                original: snapshot_dword(hive, path, name),
            });
        }
        backup.record_if_absent("remove_copilot", bk)?;

        write_dword(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp", 1)?;
        write_dword(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot", 1)?;
        write_dword(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot", 1)?;

        if copilot_present().map_err(TweakIssue::Appx)? {
            super::debloat::remove_appx_packages(&super::debloat::AppxRemovalRequest {
                package_ids: vec!["Microsoft.Copilot".into()],
                scope: super::debloat::AppxScope::AllUsers,
                deprovision: true,
            })
            .map_err(TweakIssue::Appx)?;
            if copilot_present().map_err(TweakIssue::Appx)? {
                return Err(TweakIssue::CopilotRemains);
            }
        }
        Ok("Copilot disabled and packages purged".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp")?;
        delete_reg_value(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot")?;
        delete_reg_value(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot")?;
        Ok("Copilot policies restored".to_string())
    }
}

#[derive(PartialEq, Eq)]
enum RecallState {
    Absent,
    Enabled,
    Disabled,
    Pending,
}

fn recall_state() -> Result<RecallState, String> {
    let script = r#"$ErrorActionPreference = 'Stop'
$feature = Get-WindowsOptionalFeature -Online | Where-Object FeatureName -eq 'Recall' | Select-Object -First 1
if ($feature) { [string]$feature.State } else { 'Absent' }"#;
    let output = crate::system::exec::run_hidden_timeout(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
        std::time::Duration::from_secs(30),
    ).map_err(|err| err.to_string())?;
    let result = checked_output(output)?;
    match result.as_str() {
        "Absent" => Ok(RecallState::Absent),
        "Enabled" => Ok(RecallState::Enabled),
        "Disabled" | "DisabledWithPayloadRemoved" => Ok(RecallState::Disabled),
        "EnablePending" | "DisablePending" => Ok(RecallState::Pending),
        _ => Err(format!("Recall: {result}")),
    }
}

fn recall_policies() -> [bool; 3] {
    [
        read_dword(Hive::Hklm, POLICY_AI, "AllowRecallEnablement") == Some(0),
        read_dword(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis") == Some(1),
        read_dword(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis") == Some(1),
    ]
}

pub fn recall_status() -> super::TweakStatus {
    use super::TweakStatus;
    let policy_set = recall_policies().into_iter().any(|set| set);
    match recall_state() {
        Ok(RecallState::Absent) => TweakStatus::Unavailable,
        Ok(RecallState::Disabled) if policy_set => TweakStatus::On,
        Ok(RecallState::Disabled) => TweakStatus::Absent,
        Ok(RecallState::Enabled) if policy_set => TweakStatus::Partial,
        Ok(RecallState::Enabled) => TweakStatus::Off,
        Ok(RecallState::Pending) => TweakStatus::RestartNeeded,
        Err(_) => TweakStatus::Unverified,
    }
}

pub fn restore_recall_feature(was_enabled: Option<bool>) -> Result<(), String> {
    if was_enabled == Some(true) && recall_state()? != RecallState::Enabled {
        checked_powershell("$ErrorActionPreference = 'Stop'; Enable-WindowsOptionalFeature -Online -FeatureName Recall -NoRestart | Out-Null")?;
    }
    Ok(())
}

pub fn set_disable_recall(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let before = recall_state()?;
        if before == RecallState::Absent || before == RecallState::Pending {
            return Err("Recall is unavailable or requires a restart".into());
        }
        let mut bk = TweakBackup::default();
        bk.recall_was_enabled = Some(before == RecallState::Enabled);
        for (hive, name) in [
            (Hive::Hklm, "AllowRecallEnablement"),
            (Hive::Hklm, "DisableAIDataAnalysis"),
            (Hive::Hkcu, "DisableAIDataAnalysis"),
        ] {
            bk.registry.push(RegBackupEntry {
                hive,
                path: POLICY_AI.to_string(),
                name: name.to_string(),
                original: snapshot_dword(hive, POLICY_AI, name),
            });
        }
        backup.record_if_absent("disable_recall", bk)?;

        write_dword(Hive::Hklm, POLICY_AI, "AllowRecallEnablement", 0)?;
        write_dword(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis", 1)?;
        if before == RecallState::Enabled {
            checked_powershell("$ErrorActionPreference = 'Stop'; Disable-WindowsOptionalFeature -Online -FeatureName Recall -NoRestart | Out-Null")?;
        }
        Ok("Recall disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "AllowRecallEnablement")?;
        delete_reg_value(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis")?;
        Ok("Recall policies restored".to_string())
    }
}

pub fn detect_disable_click_to_do() -> bool {
    read_dword(Hive::Hklm, POLICY_AI, "DisableClickToDo") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_AI, "DisableClickToDo") == Some(1)
}

pub fn set_disable_click_to_do(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for hive in [Hive::Hklm, Hive::Hkcu] {
            bk.registry.push(RegBackupEntry {
                hive,
                path: POLICY_AI.to_string(),
                name: "DisableClickToDo".to_string(),
                original: snapshot_dword(hive, POLICY_AI, "DisableClickToDo"),
            });
        }
        backup.record_if_absent("disable_click_to_do", bk)?;
        write_dword(Hive::Hklm, POLICY_AI, "DisableClickToDo", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "DisableClickToDo", 1)?;
        Ok("Click to Do disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "DisableClickToDo")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "DisableClickToDo")?;
        Ok("Click to Do restored".to_string())
    }
}

const EDGE_COPILOT_POLICIES: &[&str] = &["HubsSidebarEnabled", "Microsoft365CopilotChatIconEnabled"];

pub fn detect_disable_edge_copilot() -> bool {
    EDGE_COPILOT_POLICIES
        .iter()
        .all(|name| read_dword(Hive::Hklm, POLICY_EDGE, name) == Some(0))
}

pub fn set_disable_edge_copilot(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        for &name in EDGE_COPILOT_POLICIES {
            bk.registry.push(RegBackupEntry {
                hive: Hive::Hklm,
                path: POLICY_EDGE.to_string(),
                name: name.to_string(),
                original: snapshot_dword(Hive::Hklm, POLICY_EDGE, name),
            });
        }
        backup.record_if_absent("disable_edge_copilot", bk.clone())?;
        if let Some(previous) = backup.entries.get("disable_edge_copilot").cloned() {
            let mut entry = previous.clone();
            for reg in bk.registry {
                if !entry.registry.iter().any(|r| r.hive == reg.hive && r.path == reg.path && r.name == reg.name) {
                    entry.registry.push(reg);
                }
            }
            if entry.registry.len() != previous.registry.len() {
                backup.entries.insert("disable_edge_copilot".to_string(), entry);
                if let Err(err) = backup.save() {
                    backup.entries.insert("disable_edge_copilot".to_string(), previous);
                    return Err(err);
                }
            }
        }
        for &name in EDGE_COPILOT_POLICIES {
            write_dword(Hive::Hklm, POLICY_EDGE, name, 0)?;
        }
        Ok("Edge Copilot sidebar disabled".to_string())
    } else {
        for &name in EDGE_COPILOT_POLICIES {
            delete_reg_value(Hive::Hklm, POLICY_EDGE, name)?;
        }
        Ok("Edge Copilot policy restored".to_string())
    }
}
