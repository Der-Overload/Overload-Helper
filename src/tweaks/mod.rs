pub mod ai;
pub mod apps;
pub mod debloat;
pub mod defender;
pub mod drivers;
pub mod maintenance;
pub mod network;
pub mod performance;
pub mod privacy;
pub mod runtimes;
pub mod startup;
pub mod updates;

use crate::backup::{BackupStore, RegBackupEntry, TweakBackup};
use crate::system::exec::{delete_reg_value, read_dword, snapshot_dword, write_dword, Hive};
use crate::system::info::SystemInfo;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Category {
    Overview,
    AiCopilot,
    WindowsUpdate,
    Privacy,
    DebloatUi,
    Performance,
    Maintenance,
    Network,
    Apps,
    Drivers,
    Defender,
}

impl Category {
    pub fn all() -> &'static [Category] {
        &[
            Category::Overview,
            Category::AiCopilot,
            Category::WindowsUpdate,
            Category::Privacy,
            Category::Defender,
            Category::DebloatUi,
            Category::Performance,
            Category::Maintenance,
            Category::Network,
            Category::Apps,
            Category::Drivers,
        ]
    }

    pub fn from_hotkey_index(idx: usize) -> Option<Category> {
        Self::all().get(idx).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    Safe,
    Advanced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TweakId {
    RemoveCopilot,
    DisableRecall,
    DisableClickToDo,
    DisableEdgeCopilot,
    UpdatesSafePause,
    UpdatesFullBlock,
    DisableTelemetry,
    DisableAdvertisingId,
    DisableActivityHistory,
    DisableFeedback,
    DisableTelemetryTasks,
    DisableWidgets,
    DisableStartBingSearch,
    ClassicContextMenu,
    DisableAdsAndSuggestions,
    DisableEdgeBackground,
    DisableSetupPrompts,
    ShowFileExtensions,
    ExplorerThisPc,
    TaskbarEndTask,
    CleanEdge,
    ExcludeUpdateDrivers,
    DeferFeatureUpdates,
    RemoveOneDrive,
    UltimatePerformancePlan,
    EnableGameMode,
    DisableHibernation,
    DisableFastStartup,
    DisableBackgroundApps,
    DisableSysMain,
    DisableDeliveryOptP2p,
    DisableDefenderRealtime,
    DisableDefenderServices,
    DisableDefenderTasks,
    DisableSmartScreen,
}

impl TweakId {
    pub fn all() -> &'static [TweakId] {
        &[
            TweakId::RemoveCopilot,
            TweakId::DisableRecall,
            TweakId::DisableClickToDo,
            TweakId::DisableEdgeCopilot,
            TweakId::UpdatesSafePause,
            TweakId::UpdatesFullBlock,
            TweakId::DisableTelemetry,
            TweakId::DisableAdvertisingId,
            TweakId::DisableActivityHistory,
            TweakId::DisableFeedback,
            TweakId::DisableTelemetryTasks,
            TweakId::DisableWidgets,
            TweakId::DisableStartBingSearch,
            TweakId::ClassicContextMenu,
            TweakId::DisableAdsAndSuggestions,
            TweakId::DisableEdgeBackground,
            TweakId::DisableSetupPrompts,
            TweakId::ShowFileExtensions,
            TweakId::ExplorerThisPc,
            TweakId::TaskbarEndTask,
            TweakId::CleanEdge,
            TweakId::ExcludeUpdateDrivers,
            TweakId::DeferFeatureUpdates,
            TweakId::RemoveOneDrive,
            TweakId::UltimatePerformancePlan,
            TweakId::EnableGameMode,
            TweakId::DisableHibernation,
            TweakId::DisableFastStartup,
            TweakId::DisableBackgroundApps,
            TweakId::DisableSysMain,
            TweakId::DisableDeliveryOptP2p,
            TweakId::DisableDefenderRealtime,
            TweakId::DisableDefenderServices,
            TweakId::DisableDefenderTasks,
            TweakId::DisableSmartScreen,
        ]
    }

    pub fn key(&self) -> &'static str {
        match self {
            TweakId::RemoveCopilot => "remove_copilot",
            TweakId::DisableRecall => "disable_recall",
            TweakId::DisableClickToDo => "disable_click_to_do",
            TweakId::DisableEdgeCopilot => "disable_edge_copilot",
            TweakId::UpdatesSafePause => "updates_safe_pause",
            TweakId::UpdatesFullBlock => "updates_full_block",
            TweakId::DisableTelemetry => "disable_telemetry",
            TweakId::DisableAdvertisingId => "disable_advertising_id",
            TweakId::DisableActivityHistory => "disable_activity_history",
            TweakId::DisableFeedback => "disable_feedback",
            TweakId::DisableTelemetryTasks => "disable_telemetry_tasks",
            TweakId::DisableWidgets => "disable_widgets",
            TweakId::DisableStartBingSearch => "disable_start_bing_search",
            TweakId::ClassicContextMenu => "classic_context_menu",
            TweakId::DisableAdsAndSuggestions => "disable_ads_and_suggestions",
            TweakId::DisableEdgeBackground => "disable_edge_background",
            TweakId::DisableSetupPrompts => "disable_setup_prompts",
            TweakId::ShowFileExtensions => "show_file_extensions",
            TweakId::ExplorerThisPc => "explorer_this_pc",
            TweakId::TaskbarEndTask => "taskbar_end_task",
            TweakId::CleanEdge => "clean_edge",
            TweakId::ExcludeUpdateDrivers => "exclude_update_drivers",
            TweakId::DeferFeatureUpdates => "defer_feature_updates",
            TweakId::RemoveOneDrive => "remove_onedrive",
            TweakId::UltimatePerformancePlan => "ultimate_performance_plan",
            TweakId::EnableGameMode => "enable_game_mode",
            TweakId::DisableHibernation => "disable_hibernation",
            TweakId::DisableFastStartup => "disable_fast_startup",
            TweakId::DisableBackgroundApps => "disable_background_apps",
            TweakId::DisableSysMain => "disable_sysmain",
            TweakId::DisableDeliveryOptP2p => "disable_delivery_opt_p2p",
            TweakId::DisableDefenderRealtime => "disable_defender_realtime",
            TweakId::DisableDefenderServices => "disable_defender_services",
            TweakId::DisableDefenderTasks => "disable_defender_tasks",
            TweakId::DisableSmartScreen => "disable_smart_screen",
        }
    }

    pub fn from_key(key: &str) -> Option<TweakId> {
        Self::all().iter().copied().find(|t| t.key() == key)
    }

    pub fn category(&self) -> Category {
        match self {
            TweakId::RemoveCopilot
            | TweakId::DisableRecall
            | TweakId::DisableClickToDo
            | TweakId::DisableEdgeCopilot => Category::AiCopilot,
            TweakId::UpdatesSafePause | TweakId::UpdatesFullBlock | TweakId::ExcludeUpdateDrivers
            | TweakId::DeferFeatureUpdates => Category::WindowsUpdate,
            TweakId::DisableTelemetry
            | TweakId::DisableAdvertisingId
            | TweakId::DisableActivityHistory
            | TweakId::DisableFeedback
            | TweakId::DisableTelemetryTasks => Category::Privacy,
            TweakId::DisableWidgets
            | TweakId::DisableStartBingSearch
            | TweakId::ClassicContextMenu
            | TweakId::DisableAdsAndSuggestions
            | TweakId::DisableEdgeBackground
            | TweakId::DisableSetupPrompts
            | TweakId::ShowFileExtensions
            | TweakId::ExplorerThisPc
            | TweakId::TaskbarEndTask
            | TweakId::CleanEdge
            | TweakId::RemoveOneDrive => Category::DebloatUi,
            TweakId::UltimatePerformancePlan
            | TweakId::EnableGameMode
            | TweakId::DisableHibernation
            | TweakId::DisableFastStartup
            | TweakId::DisableBackgroundApps
            | TweakId::DisableSysMain => Category::Performance,
            TweakId::DisableDeliveryOptP2p => Category::Network,
            TweakId::DisableDefenderRealtime
            | TweakId::DisableDefenderServices
            | TweakId::DisableDefenderTasks
            | TweakId::DisableSmartScreen => Category::Defender,
        }
    }

    pub fn risk(&self) -> RiskLevel {
        match self {
            TweakId::UpdatesFullBlock | TweakId::DisableSysMain | TweakId::RemoveOneDrive
            | TweakId::DisableDefenderRealtime | TweakId::DisableDefenderServices => {
                RiskLevel::Advanced
            }
            _ => RiskLevel::Safe,
        }
    }

    pub fn requires_confirmation(&self) -> bool {
        matches!(self, TweakId::UpdatesFullBlock | TweakId::RemoveOneDrive | TweakId::RemoveCopilot | TweakId::DisableRecall | TweakId::DisableDefenderServices)
    }

    pub fn requires_win11(&self) -> bool {
        matches!(
            self,
            TweakId::ClassicContextMenu | TweakId::DisableRecall | TweakId::DisableClickToDo
        )
    }

    pub fn by_category(cat: Category) -> Vec<TweakId> {
        Self::all()
            .iter()
            .copied()
            .filter(|t| t.category() == cat)
            .collect()
    }

    fn registry_settings(self) -> Option<&'static [(Hive, &'static str, &'static str, u32)]> {
        const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";
        const UPDATE: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
        match self {
            Self::DisableSetupPrompts => Some(&[
                (Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", 0),
                (Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-310093Enabled", 0),
            ]),
            Self::ShowFileExtensions => Some(&[(Hive::Hkcu, EXPLORER, "HideFileExt", 0)]),
            Self::ExplorerThisPc => Some(&[(Hive::Hkcu, EXPLORER, "LaunchTo", 1)]),
            Self::TaskbarEndTask => Some(&[(Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 1)]),
            Self::CleanEdge => Some(&[
                (Hive::Hklm, EDGE, "NewTabPageContentEnabled", 0),
                (Hive::Hklm, EDGE, "EdgeShoppingAssistantEnabled", 0),
                (Hive::Hklm, EDGE, "ShowRecommendationsEnabled", 0),
            ]),
            Self::ExcludeUpdateDrivers => Some(&[(Hive::Hklm, UPDATE, "ExcludeWUDriversInQualityUpdate", 1)]),
            Self::DeferFeatureUpdates => Some(&[
                (Hive::Hklm, UPDATE, "DeferFeatureUpdates", 1),
                (Hive::Hklm, UPDATE, "DeferFeatureUpdatesPeriodInDays", 90),
            ]),
            Self::DisableSmartScreen => Some(&[
                (Hive::Hklm, r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableSmartScreen", 0),
                (Hive::Hklm, EDGE, "SmartScreenEnabled", 0),
                (Hive::Hklm, EDGE, "SmartScreenPuaEnabled", 0),
            ]),
            _ => None,
        }
    }

    fn available(self, sys: &SystemInfo) -> bool {
        if self.requires_win11() && !sys.is_windows_11 {
            return false;
        }
        match self {
            Self::DisableRecall | Self::DisableClickToDo => sys.build_number >= 26100,
            Self::TaskbarEndTask => sys.build_number >= 22631,
            Self::ExcludeUpdateDrivers | Self::DeferFeatureUpdates => {
                sys.build_number >= 15063
                    && (sys.enterprise_policy_edition() || sys.edition_id.starts_with("Professional"))
            }
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetKind {
    EssentialSafe,
    LowEndPc,
    Gamer,
}

impl PresetKind {
    pub fn tweaks(&self, sys: &SystemInfo) -> Vec<TweakId> {
        let mut list = match self {
            PresetKind::EssentialSafe => vec![
                TweakId::RemoveCopilot,
                TweakId::DisableEdgeCopilot,
                TweakId::DisableTelemetry,
                TweakId::DisableAdvertisingId,
                TweakId::DisableActivityHistory,
                TweakId::DisableFeedback,
                TweakId::DisableWidgets,
                TweakId::DisableStartBingSearch,
                TweakId::DisableAdsAndSuggestions,
                TweakId::DisableEdgeBackground,
                TweakId::DisableDeliveryOptP2p,
            ],
            PresetKind::LowEndPc => vec![
                TweakId::RemoveCopilot,
                TweakId::DisableRecall,
                TweakId::DisableClickToDo,
                TweakId::DisableEdgeCopilot,
                TweakId::DisableTelemetry,
                TweakId::DisableAdvertisingId,
                TweakId::DisableActivityHistory,
                TweakId::DisableFeedback,
                TweakId::DisableTelemetryTasks,
                TweakId::DisableWidgets,
                TweakId::DisableStartBingSearch,
                TweakId::DisableAdsAndSuggestions,
                TweakId::DisableEdgeBackground,
                TweakId::DisableHibernation,
                TweakId::DisableBackgroundApps,
                TweakId::DisableSysMain,
                TweakId::DisableDeliveryOptP2p,
            ],
            PresetKind::Gamer => vec![
                TweakId::RemoveCopilot,
                TweakId::DisableEdgeCopilot,
                TweakId::DisableTelemetry,
                TweakId::DisableAdvertisingId,
                TweakId::DisableFeedback,
                TweakId::DisableWidgets,
                TweakId::DisableStartBingSearch,
                TweakId::DisableAdsAndSuggestions,
                TweakId::DisableEdgeBackground,
                TweakId::UltimatePerformancePlan,
                TweakId::EnableGameMode,
                TweakId::DisableBackgroundApps,
                TweakId::DisableDeliveryOptP2p,
            ],
        };
        if sys.is_windows_11 {
            if matches!(self, PresetKind::EssentialSafe | PresetKind::Gamer) {
                list.push(TweakId::DisableRecall);
                list.push(TweakId::DisableClickToDo);
            }
        } else {
            list.retain(|t| !t.requires_win11());
        }
        list
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionId {
    CleanTempFiles,
    CleanUpdateCache,
    EmptyRecycleBin,
    CleanupWinSxs,
    CreateRestorePoint,
    RemoveBloatwareAppx,
    FlushDns,
    ResetNetworkStack,
    SetDnsCloudflare,
    SetDnsGoogle,
    SetDnsQuad9,
    SetDnsDhcp,
    RestoreDnsOriginal,
    RestartExplorer,
}

impl ActionId {
    pub fn requires_confirmation(&self) -> bool {
        matches!(self, ActionId::EmptyRecycleBin | ActionId::ResetNetworkStack)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionIssue {
    Timeout,
    RestorePoint(drivers::RestoreIssue),
    ComponentCleanupFailed(i32),
    DnsFlushFailed,
    NetworkResetFailed,
    DnsChangeFailed,
    NoActiveAdapter,
    BackupFailed,
    ToolStartFailed(String),
    RecycleBinFailed(i32),
    AppSelectionRequired,
    RestoreFrequencyKept(Option<drivers::RestoreIssue>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TweakIssue {
    Raw(String),
    Appx(debloat::AppxError),
    CopilotRemains,
    OneDrive(debloat::OneDriveIssue),
}

impl std::fmt::Display for TweakIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TweakIssue::Raw(detail) => f.write_str(detail),
            TweakIssue::Appx(error) => std::fmt::Display::fmt(error, f),
            TweakIssue::CopilotRemains => f.write_str("Microsoft Copilot remains installed or provisioned"),
            TweakIssue::OneDrive(issue) => std::fmt::Display::fmt(issue, f),
        }
    }
}

impl From<String> for TweakIssue {
    fn from(detail: String) -> Self {
        TweakIssue::Raw(detail)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweakStatus {
    On,
    Off,
    Partial,
    Absent,
    Unavailable,
    Unverified,
    RestartNeeded,
}

impl TweakStatus {
    pub fn applied(self) -> bool {
        matches!(self, Self::On | Self::Absent)
    }

    pub fn available(self) -> bool {
        !matches!(self, Self::Unavailable | Self::RestartNeeded)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TweakStates {
    pub active: BTreeMap<TweakId, bool>,
    pub statuses: BTreeMap<TweakId, TweakStatus>,
    pub current_dns: String,
    pub bloat_apps: Vec<debloat::AppxPackageState>,
    pub bloat_scan_error: Option<String>,
}

impl TweakStates {
    pub fn status(&self, id: TweakId) -> TweakStatus {
        self.statuses.get(&id).copied().unwrap_or(TweakStatus::Unverified)
    }

    pub fn refresh_bloat_apps(&mut self) {
        match debloat::inspect_factory_apps() {
            Ok(inventory) => {
                self.bloat_apps = inventory.packages.into_iter()
                    .filter(|pkg| pkg.installed || pkg.provisioned).collect();
                self.bloat_scan_error = inventory.provisioned_error;
            }
            Err(err) => {
                self.bloat_apps.clear();
                self.bloat_scan_error = Some(err);
            }
        }
    }

    fn refresh(&mut self, id: TweakId, sys: &SystemInfo) {
        let status = read_tweak_status(id, sys);
        self.active.insert(id, status.applied());
        self.statuses.insert(id, status);
    }
}

pub fn scan_all(sys: &SystemInfo) -> TweakStates {
    let mut states = TweakStates::default();
    for &id in TweakId::all() {
        states.refresh(id, sys);
    }
    states.current_dns = network::detect_current_dns();
    states.refresh_bloat_apps();
    states
}

pub fn read_tweak_status(id: TweakId, sys: &SystemInfo) -> TweakStatus {
    if !id.available(sys) {
        return TweakStatus::Unavailable;
    }
    if let Some(settings) = id.registry_settings() {
        let active = settings.iter().filter(|&&(hive, path, name, expected)| {
            read_dword(hive, path, name) == Some(expected)
        }).count();
        return match active {
            0 => TweakStatus::Off,
            n if n == settings.len() => TweakStatus::On,
            _ => TweakStatus::Partial,
        };
    }
    match id {
        TweakId::RemoveCopilot => return ai::copilot_status(),
        TweakId::DisableRecall => return ai::recall_status(),
        TweakId::DisableAdsAndSuggestions => return debloat::ads_suggestions_status(),
        TweakId::RemoveOneDrive => return debloat::onedrive_status(),
        _ => {}
    }
    let applied = match id {
        TweakId::DisableClickToDo => ai::detect_disable_click_to_do(),
        TweakId::DisableEdgeCopilot => ai::detect_disable_edge_copilot(),
        TweakId::UpdatesSafePause => updates::detect_safe_pause(),
        TweakId::UpdatesFullBlock => updates::detect_full_block(),
        TweakId::DisableTelemetry => privacy::detect_disable_telemetry(),
        TweakId::DisableAdvertisingId => privacy::detect_disable_advertising_id(),
        TweakId::DisableActivityHistory => privacy::detect_disable_activity_history(),
        TweakId::DisableFeedback => privacy::detect_disable_feedback(),
        TweakId::DisableTelemetryTasks => privacy::detect_disable_telemetry_tasks(),
        TweakId::DisableWidgets => debloat::detect_disable_widgets(),
        TweakId::DisableStartBingSearch => debloat::detect_disable_start_bing_search(),
        TweakId::ClassicContextMenu => {
            if !sys.is_windows_11 {
                true
            } else {
                debloat::detect_classic_context_menu()
            }
        }
        TweakId::DisableEdgeBackground => debloat::detect_disable_edge_background(),
        TweakId::UltimatePerformancePlan => performance::detect_ultimate_performance(),
        TweakId::EnableGameMode => performance::detect_game_mode(),
        TweakId::DisableHibernation => performance::detect_hibernation_disabled(),
        TweakId::DisableFastStartup => performance::detect_fast_startup_disabled(),
        TweakId::DisableBackgroundApps => performance::detect_background_apps_disabled(),
        TweakId::DisableSysMain => performance::detect_sysmain_disabled(),
        TweakId::DisableDeliveryOptP2p => network::detect_delivery_opt_p2p_disabled(),
        TweakId::DisableDefenderRealtime => defender::detect_realtime_disabled(),
        TweakId::DisableDefenderServices => defender::detect_services_disabled(),
        TweakId::DisableDefenderTasks => defender::detect_tasks_disabled(),
        _ => return TweakStatus::Unverified,
    };
    if applied {
        TweakStatus::On
    } else {
        TweakStatus::Off
    }
}

pub fn refresh_tweak_state(states: &mut TweakStates, id: TweakId, sys: &SystemInfo) {
    states.refresh(id, sys);
    let related = match id {
        TweakId::UpdatesSafePause => Some(TweakId::UpdatesFullBlock),
        TweakId::UpdatesFullBlock => Some(TweakId::UpdatesSafePause),
        TweakId::DisableHibernation => Some(TweakId::DisableFastStartup),
        TweakId::DisableFastStartup => Some(TweakId::DisableHibernation),
        _ => None,
    };
    if let Some(related) = related {
        states.refresh(related, sys);
    }
}

pub fn apply_tweak(
    id: TweakId,
    enable: bool,
    backup: &mut BackupStore,
    sys: &SystemInfo,
) -> Result<String, String> {
    if let Some(error) = backup.load_error() {
        return Err(error.to_string());
    }
    if enable && !id.available(sys) {
        return Err("This setting is unavailable on this version or edition of Windows".into());
    }
    if !enable && id == TweakId::UpdatesSafePause {
        return updates::set_safe_pause(false, backup);
    }
    if !enable && id == TweakId::UpdatesFullBlock {
        return updates::set_full_block(false, backup);
    }
    if !enable && id == TweakId::EnableGameMode {
        return performance::set_game_mode(false, backup);
    }
    if !enable && backup.has_backup(id.key()) {
        match id {
            TweakId::ClassicContextMenu if backup.entries[id.key()].created_keys.is_none() => {
                debloat::set_classic_context_menu(false, backup)?;
            }
            TweakId::DisableTelemetryTasks => {
                backup.drop_settled_tasks(id.key())?;
            }
            TweakId::DisableHibernation => {
                performance::set_hibernation_disabled(false, backup)?;
            }
            TweakId::DisableRecall => {
                ai::restore_recall_feature(backup.entries[id.key()].recall_was_enabled)?;
            }
            _ => {}
        }
        backup.restore_entry(id.key())?;
        return Ok(String::new());
    }

    if let Some(settings) = id.registry_settings() {
        if enable {
            let snapshot = settings.iter().map(|&(hive, path, name, _)| RegBackupEntry {
                hive,
                path: path.into(),
                name: name.into(),
                original: snapshot_dword(hive, path, name),
            }).collect();
            backup.record_if_absent(id.key(), TweakBackup { registry: snapshot, ..TweakBackup::default() })?;
            for &(hive, path, name, value) in settings {
                write_dword(hive, path, name, value)?;
            }
        } else {
            for &(hive, path, name, expected) in settings {
                if read_dword(hive, path, name) == Some(expected) {
                    delete_reg_value(hive, path, name)?;
                }
            }
        }
        return Ok(String::new());
    }
    match id {
        TweakId::RemoveCopilot => ai::set_remove_copilot(enable, backup).map_err(|issue| issue.to_string()),
        TweakId::DisableRecall => ai::set_disable_recall(enable, backup),
        TweakId::DisableClickToDo => ai::set_disable_click_to_do(enable, backup),
        TweakId::DisableEdgeCopilot => ai::set_disable_edge_copilot(enable, backup),
        TweakId::UpdatesSafePause => updates::set_safe_pause(enable, backup),
        TweakId::UpdatesFullBlock => updates::set_full_block(enable, backup),
        TweakId::DisableTelemetry => privacy::set_disable_telemetry(enable, backup),
        TweakId::DisableAdvertisingId => privacy::set_disable_advertising_id(enable, backup),
        TweakId::DisableActivityHistory => privacy::set_disable_activity_history(enable, backup),
        TweakId::DisableFeedback => privacy::set_disable_feedback(enable, backup),
        TweakId::DisableTelemetryTasks => privacy::set_disable_telemetry_tasks(enable, backup),
        TweakId::DisableWidgets => debloat::set_disable_widgets(enable, backup),
        TweakId::DisableStartBingSearch => debloat::set_disable_start_bing_search(enable, backup),
        TweakId::ClassicContextMenu => {
            if !sys.is_windows_11 {
                return Ok("Windows 10".to_string());
            }
            debloat::set_classic_context_menu(enable, backup)
        }
        TweakId::DisableAdsAndSuggestions => debloat::set_disable_ads_suggestions(enable, backup),
        TweakId::DisableEdgeBackground => debloat::set_disable_edge_background(enable, backup),
        TweakId::RemoveOneDrive => debloat::set_remove_onedrive(enable, backup).map_err(|issue| issue.to_string()),
        TweakId::UltimatePerformancePlan => performance::set_ultimate_performance(enable, backup),
        TweakId::EnableGameMode => performance::set_game_mode(enable, backup),
        TweakId::DisableHibernation => performance::set_hibernation_disabled(enable, backup),
        TweakId::DisableFastStartup => performance::set_fast_startup_disabled(enable, backup),
        TweakId::DisableBackgroundApps => performance::set_background_apps_disabled(enable, backup),
        TweakId::DisableSysMain => performance::set_sysmain_disabled(enable, backup),
        TweakId::DisableDeliveryOptP2p => network::set_delivery_opt_p2p_disabled(enable, backup),
        TweakId::DisableDefenderRealtime => defender::set_realtime_disabled(enable, backup),
        TweakId::DisableDefenderServices => defender::set_services_disabled(enable, backup),
        TweakId::DisableDefenderTasks => defender::set_tasks_disabled(enable, backup),
        _ => unreachable!(),
    }
}

pub fn apply_tweak_reported(
    id: TweakId,
    enable: bool,
    backup: &mut BackupStore,
    sys: &SystemInfo,
) -> Result<String, TweakIssue> {
    let ready = backup.load_error().is_none();
    match id {
        TweakId::RemoveCopilot if enable && ready && id.available(sys) => {
            ai::set_remove_copilot(true, backup)
        }
        TweakId::RemoveOneDrive if enable && ready && id.available(sys) => {
            debloat::set_remove_onedrive(true, backup)
        }
        TweakId::RemoveOneDrive if !enable && ready && backup.has_backup(id.key()) => {
            backup.restore_entry_reported(id.key())?;
            Ok(String::new())
        }
        _ => apply_tweak(id, enable, backup, sys).map_err(TweakIssue::Raw),
    }
}

pub fn revert_tweak(
    id: TweakId,
    backup: &mut BackupStore,
    sys: &SystemInfo,
) -> Result<String, TweakIssue> {
    if id == TweakId::EnableGameMode {
        backup.restore_entry(id.key())?;
        return Ok(String::new());
    }
    apply_tweak_reported(id, false, backup, sys)
}

pub fn run_action(action: ActionId, backup: &mut BackupStore) -> Result<String, ActionIssue> {
    match action {
        ActionId::CleanTempFiles => Ok(maintenance::clean_temp_files()),
        ActionId::CleanUpdateCache => Ok(maintenance::clean_update_cache()),
        ActionId::EmptyRecycleBin => maintenance::empty_recycle_bin(),
        ActionId::CleanupWinSxs => maintenance::cleanup_winsxs(),
        ActionId::CreateRestorePoint => maintenance::create_restore_point(),
        ActionId::RemoveBloatwareAppx => Err(ActionIssue::AppSelectionRequired),
        ActionId::FlushDns => network::flush_dns(),
        ActionId::ResetNetworkStack => network::reset_network_stack(),
        ActionId::SetDnsCloudflare => network::set_dns_servers(
            &["1.1.1.1", "1.0.0.1"],
            &["2606:4700:4700::1111", "2606:4700:4700::1001"],
            backup,
        ),
        ActionId::SetDnsGoogle => network::set_dns_servers(
            &["8.8.8.8", "8.8.4.4"],
            &["2001:4860:4860::8888", "2001:4860:4860::8844"],
            backup,
        ),
        ActionId::SetDnsQuad9 => network::set_dns_servers(
            &["9.9.9.9", "149.112.112.112"],
            &["2620:fe::fe", "2620:fe::9"],
            backup,
        ),
        ActionId::SetDnsDhcp => network::reset_dns_dhcp(backup),
        ActionId::RestoreDnsOriginal => network::restore_original_dns(backup),
        ActionId::RestartExplorer => {
            crate::system::exec::restart_explorer();
            Ok(String::new())
        }
    }
}
