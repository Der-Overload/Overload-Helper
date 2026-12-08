use crate::backup::{BackupStore, RegBackupEntry, TweakBackup};
use crate::system::exec::{
    delete_reg_value, read_dword, run_hidden, run_powershell, snapshot_dword, write_dword, Hive,
};

const POLICY_AI: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI";
const POLICY_COPILOT: &str = "SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsCopilot";
const POLICY_EDGE: &str = "SOFTWARE\\Policies\\Microsoft\\Edge";

pub fn detect_remove_copilot() -> bool {
    let policy_new = read_dword(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp") == Some(1);
    let policy_old = read_dword(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot") == Some(1);
    policy_new || policy_old
}

pub fn set_remove_copilot(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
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
        backup.record_if_absent("remove_copilot", bk);

        write_dword(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp", 1)?;
        write_dword(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot", 1)?;
        write_dword(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot", 1)?;

        let _ = run_powershell(
            "Get-AppxPackage -AllUsers *Microsoft.Copilot* | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like '*Copilot*' } | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue",
        );
        Ok("Copilot disabled and packages purged".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "RemoveMicrosoftCopilotApp")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "RemoveMicrosoftCopilotApp")?;
        delete_reg_value(Hive::Hklm, POLICY_COPILOT, "TurnOffWindowsCopilot")?;
        delete_reg_value(Hive::Hkcu, POLICY_COPILOT, "TurnOffWindowsCopilot")?;
        Ok("Copilot policies restored".to_string())
    }
}

pub fn detect_disable_recall() -> bool {
    read_dword(Hive::Hklm, POLICY_AI, "AllowRecallEnablement") == Some(0)
        || read_dword(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis") == Some(1)
        || read_dword(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis") == Some(1)
}

pub fn set_disable_recall(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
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
        backup.record_if_absent("disable_recall", bk);

        write_dword(Hive::Hklm, POLICY_AI, "AllowRecallEnablement", 0)?;
        write_dword(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis", 1)?;
        let _ = run_hidden(
            "dism.exe",
            &["/Online", "/Disable-Feature", "/FeatureName:Recall", "/NoRestart"],
        );
        Ok("Recall disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "AllowRecallEnablement")?;
        delete_reg_value(Hive::Hklm, POLICY_AI, "DisableAIDataAnalysis")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "DisableAIDataAnalysis")?;
        let _ = run_hidden(
            "dism.exe",
            &["/Online", "/Enable-Feature", "/FeatureName:Recall", "/NoRestart"],
        );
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
        backup.record_if_absent("disable_click_to_do", bk);
        write_dword(Hive::Hklm, POLICY_AI, "DisableClickToDo", 1)?;
        write_dword(Hive::Hkcu, POLICY_AI, "DisableClickToDo", 1)?;
        Ok("Click to Do disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_AI, "DisableClickToDo")?;
        delete_reg_value(Hive::Hkcu, POLICY_AI, "DisableClickToDo")?;
        Ok("Click to Do restored".to_string())
    }
}

pub fn detect_disable_edge_copilot() -> bool {
    read_dword(Hive::Hklm, POLICY_EDGE, "HubsSidebarEnabled") == Some(0)
}

pub fn set_disable_edge_copilot(enable: bool, backup: &mut BackupStore) -> Result<String, String> {
    if enable {
        let mut bk = TweakBackup::default();
        bk.registry.push(RegBackupEntry {
            hive: Hive::Hklm,
            path: POLICY_EDGE.to_string(),
            name: "HubsSidebarEnabled".to_string(),
            original: snapshot_dword(Hive::Hklm, POLICY_EDGE, "HubsSidebarEnabled"),
        });
        backup.record_if_absent("disable_edge_copilot", bk);
        write_dword(Hive::Hklm, POLICY_EDGE, "HubsSidebarEnabled", 0)?;
        Ok("Edge Copilot sidebar disabled".to_string())
    } else {
        delete_reg_value(Hive::Hklm, POLICY_EDGE, "HubsSidebarEnabled")?;
        Ok("Edge Copilot policy restored".to_string())
    }
}
