use crate::config::AppSettings;
use crate::system::exec::{
    restore_reg_snapshot, restore_registry_sddl, set_protected_service_start, set_service_start,
    set_task_enabled, start_service, Hive, RegValueSnapshot,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegBackupEntry {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub original: RegValueSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceBackupEntry {
    pub name: String,
    pub original_start: u32,
    pub original_sddl: Option<String>,
    pub protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskBackupEntry {
    pub path: String,
    pub originally_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsBackupEntry {
    pub interface_guid: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TweakBackup {
    pub registry: Vec<RegBackupEntry>,
    pub services: Vec<ServiceBackupEntry>,
    pub tasks: Vec<TaskBackupEntry>,
    pub original_power_guid: Option<String>,
    #[serde(default)]
    pub dns: Vec<DnsBackupEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BackupStore {
    pub entries: BTreeMap<String, TweakBackup>,
}

impl BackupStore {
    pub fn backup_path() -> PathBuf {
        AppSettings::app_data_dir().join("backup.json")
    }

    pub fn load() -> Self {
        let path = Self::backup_path();
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = AppSettings::app_data_dir();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = Self::backup_path();
        let tmp = dir.join("backup.json.tmp");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    pub fn record_if_absent(&mut self, tweak_key: &str, backup: TweakBackup) {
        if !self.entries.contains_key(tweak_key) {
            self.entries.insert(tweak_key.to_string(), backup);
            let _ = self.save();
        }
    }

    pub fn has_backup(&self, tweak_key: &str) -> bool {
        self.entries.contains_key(tweak_key)
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn restore_entry(&mut self, tweak_key: &str) -> Result<bool, String> {
        let Some(entry) = self.entries.get(tweak_key).cloned() else {
            return Ok(false);
        };

        let mut errors = Vec::new();

        for reg in &entry.registry {
            if let Err(e) = restore_reg_snapshot(reg.hive, &reg.path, &reg.name, &reg.original) {
                errors.push(e);
            }
        }

        for svc in &entry.services {
            if svc.protected {
                if let Err(e) = set_protected_service_start(&svc.name, svc.original_start) {
                    errors.push(e);
                }
                if let Some(ref sddl) = svc.original_sddl {
                    let sub = format!("SYSTEM\\CurrentControlSet\\Services\\{}", svc.name);
                    if let Err(e) = restore_registry_sddl(&sub, sddl) {
                        errors.push(e);
                    }
                }
            } else if let Err(e) = set_service_start(&svc.name, svc.original_start) {
                errors.push(e);
            }
            if svc.original_start == 2 {
                start_service(&svc.name);
            }
        }

        for task in &entry.tasks {
            if let Err(e) = set_task_enabled(&task.path, task.originally_enabled) {
                errors.push(e);
            }
        }

        if let Some(ref guid) = entry.original_power_guid {
            let _ = crate::system::exec::run_hidden("powercfg.exe", &["/setactive", guid]);
        }

        if !entry.dns.is_empty() {
            if let Err(e) = crate::tweaks::network::restore_dns_entries(&entry.dns) {
                errors.push(e);
            }
        }

        if errors.is_empty() {
            self.entries.remove(tweak_key);
            let _ = self.save();
            Ok(true)
        } else {
            Err(errors.join("; "))
        }
    }
}
