use crate::i18n::Language;
use crate::tweaks::{Category, TweakId};
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn parse_object<T: DeserializeOwned>(raw: &[u8]) -> Option<T> {
    let text = std::str::from_utf8(raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(raw)).ok()?;
    if !text.trim_start().starts_with('{') {
        return None;
    }
    serde_json::from_str(text).ok()
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let (tmp, mut file) = loop {
        let seq = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let mut tmp_name = name.to_owned();
        tmp_name.push(format!(".{}.{seq}.tmp", std::process::id()));
        let tmp = path.with_file_name(tmp_name);
        match fs::File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let written = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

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
        Self::load_from_path(&Self::settings_path())
    }

    fn load_from_path(path: &Path) -> Self {
        match fs::read(path) {
            Ok(raw) => parse_object(&raw).unwrap_or_else(Self::blocked),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(_) => Self::blocked(),
        }
    }

    fn blocked() -> Self {
        Self {
            save_blocked: true,
            ..Self::default()
        }
    }

    pub fn save_blocked(&self) -> bool {
        self.save_blocked
    }

    pub fn save(&self) -> bool {
        self.save_to_path(&Self::settings_path())
    }

    fn save_to_path(&self, path: &Path) -> bool {
        if self.save_blocked() {
            return false;
        }
        let Ok(json) = serde_json::to_vec_pretty(self) else {
            return false;
        };
        path.parent()
            .is_some_and(|dir| fs::create_dir_all(dir).is_ok())
            && write_atomic(path, &json).is_ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileError {
    Read,
    Write,
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileExport {
    pub app: String,
    pub version: String,
    #[serde(deserialize_with = "unique_tweaks")]
    pub tweaks: BTreeMap<String, bool>,
}

fn unique_tweaks<'de, D>(deserializer: D) -> Result<BTreeMap<String, bool>, D::Error>
where
    D: Deserializer<'de>,
{
    struct Tweaks;

    impl<'de> Visitor<'de> for Tweaks {
        type Value = BTreeMap<String, bool>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a map of unique tweak keys to booleans")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut tweaks = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, bool>()? {
                if tweaks.insert(key, value).is_some() {
                    return Err(serde::de::Error::custom("duplicate tweak"));
                }
            }
            Ok(tweaks)
        }
    }

    deserializer.deserialize_map(Tweaks)
}

impl ProfileExport {
    fn compatible_version(version: &str) -> bool {
        if version == env!("CARGO_PKG_VERSION") {
            return true;
        }
        let number = |s: &str| {
            !s.starts_with('+') && (s == "0" || !s.starts_with('0')) && s.parse::<u64>().is_ok()
        };
        let mut parts = version.split('.');
        parts.next() == Some(env!("CARGO_PKG_VERSION_MAJOR"))
            && parts.next().is_some_and(number)
            && parts.next().is_some_and(number)
            && parts.next().is_none()
    }

    fn valid(&self) -> bool {
        self.app == "Overload Optimizer"
            && Self::compatible_version(&self.version)
            && !self.tweaks.is_empty()
            && self.tweaks.keys().all(|key| TweakId::from_key(key).is_some())
    }

    fn protected_dirs() -> impl Iterator<Item = PathBuf> {
        std::iter::once(AppSettings::app_data_dir()).chain(
            ["LOCALAPPDATA", "ProgramFiles"]
                .into_iter()
                .filter_map(std::env::var_os)
                .map(|base| PathBuf::from(base).join("OverloadOptimizer")),
        )
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), ProfileError> {
        self.save_outside(path, Self::protected_dirs())
    }

    fn save_outside(
        &self,
        path: &Path,
        protected: impl IntoIterator<Item = PathBuf>,
    ) -> Result<(), ProfileError> {
        if !self.valid() {
            return Err(ProfileError::Invalid);
        }
        let name = path.file_name().ok_or(ProfileError::Write)?;
        if cfg!(windows) && name.as_encoded_bytes().contains(&b':') {
            return Err(ProfileError::Write);
        }
        let parent = path
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let dir = fs::canonicalize(parent).map_err(|_| ProfileError::Write)?;
        for root in protected {
            let root = match fs::canonicalize(root) {
                Ok(root) => root,
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => return Err(ProfileError::Write),
            };
            if dir
                .ancestors()
                .any(|p| p.as_os_str().eq_ignore_ascii_case(root.as_os_str()))
            {
                return Err(ProfileError::Write);
            }
        }
        let destination = dir.join(name);
        match fs::symlink_metadata(&destination) {
            Ok(meta) if !meta.is_file() => return Err(ProfileError::Write),
            Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(ProfileError::Write),
            _ => {}
        }
        let json = serde_json::to_vec_pretty(self).map_err(|_| ProfileError::Write)?;
        write_atomic(&destination, &json).map_err(|_| ProfileError::Write)
    }

    pub fn load_from_file(path: &Path) -> Result<Self, ProfileError> {
        let raw = fs::read(path).map_err(|_| ProfileError::Read)?;
        parse_object(&raw)
            .filter(Self::valid)
            .ok_or(ProfileError::Invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "overload-config-test-{}-{}",
                std::process::id(),
                NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn profile() -> ProfileExport {
        ProfileExport {
            app: "Overload Optimizer".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            tweaks: BTreeMap::from([(TweakId::ShowFileExtensions.key().into(), true)]),
        }
    }

    #[test]
    fn profile_replaces_the_file_without_truncating_the_old_contents() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        let original = tmp.0.join("original.json");
        fs::write(&path, b"previous").unwrap();
        fs::hard_link(&path, &original).unwrap();
        let profile = profile();
        profile.save_to_file(&path).unwrap();
        let loaded = ProfileExport::load_from_file(&path).unwrap();
        assert_eq!(loaded.app, profile.app);
        assert_eq!(loaded.version, profile.version);
        assert_eq!(loaded.tweaks, profile.tweaks);
        assert_eq!(fs::read(&original).unwrap(), b"previous");
        assert_eq!(fs::read_dir(&tmp.0).unwrap().count(), 2);
    }

    #[test]
    fn profile_accepts_bom_and_compatible_releases() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        let mut profile = profile();
        profile.version = format!("{}.2.10", env!("CARGO_PKG_VERSION_MAJOR"));
        let mut raw = b"\xEF\xBB\xBF".to_vec();
        raw.extend(serde_json::to_vec(&profile).unwrap());
        fs::write(&path, raw).unwrap();
        let loaded = ProfileExport::load_from_file(&path).unwrap();
        assert_eq!(loaded.version, profile.version);
    }

    #[test]
    fn profile_rejects_foreign_malformed_and_partially_known_data() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        let valid = serde_json::to_value(profile()).unwrap();
        for (key, value) in [
            ("app", serde_json::json!("Other")),
            ("version", serde_json::json!("999.0.0")),
            ("version", serde_json::json!("1.0")),
            ("version", serde_json::json!("1.01.0")),
            ("version", serde_json::json!("1.0.bad")),
            ("version", serde_json::json!("1.0.0.0")),
            ("tweaks", serde_json::json!({})),
            ("tweaks", serde_json::json!({"unknown": true})),
            ("tweaks", serde_json::json!({"show_file_extensions": "yes"})),
            (
                "tweaks",
                serde_json::json!({"show_file_extensions": true, "unknown": false}),
            ),
            ("unexpected", serde_json::json!(true)),
        ] {
            let mut invalid = valid.clone();
            invalid[key] = value;
            fs::write(&path, invalid.to_string()).unwrap();
            assert_eq!(
                ProfileExport::load_from_file(&path).unwrap_err(),
                ProfileError::Invalid
            );
        }
    }

    #[test]
    fn profile_rejects_duplicate_keys_non_objects_and_bad_encoding() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        for raw in [
            br#"{"app":"Overload Optimizer","version":"1.0.0",
                "tweaks":{"show_file_extensions":true,"show_file_extensions":false}}"#.as_slice(),
            br#"["Overload Optimizer","1.0.0",{"show_file_extensions":true}]"#,
            b"{",
            b"\xff",
        ] {
            fs::write(&path, raw).unwrap();
            assert_eq!(
                ProfileExport::load_from_file(&path).unwrap_err(),
                ProfileError::Invalid
            );
        }
    }

    #[test]
    fn profile_refuses_internal_files_and_allows_external_namesakes() {
        let tmp = TempDir::new();
        let internal = tmp.0.join("OverloadOptimizer");
        let nested = internal.join("StartupBackup");
        fs::create_dir_all(&nested).unwrap();
        let profile = profile();
        for path in [
            internal.join("settings.json"),
            internal.join("backup.json"),
            nested.join("entry.json"),
            nested.join("..").join("drivers.json"),
        ] {
            fs::write(&path, b"original").unwrap();
            assert_eq!(
                profile.save_outside(&path, [internal.clone()]),
                Err(ProfileError::Write)
            );
            assert_eq!(fs::read(&path).unwrap(), b"original");
        }
        let absent = internal.join("drivers-kept.json");
        assert_eq!(
            profile.save_outside(&absent, [internal.clone()]),
            Err(ProfileError::Write)
        );
        assert!(!absent.exists());
        let external = tmp.0.join("backup.json");
        profile.save_outside(&external, [internal]).unwrap();
        assert!(ProfileExport::load_from_file(&external).is_ok());
    }

    #[test]
    fn profile_protects_local_history_alongside_roaming_settings() {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let expected = PathBuf::from(local).join("OverloadOptimizer");
            assert!(ProfileExport::protected_dirs().any(|dir| dir == expected));
        }
        let tmp = TempDir::new();
        let local = tmp.0.join("Local").join("OverloadOptimizer");
        let roaming = tmp.0.join("Roaming").join("OverloadOptimizer");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&roaming).unwrap();
        let path = local.join("history.json");
        fs::write(&path, b"[]").unwrap();
        assert_eq!(
            profile().save_outside(&path, [roaming, local]),
            Err(ProfileError::Write)
        );
        assert_eq!(fs::read(&path).unwrap(), b"[]");
    }

    #[test]
    fn an_invalid_export_keeps_the_previous_profile() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        let mut profile = profile();
        profile.save_to_file(&path).unwrap();
        let previous = fs::read(&path).unwrap();
        profile.tweaks.clear();
        assert_eq!(profile.save_to_file(&path), Err(ProfileError::Invalid));
        assert_eq!(fs::read(&path).unwrap(), previous);
    }

    #[test]
    fn failed_writes_leave_the_destination_and_no_temp_file() {
        let tmp = TempDir::new();
        let path = tmp.0.join("profile.json");
        assert_eq!(ProfileExport::load_from_file(&path).unwrap_err(), ProfileError::Read);
        fs::create_dir(&path).unwrap();
        assert_eq!(profile().save_to_file(&path), Err(ProfileError::Write));
        assert!(write_atomic(&path, b"data").is_err());
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(&tmp.0).unwrap().count(), 1);
    }

    #[test]
    fn settings_report_persistence_success_and_failure() {
        let tmp = TempDir::new();
        let path = tmp.0.join("app").join("settings.json");
        let mut settings = AppSettings::load_from_path(&path);
        assert!(!settings.save_blocked());
        settings.theme_mode = ThemeMode::Dark;
        assert!(settings.save_to_path(&path));
        assert_eq!(AppSettings::load_from_path(&path).theme_mode, ThemeMode::Dark);
        assert!(!settings.save_to_path(&path.join("settings.json")));
        assert_eq!(AppSettings::load_from_path(&path).theme_mode, ThemeMode::Dark);
    }

    #[test]
    fn unreadable_or_corrupt_settings_block_saves_and_preserve_both_files() {
        let tmp = TempDir::new();
        let path = tmp.0.join("settings.json");
        let previous = path.with_extension("json.bad");
        fs::write(&previous, b"older").unwrap();
        for raw in [b"{".as_slice(), b"\xff", b"[]"] {
            fs::write(&path, raw).unwrap();
            let settings = AppSettings::load_from_path(&path);
            assert!(settings.save_blocked());
            assert!(!settings.save_to_path(&path));
            assert_eq!(fs::read(&path).unwrap(), raw);
            assert_eq!(fs::read(&previous).unwrap(), b"older");
        }
        assert!(AppSettings::load_from_path(&tmp.0).save_blocked());
    }
}
