use crate::i18n::Language;
use crate::tweaks::Category;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Auto,
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: Language,
    pub theme_mode: ThemeMode,
    pub active_category: Category,
    #[serde(default)]
    pub drivers_show_current: bool,
    #[serde(default)]
    pub apps_section: AppsSection,
    #[serde(default)]
    pub factory_all_users: bool,
    #[serde(default)]
    pub factory_deprovision: bool,
    #[serde(default)]
    pub factory_removals: BTreeMap<String, FactoryRemoval>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct FactoryRemoval {
    pub name: String,
    pub uninstalled_from_all_users: bool,
    pub deprovisioned: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppsSection {
    #[default]
    Installed,
    Startup,
    Factory,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::PtBr,
            theme_mode: ThemeMode::Auto,
            active_category: Category::Overview,
            drivers_show_current: false,
            apps_section: AppsSection::Installed,
            factory_all_users: false,
            factory_deprovision: false,
            factory_removals: BTreeMap::new(),
        }
    }
}

impl AppSettings {
    pub fn app_data_dir() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("OverloadOptimizer")
    }

    pub fn settings_path() -> PathBuf {
        Self::app_data_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let dir = Self::app_data_dir();
        let _ = fs::create_dir_all(&dir);
        let path = Self::settings_path();
        let tmp = dir.join("settings.json.tmp");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileExport {
    pub app: String,
    pub version: String,
    pub tweaks: BTreeMap<String, bool>,
}

impl ProfileExport {
    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| e.to_string())
    }
}
