pub mod ai;
pub mod apps;
pub mod debloat;
pub mod drivers;
pub mod maintenance;
pub mod network;
pub mod performance;
pub mod privacy;
pub mod runtimes;
pub mod updates;

use crate::backup::BackupStore;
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
}

impl Category {
    pub fn all() -> &'static [Category] {
        &[
            Category::Overview,
            Category::AiCopilot,
            Category::WindowsUpdate,
            Category::Privacy,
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
    RemoveOneDrive,
    UltimatePerformancePlan,
    EnableGameMode,
    DisableHibernation,
    DisableFastStartup,
    DisableBackgroundApps,
    DisableSysMain,
    DisableDeliveryOptP2p,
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
            TweakId::RemoveOneDrive,
            TweakId::UltimatePerformancePlan,
            TweakId::EnableGameMode,
            TweakId::DisableHibernation,
            TweakId::DisableFastStartup,
            TweakId::DisableBackgroundApps,
            TweakId::DisableSysMain,
            TweakId::DisableDeliveryOptP2p,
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
            TweakId::RemoveOneDrive => "remove_onedrive",
            TweakId::UltimatePerformancePlan => "ultimate_performance_plan",
            TweakId::EnableGameMode => "enable_game_mode",
            TweakId::DisableHibernation => "disable_hibernation",
            TweakId::DisableFastStartup => "disable_fast_startup",
            TweakId::DisableBackgroundApps => "disable_background_apps",
            TweakId::DisableSysMain => "disable_sysmain",
            TweakId::DisableDeliveryOptP2p => "disable_delivery_opt_p2p",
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
            TweakId::UpdatesSafePause | TweakId::UpdatesFullBlock => Category::WindowsUpdate,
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
            | TweakId::RemoveOneDrive => Category::DebloatUi,
            TweakId::UltimatePerformancePlan
            | TweakId::EnableGameMode
            | TweakId::DisableHibernation
            | TweakId::DisableFastStartup
            | TweakId::DisableBackgroundApps
            | TweakId::DisableSysMain => Category::Performance,
            TweakId::DisableDeliveryOptP2p => Category::Network,
        }
    }

    pub fn risk(&self) -> RiskLevel {
        match self {
            TweakId::UpdatesFullBlock | TweakId::DisableSysMain | TweakId::RemoveOneDrive => {
                RiskLevel::Advanced
            }
            _ => RiskLevel::Safe,
        }
    }

    pub fn requires_confirmation(&self) -> bool {
        matches!(self, TweakId::UpdatesFullBlock | TweakId::RemoveOneDrive)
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
                TweakId::UpdatesSafePause,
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
                TweakId::UpdatesSafePause,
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

#[derive(Debug, Clone, Default)]
pub struct TweakStates {
    pub active: BTreeMap<TweakId, bool>,
    pub current_dns: String,
    pub bloat_apps: Vec<String>,
}

pub fn scan_all(sys: &SystemInfo) -> TweakStates {
    let mut active = BTreeMap::new();
    for &id in TweakId::all() {
        let state = detect_tweak(id, sys);
        active.insert(id, state);
    }
    let current_dns = network::detect_current_dns();
    let bloat_apps = debloat::installed_bloatware_names();
    TweakStates {
        active,
        current_dns,
        bloat_apps,
    }
}

pub fn detect_tweak(id: TweakId, sys: &SystemInfo) -> bool {
    match id {
        TweakId::RemoveCopilot => ai::detect_remove_copilot(),
        TweakId::DisableRecall => ai::detect_disable_recall(),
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
        TweakId::DisableAdsAndSuggestions => debloat::detect_disable_ads_suggestions(),
        TweakId::DisableEdgeBackground => debloat::detect_disable_edge_background(),
        TweakId::RemoveOneDrive => debloat::detect_remove_onedrive(),
        TweakId::UltimatePerformancePlan => performance::detect_ultimate_performance(),
        TweakId::EnableGameMode => performance::detect_game_mode(),
        TweakId::DisableHibernation => performance::detect_hibernation_disabled(),
        TweakId::DisableFastStartup => performance::detect_fast_startup_disabled(),
        TweakId::DisableBackgroundApps => performance::detect_background_apps_disabled(),
        TweakId::DisableSysMain => performance::detect_sysmain_disabled(),
        TweakId::DisableDeliveryOptP2p => network::detect_delivery_opt_p2p_disabled(),
    }
}

pub fn refresh_tweak_state(states: &mut TweakStates, id: TweakId, sys: &SystemInfo) {
    states.active.insert(id, detect_tweak(id, sys));
    if matches!(id, TweakId::UpdatesSafePause | TweakId::UpdatesFullBlock) {
        states
            .active
            .insert(TweakId::UpdatesSafePause, detect_tweak(TweakId::UpdatesSafePause, sys));
        states
            .active
            .insert(TweakId::UpdatesFullBlock, detect_tweak(TweakId::UpdatesFullBlock, sys));
    }
    if matches!(id, TweakId::DisableHibernation | TweakId::DisableFastStartup) {
        states.active.insert(
            TweakId::DisableHibernation,
            detect_tweak(TweakId::DisableHibernation, sys),
        );
        states.active.insert(
            TweakId::DisableFastStartup,
            detect_tweak(TweakId::DisableFastStartup, sys),
        );
    }
}

pub fn apply_tweak(
    id: TweakId,
    enable: bool,
    backup: &mut BackupStore,
    sys: &SystemInfo,
) -> Result<String, String> {
    if !enable && backup.has_backup(id.key()) {
        if id == TweakId::ClassicContextMenu {
            debloat::set_classic_context_menu(false, backup)?;
            let _ = backup.restore_entry(id.key());
            return Ok(String::new());
        }
        if id == TweakId::DisableHibernation {
            performance::set_hibernation_disabled(false, backup)?;
            let _ = backup.restore_entry(id.key());
            return Ok(String::new());
        }
        if id == TweakId::DisableRecall {
            ai::set_disable_recall(false, backup)?;
            let _ = backup.restore_entry(id.key());
            return Ok(String::new());
        }
        if id == TweakId::RemoveOneDrive {
            backup.restore_entry(id.key())?;
            debloat::spawn_onedrive_reinstall();
            return Ok(String::new());
        }
        backup.restore_entry(id.key())?;
        return Ok(String::new());
    }

    match id {
        TweakId::RemoveCopilot => ai::set_remove_copilot(enable, backup),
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
        TweakId::RemoveOneDrive => debloat::set_remove_onedrive(enable, backup),
        TweakId::UltimatePerformancePlan => performance::set_ultimate_performance(enable, backup),
        TweakId::EnableGameMode => performance::set_game_mode(enable, backup),
        TweakId::DisableHibernation => performance::set_hibernation_disabled(enable, backup),
        TweakId::DisableFastStartup => performance::set_fast_startup_disabled(enable, backup),
        TweakId::DisableBackgroundApps => performance::set_background_apps_disabled(enable, backup),
        TweakId::DisableSysMain => performance::set_sysmain_disabled(enable, backup),
        TweakId::DisableDeliveryOptP2p => network::set_delivery_opt_p2p_disabled(enable, backup),
    }
}

pub fn run_action(action: ActionId, backup: &mut BackupStore) -> Result<String, String> {
    match action {
        ActionId::CleanTempFiles => maintenance::clean_temp_files(),
        ActionId::CleanUpdateCache => maintenance::clean_update_cache(),
        ActionId::EmptyRecycleBin => maintenance::empty_recycle_bin(),
        ActionId::CleanupWinSxs => maintenance::cleanup_winsxs(),
        ActionId::CreateRestorePoint => maintenance::create_restore_point(),
        ActionId::RemoveBloatwareAppx => debloat::remove_bloatware_appx(),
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
