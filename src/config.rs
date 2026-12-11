use crate::i18n::Language;
use crate::tweaks::Category;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_default())
}

fn lenient_category<'de, D>(deserializer: D) -> Result<Category, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(Category::deserialize(value).unwrap_or(Category::Overview))
}

fn lenient_removals<'de, D>(deserializer: D) -> Result<BTreeMap<String, FactoryRemoval>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let serde_json::Value::Object(entries) = value else {
        return Ok(BTreeMap::new());
    };
    Ok(entries
        .into_iter()
        .filter_map(|(key, entry)| FactoryRemoval::deserialize(entry).ok().map(|removal| (key, removal)))
        .collect())
}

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
#[serde(default)]
pub struct AppSettings {
    #[serde(deserialize_with = "lenient")]
    pub language: Language,
    #[serde(deserialize_with = "lenient")]
    pub theme_mode: ThemeMode,
    #[serde(deserialize_with = "lenient_category")]
    pub active_category: Category,
    #[serde(deserialize_with = "lenient")]
    pub drivers_show_current: bool,
    #[serde(deserialize_with = "lenient")]
    pub apps_section: AppsSection,
    #[serde(deserialize_with = "lenient")]
    pub factory_all_users: bool,
    #[serde(deserialize_with = "lenient")]
    pub factory_deprovision: bool,
    #[serde(deserialize_with = "lenient_removals")]
    pub factory_removals: BTreeMap<String, FactoryRemoval>,
    #[serde(skip)]
    save_blocked: bool,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FactoryRemoval {
    #[serde(deserialize_with = "lenient")]
    pub name: String,
    #[serde(deserialize_with = "lenient")]
    pub uninstalled_from_all_users: bool,
    #[serde(deserialize_with = "lenient")]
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
            save_blocked: false,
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
        let raw = match fs::read(&path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(_) => return Self::blocked(),
        };
        let parsed = std::str::from_utf8(raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw[..]))
            .ok()
            .and_then(|text| serde_json::from_str(text).ok());
        match parsed {
            Some(settings) => settings,
            None => match fs::rename(&path, path.with_extension("json.bad")) {
                Ok(()) => Self::default(),
                Err(_) => Self::blocked(),
            },
        }
    }

    fn blocked() -> Self {
        Self {
            save_blocked: true,
            ..Self::default()
        }
    }

    pub fn save(&self) {
        if self.save_blocked {
            return;
        }
        let dir = Self::app_data_dir();
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        let path = Self::settings_path();
        let tmp = dir.join(format!("settings.json.{}.tmp", std::process::id()));
        let written = fs::File::create(&tmp).and_then(|mut file| {
            file.write_all(json.as_bytes())?;
            file.sync_all()
        });
        if written.is_err() || fs::rename(&tmp, &path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileError {
    Read,
    Write,
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileExport {
    pub app: String,
    pub version: String,
    pub tweaks: BTreeMap<String, bool>,
}

impl ProfileExport {
    pub fn save_to_file(&self, path: &Path) -> Result<(), ProfileError> {
        let json = serde_json::to_string_pretty(self).map_err(|_| ProfileError::Write)?;
        fs::write(path, json).map_err(|_| ProfileError::Write)
    }

    pub fn load_from_file(path: &Path) -> Result<Self, ProfileError> {
        let raw = fs::read(path).map_err(|_| ProfileError::Read)?;
        let text = std::str::from_utf8(raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw[..]))
            .map_err(|_| ProfileError::Invalid)?;
        serde_json::from_str(text).map_err(|_| ProfileError::Invalid)
    }
}
