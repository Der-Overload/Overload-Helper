use crate::backup::BackupStore;
use crate::config::{AppSettings, AppsSection, ProfileExport, ThemeMode};
use crate::i18n::{Language, Strings};
use crate::system::dwm::apply_window_chrome;
use crate::system::info::{detect_tamper_protection, SystemInfo};
use crate::tweaks::apps::{self, IconSource, InstalledApp};
use crate::tweaks::debloat::{AppxRemovalReport, AppxRemovalRequest, AppxScope};
use crate::tweaks::drivers::{
    self, Device, DriverEvent, DriverOffer, DriverSource, Failure, HistoryEntry, InstallJob,
    RestoreIssue, TaskKey, TaskState,
};
use crate::tweaks::runtimes::{self, ComponentId, ComponentState, ComponentStatus};
use crate::tweaks::startup::{self, StartupItem};
use crate::tweaks::{
    apply_tweak_reported, debloat, defender, network, refresh_tweak_state, revert_tweak,
    run_action, scan_all, ActionId, Category, read_tweak_status, PresetKind, TweakId, TweakIssue,
    TweakStates, TweakStatus,
};
use crate::ui::theme::GlassPalette;
use crate::ui::views::{
    render_confirm_modal, render_main_view, render_toast, search_is_section_local,
    tweak_confirm_text, uninstall_confirm_body, ViewContext,
};
use crate::ui::widgets::{
    caption_button, handle_window_resize_borders, icon, icon_button, icon_font, nav_item,
    paint_background, paint_glass, semibold, LEAD_ICON_SIZE,
};
use egui::{
    load::SizedTexture, pos2, vec2, Align, Align2, ColorImage, CornerRadius, CursorIcon, FontId,
    Id, Image, Key, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, TextureId, TextureOptions, UiBuilder, ViewportCommand,
};
use egui::emath::GuiRounding;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const APP_LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn should_change_profile(status: TweakStatus, desired: bool, has_backup: bool) -> bool {
    if desired {
        matches!(status, TweakStatus::Off | TweakStatus::Partial)
    } else {
        has_backup && matches!(status, TweakStatus::On | TweakStatus::Partial)
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn importing_does_not_reset_unowned_or_unverified_settings() {
        assert!(!should_change_profile(TweakStatus::On, false, false));
        assert!(!should_change_profile(TweakStatus::Off, false, true));
        assert!(!should_change_profile(TweakStatus::Unverified, true, true));
        assert!(!should_change_profile(TweakStatus::Absent, true, false));
        assert!(should_change_profile(TweakStatus::On, false, true));
        assert!(should_change_profile(TweakStatus::Partial, true, false));
    }
}

pub enum PendingCommand {
    ToggleTweak(TweakId, bool),
    UndoTweak(TweakId, bool),
    RequestConfirmation(TweakId),
    RequestUninstall(InstalledApp),
    UninstallApp(InstalledApp),
    ScanApps,
    ScanStartup,
    ToggleStartup(StartupItem),
    UndoStartup(String, bool),
    RevertSingleBackup(TweakId),
    RequestRestoreAll,
    RestoreAllBackups,
    ApplyPreset(PresetKind),
    RequestAction(ActionId),
    RunAction(ActionId),
    RescanAll,
    ApplyReviewedProfile(Vec<(TweakId, bool)>, bool),
    ConfirmBloatRemoval,
    ReviewAppxRemoval(AppxRemovalRequest),
    RemoveAppx(AppxRemovalRequest),
}

pub enum UiAction {
    SetTheme(ThemeMode),
    SetLanguage(Language),
    ExportProfile,
    ImportProfile,
    PrepareCjkFont,
    DriverRescan,
    DriverCancelSearch,
    DriverInstall(String),
    DriverUpdateAll,
    DriverRollback(String),
    ComponentInstall(ComponentId),
    ToggleCurrentDrivers,
    OpenDriverBackups,
    SelectAppsSection(AppsSection),
    SelectFactoryApp(String),
    SetFactoryAllUsers(bool),
    SetFactoryDeprovision(bool),
    OpenCategory(Category),
}

pub struct DriverPage {
    pub started: bool,
    pub searching: bool,
    pub search_cancelled: bool,
    search_cancel: Arc<AtomicBool>,
    pub installing: bool,
    pub generation: u64,
    pub devices: Vec<Device>,
    pub icons: HashMap<String, TextureHandle>,
    icon_px: u32,
    icon_request: Arc<AtomicU64>,
    pub offers: HashMap<String, DriverOffer>,
    pub progress: (usize, usize),
    pub wu_blocked: bool,
    pub failed_sources: Vec<(DriverSource, Failure)>,
    pub components: Vec<ComponentStatus>,
    pub components_loaded: bool,
    pub component_icons: HashMap<ComponentId, TextureHandle>,
    component_icon_px: u32,
    pub tasks: HashMap<TaskKey, TaskState>,
    pub history: Vec<HistoryEntry>,
    pub show_current: bool,
    pub reboot_needed: bool,
    pub laptop: bool,
    restart_search: bool,
}

impl DriverPage {
    fn new(show_current: bool) -> Self {
        Self {
            started: false,
            searching: false,
            search_cancelled: false,
            search_cancel: Arc::new(AtomicBool::new(false)),
            installing: false,
            generation: 0,
            devices: Vec::new(),
            icons: HashMap::new(),
            icon_px: 0,
            icon_request: Arc::new(AtomicU64::new(0)),
            offers: HashMap::new(),
            progress: (0, 0),
            wu_blocked: false,
            failed_sources: Vec::new(),
            components: Vec::new(),
            components_loaded: false,
            component_icons: HashMap::new(),
            component_icon_px: 0,
            tasks: HashMap::new(),
            history: drivers::load_history(),
            show_current,
            reboot_needed: false,
            laptop: drivers::is_laptop(),
            restart_search: false,
        }
    }

    pub fn task(&self, key: &TaskKey) -> Option<&TaskState> {
        self.tasks.get(key)
    }

    pub fn offer_settled(&self, offer: &DriverOffer) -> bool {
        matches!(
            self.tasks.get(&TaskKey::Device(offer.instance_id.clone())),
            Some(TaskState::Done { .. }) | Some(TaskState::Kept)
        )
    }

    pub fn pending_count(&self) -> usize {
        self.offers.values().filter(|o| !self.offer_settled(o)).count()
            + self.components.iter().filter(|component| component.state == ComponentState::Outdated).count()
    }

    pub fn device(&self, instance_id: &str) -> Option<&Device> {
        self.devices.iter().find(|d| d.instance_id == instance_id)
    }

    fn task_running(&self, key: &TaskKey) -> bool {
        self.tasks.get(key).map(|t| t.is_running()).unwrap_or(false)
    }

    pub fn update_all_jobs(&self) -> Vec<InstallJob> {
        let mut jobs: Vec<InstallJob> = self
            .devices
            .iter()
            .filter(|device| !device.is_sensitive(self.laptop))
            .filter_map(|device| {
                let offer = self.offers.get(&device.instance_id)?;
                if self.offer_settled(offer) || self.task_running(&TaskKey::Device(device.instance_id.clone())) {
                    return None;
                }
                Some(InstallJob::Driver(device.clone(), offer.clone()))
            })
            .collect();
        jobs.extend(
            self.components
                .iter()
                .filter(|c| c.state == ComponentState::Outdated)
                .filter(|c| !self.task_running(&TaskKey::Component(c.id)))
                .map(|c| InstallJob::Component(c.id)),
        );
        jobs
    }
}

pub struct ToastMessage {
    pub text: String,
    pub is_error: bool,
    pub expires_at: Instant,
}

enum WorkerNotice {
    None,
    Synced,
    TweakDone(TweakId, bool),
    TweakUnconfirmed(TweakId),
    ActionDone(ActionId, String),
    PresetDone(usize),
    RestoredAll(usize),
    Imported(usize),
    AppRemoved(String),
    AppKept(String),
    AppxRemoved(AppxRemovalReport),
    Failed(Issue),
}

enum Issue {
    Startup(startup::StartupError),
    Uninstall(String, apps::UninstallError),
    Appx(debloat::AppxError),
    Action(crate::tweaks::ActionIssue),
    Tweak(Vec<TweakIssue>),
}

struct WorkerResult {
    states: TweakStates,
    backup: BackupStore,
    notice: WorkerNotice,
    undo_entry: Option<UndoEntry>,
    undo_succeeded: bool,
    restored_tweaks: Vec<TweakId>,
    apps: Option<Vec<InstalledApp>>,
    startup: Option<Result<Vec<StartupItem>, String>>,
}

enum UndoEntry {
    Tweak(TweakId, bool),
    Startup(String, bool),
}

impl UndoEntry {
    fn command(&self) -> PendingCommand {
        match self {
            Self::Tweak(id, enabled) => PendingCommand::UndoTweak(*id, *enabled),
            Self::Startup(id, enabled) => PendingCommand::UndoStartup(id.clone(), *enabled),
        }
    }
}

enum ConfirmTarget {
    Tweak(TweakId),
    App(InstalledApp),
    Profile(Vec<(TweakId, bool)>, bool),
    BloatRemoval(AppxRemovalRequest, Vec<String>),
    BloatReport(AppxRemovalReport),
    Drivers(Vec<InstallJob>),
    DriversNoRestore(Vec<InstallJob>, RestoreIssue),
    Rollback(HistoryEntry),
    RestoreAll,
    Action(ActionId),
}

struct IconResult {
    generation: u64,
    id: String,
    image: Option<image::RgbaImage>,
}

pub struct OverloadApp {
    settings: AppSettings,
    sys: SystemInfo,
    states: TweakStates,
    backup: BackupStore,
    chrome_needs_refresh: bool,
    last_dark: Option<bool>,
    last_system_theme: Option<egui::Theme>,
    cjk_loaded: bool,
    logo_src: Option<[image::RgbaImage; 2]>,
    logo_cache: Vec<(u32, [TextureHandle; 2])>,
    icon_ppp: f32,
    settings_open: bool,
    search_query: String,
    focus_search_next: bool,
    busy: bool,
    pending_confirm: Option<ConfirmTarget>,
    apps: Vec<InstalledApp>,
    apps_loaded: bool,
    startup_items: Option<Result<Vec<StartupItem>, String>>,
    factory_selection: HashSet<String>,
    app_icons: HashMap<String, Option<TextureHandle>>,
    icon_px: u32,
    icon_gen: Arc<AtomicU64>,
    icon_rx: Receiver<IconResult>,
    icon_tx: Sender<IconResult>,
    undo_stack: Vec<UndoEntry>,
    toast: Option<ToastMessage>,
    rx: Receiver<WorkerResult>,
    tx: Sender<WorkerResult>,
    drivers: DriverPage,
    driver_rx: Receiver<(u64, DriverEvent)>,
    driver_tx: Sender<(u64, DriverEvent)>,
}

fn category_glyph(cat: Category) -> &'static str {
    match cat {
        Category::Overview => icon::HOME,
        Category::AiCopilot => icon::ROBOT,
        Category::WindowsUpdate => icon::SYNC,
        Category::Privacy => icon::SHIELD,
        Category::DebloatUi => icon::APPS,
        Category::Performance => icon::SPEED,
        Category::Maintenance => icon::BROOM,
        Category::Network => icon::GLOBE,
        Category::Apps => icon::PACKAGE,
        Category::Drivers => icon::DEVICES,
        Category::Defender => icon::DEFENDER,
    }
}

impl OverloadApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = AppSettings::load();
        let sys = SystemInfo::detect();
        let backup = BackupStore::load();
        let (tx, rx) = mpsc::channel();
        let (icon_tx, icon_rx) = mpsc::channel();
        let (driver_tx, driver_rx) = mpsc::channel();

        let cjk_loaded = if settings.language == Language::Zh {
            crate::load_windows_fonts(&cc.egui_ctx, true);
            true
        } else {
            false
        };

        let is_dark = Self::resolve_dark(settings.theme_mode, sys.system_dark_mode);
        apply_window_chrome(Self::extract_hwnd(cc), sys.build_number, is_dark);
        GlassPalette::build(is_dark).apply_to_egui(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|options| options.zoom_with_keyboard = false);

        let hwnd = Self::extract_hwnd(cc);
        crate::system::dwm::apply_window_icon(hwnd);
        let drivers = DriverPage::new(settings.drivers_show_current);

        let mut app = Self {
            settings,
            sys,
            states: TweakStates::default(),
            backup,
            chrome_needs_refresh: false,
            last_dark: Some(is_dark),
            last_system_theme: None,
            cjk_loaded,
            logo_src: Self::load_logo_sources(),
            logo_cache: Vec::new(),
            icon_ppp: cc.egui_ctx.pixels_per_point(),
            settings_open: false,
            search_query: String::new(),
            focus_search_next: false,
            busy: false,
            pending_confirm: None,
            apps: Vec::new(),
            apps_loaded: false,
            startup_items: None,
            factory_selection: HashSet::new(),
            app_icons: HashMap::new(),
            icon_px: 0,
            icon_gen: Arc::new(AtomicU64::new(0)),
            icon_rx,
            icon_tx,
            undo_stack: Vec::new(),
            toast: None,
            rx,
            tx,
            drivers,
            driver_rx,
            driver_tx,
        };

        app.spawn_rescan(cc.egui_ctx.clone());
        app
    }

    fn load_logo_sources() -> Option<[image::RgbaImage; 2]> {
        let dark = image::load_from_memory(APP_LOGO_PNG).ok()?.to_rgba8();
        let mut light = dark.clone();
        for px in light.chunks_exact_mut(4) {
            let r = px[0] as i16;
            let g = px[1] as i16;
            let b = px[2] as i16;
            let a = px[3];
            if a > 0 && (r - g).abs() <= 40 && (r - b).abs() <= 40 && r > 120 {
                px[0] = 26;
                px[1] = 30;
                px[2] = 46;
            }
        }
        let mut pair = [dark, light];
        for img in pair.iter_mut() {
            for px in img.chunks_exact_mut(4) {
                let a = px[3] as u16;
                for c in px.iter_mut().take(3) {
                    *c = ((*c as u16 * a + 127) / 255) as u8;
                }
            }
        }
        Some(pair)
    }

    fn logo_texture(
        &mut self,
        ctx: &egui::Context,
        logical: f32,
        is_dark: bool,
    ) -> Option<(TextureId, f32)> {
        let ppp = ctx.pixels_per_point();
        let px = (logical * ppp).round().max(1.0) as u32;
        let slot = if is_dark { 0 } else { 1 };
        if let Some((_, pair)) = self.logo_cache.iter().find(|(size, _)| *size == px) {
            return Some((pair[slot].id(), px as f32 / ppp));
        }
        let src = self.logo_src.as_ref()?;
        let pair = [0usize, 1usize].map(|i| {
            let mut resized =
                image::imageops::resize(&src[i], px, px, image::imageops::FilterType::Lanczos3);
            for p in resized.chunks_exact_mut(4) {
                let a = p[3];
                p[0] = p[0].min(a);
                p[1] = p[1].min(a);
                p[2] = p[2].min(a);
            }
            let img = ColorImage::from_rgba_premultiplied([px as usize, px as usize], resized.as_raw());
            ctx.load_texture(format!("overload_logo_{}_{}", i, px), img, TextureOptions::LINEAR)
        });
        let id = pair[slot].id();
        if self.logo_cache.len() >= 4 {
            let _ = self.logo_cache.remove(0);
        }
        self.logo_cache.push((px, pair));
        Some((id, px as f32 / ppp))
    }

    fn start_icon_loader(&mut self, ctx: &egui::Context) {
        let px = (LEAD_ICON_SIZE * ctx.pixels_per_point()).round().clamp(16.0, 256.0) as u32;
        if px != self.icon_px {
            self.app_icons.clear();
            self.icon_px = px;
        }
        let startup = self.startup_items.as_ref().and_then(|result| result.as_ref().ok());
        let sources: Vec<_> = self.apps.iter().map(|app| (&app.id, &app.icon))
            .chain(startup.into_iter().flatten().map(|item| (&item.id, &item.icon)))
            .collect();
        let live: HashSet<&str> = sources.iter().map(|(id, _)| id.as_str()).collect();
        self.app_icons.retain(|id, _| live.contains(id.as_str()));
        let mut jobs: Vec<(String, IconSource)> = Vec::new();
        for (id, icon) in sources {
            if self.app_icons.contains_key(id) {
                continue;
            }
            match icon {
                Some(source) => jobs.push((id.clone(), source.clone())),
                None => {
                    self.app_icons.insert(id.clone(), None);
                }
            }
        }
        let generation = self.icon_gen.fetch_add(1, Ordering::Relaxed) + 1;
        if jobs.is_empty() {
            return;
        }
        let current = Arc::clone(&self.icon_gen);
        let tx = self.icon_tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            for (id, source) in jobs {
                if current.load(Ordering::Relaxed) != generation {
                    return;
                }
                let image = apps::load_app_icon(&source, px);
                if tx.send(IconResult { generation, id, image }).is_err() {
                    return;
                }
                ctx.request_repaint_after(Duration::from_millis(60));
            }
            ctx.request_repaint();
        });
    }

    fn receive_icons(&mut self, ctx: &egui::Context) {
        let current = self.icon_gen.load(Ordering::Relaxed);
        while let Ok(IconResult { generation, id, image }) = self.icon_rx.try_recv() {
            if generation != current {
                continue;
            }
            let texture = image.map(|img| {
                let size = [img.width() as usize, img.height() as usize];
                ctx.load_texture(
                    format!("app_icon_{}", id),
                    ColorImage::from_rgba_premultiplied(size, img.as_raw()),
                    TextureOptions::LINEAR,
                )
            });
            self.app_icons.insert(id, texture);
        }
    }

    fn resolve_dark(mode: ThemeMode, sys_dark: bool) -> bool {
        match mode {
            ThemeMode::Auto => sys_dark,
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        }
    }

    fn extract_hwnd<T: HasWindowHandle>(source: &T) -> isize {
        if let Ok(handle) = source.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                return win32.hwnd.get();
            }
        }
        0
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            is_error,
            expires_at: Instant::now() + Duration::from_secs(4),
        });
    }

    fn spawn_rescan(&mut self, ctx: egui::Context) {
        if self.busy {
            return;
        }
        self.busy = true;
        let sys = self.sys.clone();
        let backup = self.backup.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            defender::ensure_self_exclusion();
            let states = scan_all(&sys);
            let _ = tx.send(WorkerResult {
                states,
                backup,
                notice: WorkerNotice::None,
                undo_entry: None,
                undo_succeeded: false,
                restored_tweaks: Vec::new(),
                apps: None,
                startup: None,
            });
            ctx.request_repaint();
        });
    }

    fn review_profile(&mut self, mut changes: Vec<(TweakId, bool)>, preset: bool) {
        let strings = Strings::new(self.settings.language);
        changes.retain(|&(id, desired)| {
            let status = self.states.status(id);
            should_change_profile(status, desired, self.backup.has_backup(id.key()))
        });
        changes.sort_by_key(|&(id, desired)| (desired, id));
        if changes.is_empty() {
            self.show_toast(strings.profile_no_changes(), false);
        } else {
            self.pending_confirm = Some(ConfirmTarget::Profile(changes, preset));
        }
    }

    fn review_appx_removal(&mut self, request: AppxRemovalRequest) {
        let names: Vec<_> = self.states.bloat_apps.iter()
            .filter(|app| !app.protected && request.package_ids.contains(&app.package_id))
            .map(|app| app.display_name.clone())
            .collect();
        if !names.is_empty() {
            self.pending_confirm = Some(ConfirmTarget::BloatRemoval(request, names));
        }
    }

    fn dispatch_command(&mut self, cmd: PendingCommand, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        let cmd = match cmd {
            PendingCommand::RequestConfirmation(id) => {
                self.pending_confirm = Some(ConfirmTarget::Tweak(id));
                return;
            }
            PendingCommand::RequestUninstall(app) => {
                self.pending_confirm = Some(ConfirmTarget::App(app));
                return;
            }
            PendingCommand::RequestRestoreAll => {
                if self.backup.count() > 0 {
                    self.pending_confirm = Some(ConfirmTarget::RestoreAll);
                }
                return;
            }
            PendingCommand::RequestAction(action) => {
                self.pending_confirm = Some(ConfirmTarget::Action(action));
                return;
            }
            PendingCommand::ApplyPreset(preset) => {
                self.review_profile(preset.tweaks(&self.sys).into_iter().map(|id| (id, true)).collect(), true);
                return;
            }
            PendingCommand::ConfirmBloatRemoval | PendingCommand::RunAction(ActionId::RemoveBloatwareAppx) => {
                self.settings.apps_section = AppsSection::Factory;
                self.select_category(Category::Apps);
                return;
            }
            PendingCommand::ReviewAppxRemoval(request) => {
                self.review_appx_removal(request);
                return;
            }
            other => other,
        };
        if matches!(cmd, PendingCommand::RescanAll) && self.drivers_visible() {
            self.start_driver_search(ctx);
        }
        self.busy = true;
        let rescan_apps = self.apps_loaded;
        let rescan_startup = self.startup_items.is_some();
        let sys = self.sys.clone();
        let mut backup = self.backup.clone();
        let mut cur_states = self.states.clone();
        let tx = self.tx.clone();
        let repaint_ctx = ctx.clone();

        thread::spawn(move || {
            let mut apps_result: Option<Vec<InstalledApp>> = None;
            let mut startup_result = None;
            let mut undo_succeeded = false;
            let mut restored_tweaks = Vec::new();
            let (notice, undo_entry, need_full_scan) = match cmd {
                PendingCommand::ToggleTweak(id, target) => {
                    let previous = cur_states.status(id);
                    let result = apply_tweak_reported(id, target, &mut backup, &sys);
                    refresh_tweak_state(&mut cur_states, id, &sys);
                    match result {
                        Ok(_) => {
                            let status = cur_states.status(id);
                            let undo = (status != previous && id != TweakId::RemoveCopilot)
                                .then_some(UndoEntry::Tweak(id, !target));
                            let notice = if matches!(status, TweakStatus::Partial | TweakStatus::Unverified | TweakStatus::RestartNeeded)
                                || status.applied() != target && status != TweakStatus::Absent
                            {
                                WorkerNotice::TweakUnconfirmed(id)
                            } else {
                                WorkerNotice::TweakDone(id, target)
                            };
                            (notice, undo, false)
                        }
                        Err(err) => (WorkerNotice::Failed(Issue::Tweak(vec![err])), None, false),
                    }
                }
                PendingCommand::UndoTweak(id, target) => {
                    let result = apply_tweak_reported(id, target, &mut backup, &sys);
                    refresh_tweak_state(&mut cur_states, id, &sys);
                    match result {
                        Ok(_) => {
                            undo_succeeded = true;
                            (WorkerNotice::TweakDone(id, target), None, false)
                        }
                        Err(err) => (WorkerNotice::Failed(Issue::Tweak(vec![err])), None, false),
                    }
                }
                PendingCommand::RevertSingleBackup(id) => {
                    let result = revert_tweak(id, &mut backup, &sys);
                    refresh_tweak_state(&mut cur_states, id, &sys);
                    match result {
                        Ok(_) => {
                            restored_tweaks.push(id);
                            (WorkerNotice::TweakDone(id, false), None, false)
                        }
                        Err(err) => (WorkerNotice::Failed(Issue::Tweak(vec![err])), None, false),
                    }
                }
                PendingCommand::RestoreAllBackups => {
                    let mut keys: Vec<String> = backup.entries.keys().cloned().collect();
                    keys.sort_by_key(|key| key != TweakId::UpdatesSafePause.key());
                    let mut errs = Vec::new();
                    let mut restored = 0usize;
                    for key in keys {
                        if let Some(id) = TweakId::from_key(&key) {
                            match revert_tweak(id, &mut backup, &sys) {
                                Ok(_) => {
                                    restored_tweaks.push(id);
                                    restored += 1;
                                }
                                Err(e) => errs.push(e),
                            }
                        } else {
                            match backup.restore_entry(&key) {
                                Ok(_) => restored += 1,
                                Err(e) => errs.push(TweakIssue::Raw(e)),
                            }
                        }
                    }
                    let n = if errs.is_empty() {
                        WorkerNotice::RestoredAll(restored)
                    } else {
                        WorkerNotice::Failed(Issue::Tweak(errs))
                    };
                    (n, None, true)
                }
                PendingCommand::RunAction(action) => match run_action(action, &mut backup) {
                    Ok(detail) => {
                        if matches!(
                            action,
                            ActionId::SetDnsCloudflare
                                | ActionId::SetDnsGoogle
                                | ActionId::SetDnsQuad9
                                | ActionId::SetDnsDhcp
                                | ActionId::RestoreDnsOriginal
                        ) {
                            cur_states.current_dns = network::detect_current_dns();
                        }
                        (WorkerNotice::ActionDone(action, detail), None, false)
                    }
                    Err(err) => (WorkerNotice::Failed(Issue::Action(err)), None, false),
                },
                PendingCommand::RescanAll => {
                    if rescan_apps {
                        apps_result = Some(apps::scan_installed_apps());
                    }
                    if rescan_startup {
                        startup_result = Some(startup::list_startup_items());
                    }
                    (WorkerNotice::Synced, None, true)
                }
                PendingCommand::ScanApps => {
                    apps_result = Some(apps::scan_installed_apps());
                    (WorkerNotice::None, None, false)
                }
                PendingCommand::ScanStartup => {
                    startup_result = Some(startup::list_startup_items());
                    (WorkerNotice::None, None, false)
                }
                PendingCommand::ToggleStartup(item) => {
                    let outcome = startup::toggle_startup_item(&item);
                    startup_result = Some(startup::list_startup_items());
                    match outcome {
                        Ok(_) => (WorkerNotice::None, Some(UndoEntry::Startup(item.id, item.status.is_enabled())), false),
                        Err(err) => (WorkerNotice::Failed(Issue::Startup(err)), None, false),
                    }
                }
                PendingCommand::UndoStartup(id, enabled) => {
                    let outcome = startup::list_startup_items()
                        .map_err(startup::StartupError::Windows)
                        .and_then(|items| {
                            let item = items.iter().find(|item| item.id == id)
                                .ok_or(startup::StartupError::Missing)?;
                            if item.status.is_enabled() == enabled {
                                Ok(item.status)
                            } else {
                                startup::set_startup_enabled(item, enabled)
                            }
                        });
                    startup_result = Some(startup::list_startup_items());
                    match outcome {
                        Ok(_) => {
                            undo_succeeded = true;
                            (WorkerNotice::None, None, false)
                        }
                        Err(err) => {
                            undo_succeeded = !matches!(
                                err,
                                startup::StartupError::AccessDenied | startup::StartupError::Windows(_)
                            );
                            (WorkerNotice::Failed(Issue::Startup(err)), None, false)
                        }
                    }
                }
                PendingCommand::UninstallApp(app) => {
                    let outcome = apps::uninstall_app(&app);
                    let fresh = apps::scan_installed_apps();
                    let removed = !apps::is_still_installed(&app, &fresh);
                    if app.bloat {
                        cur_states.refresh_bloat_apps();
                    }
                    apps_result = Some(fresh);
                    let notice = match outcome {
                        Err(err) => WorkerNotice::Failed(Issue::Uninstall(app.name.clone(), err)),
                        _ if removed => WorkerNotice::AppRemoved(app.name.clone()),
                        _ => WorkerNotice::AppKept(app.name.clone()),
                    };
                    (notice, None, false)
                }
                PendingCommand::RemoveAppx(request) => {
                    let result = debloat::remove_appx_packages(&request);
                    cur_states.refresh_bloat_apps();
                    if rescan_apps {
                        apps_result = Some(apps::scan_installed_apps());
                    }
                    let notice = match result {
                        Ok(report) => WorkerNotice::AppxRemoved(report),
                        Err(err) => WorkerNotice::Failed(Issue::Appx(err)),
                    };
                    (notice, None, false)
                }
                PendingCommand::ApplyReviewedProfile(changes, preset) => {
                    let mut applied = 0usize;
                    let mut errs = Vec::new();
                    for (id, desired) in changes {
                        let status = read_tweak_status(id, &sys);
                        if !should_change_profile(status, desired, backup.has_backup(id.key())) {
                            continue;
                        }
                        let outcome = apply_tweak_reported(id, desired, &mut backup, &sys);
                        refresh_tweak_state(&mut cur_states, id, &sys);
                        match outcome {
                            Ok(_) => {
                                applied += 1;
                                restored_tweaks.push(id);
                            }
                            Err(err) => errs.push(err),
                        }
                    }
                    let notice = if !errs.is_empty() {
                        WorkerNotice::Failed(Issue::Tweak(errs))
                    } else if preset {
                        WorkerNotice::PresetDone(applied)
                    } else {
                        WorkerNotice::Imported(applied)
                    };
                    (notice, None, false)
                }
                PendingCommand::RequestConfirmation(_)
                | PendingCommand::RequestUninstall(_)
                | PendingCommand::RequestRestoreAll
                | PendingCommand::RequestAction(_)
                | PendingCommand::ApplyPreset(_)
                | PendingCommand::ConfirmBloatRemoval
                | PendingCommand::ReviewAppxRemoval(_) => {
                    (WorkerNotice::None, None, false)
                }
            };

            let states = if need_full_scan {
                defender::ensure_self_exclusion();
                scan_all(&sys)
            } else {
                cur_states
            };

            let _ = tx.send(WorkerResult {
                states,
                backup,
                notice,
                undo_entry,
                undo_succeeded,
                restored_tweaks,
                apps: apps_result,
                startup: startup_result,
            });
            repaint_ctx.request_repaint();
        });
    }

    fn export_profile(&mut self, strings: &Strings, frame: &eframe::Frame) {
        let mut map = BTreeMap::new();
        for (&id, &status) in &self.states.statuses {
            let desired = match status {
                TweakStatus::On => true,
                TweakStatus::Off => false,
                _ => continue,
            };
            map.insert(id.key().to_string(), desired);
        }
        let export = ProfileExport {
            app: "Overload Optimizer".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            tweaks: map,
        };
        if let Some(path) = rfd::FileDialog::new()
            .set_parent(frame)
            .set_file_name("overload-profile.json")
            .add_filter("JSON", &["json"])
            .save_file()
        {
            match export.save_to_file(&path) {
                Ok(()) => self.show_toast(strings.toast_exported(), false),
                Err(e) => self.show_toast(strings.profile_error(e), true),
            }
        }
    }

    fn import_profile(&mut self, strings: &Strings, frame: &eframe::Frame) {
        if let Some(path) = rfd::FileDialog::new()
            .set_parent(frame)
            .add_filter("JSON", &["json"])
            .pick_file()
        {
            match ProfileExport::load_from_file(&path) {
                Ok(profile) => {
                    let changes = profile.tweaks.into_iter().filter_map(|(key, desired)| {
                        TweakId::from_key(&key).map(|id| (id, desired))
                    }).collect();
                    self.review_profile(changes, false);
                }
                Err(e) => self.show_toast(strings.profile_error(e), true),
            }
        }
    }


    fn handle_hotkeys(&mut self, ctx: &egui::Context, pending: &mut Vec<PendingCommand>) {
        let drivers_shortcut = ctx.input(|i| {
            i.modifiers.matches_exact(egui::Modifiers::COMMAND) && i.key_pressed(Key::Minus)
        });
        if self.pending_confirm.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if let Some(target) = self.pending_confirm.take() {
                    self.dismiss_confirm(target, ctx);
                }
            }
            return;
        }

        let typing = ctx.wants_keyboard_input();
        if drivers_shortcut && !typing {
            self.select_category(Category::Drivers);
        }
        let mut trigger_undo = false;
        let mut toggle_theme = false;
        let mut open_settings = false;

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            if ctrl && i.key_pressed(Key::F) {
                self.focus_search_next = true;
            }
            if i.key_pressed(Key::Escape) && !self.search_query.is_empty() {
                self.search_query.clear();
            }
            if typing {
                return;
            }
            if (ctrl && i.key_pressed(Key::R)) || i.key_pressed(Key::F5) {
                pending.push(PendingCommand::RescanAll);
            }
            if ctrl && i.key_pressed(Key::Z) {
                trigger_undo = true;
            }
            if ctrl && i.key_pressed(Key::T) {
                toggle_theme = true;
            }
            if ctrl && i.key_pressed(Key::Comma) {
                open_settings = true;
            }
            if ctrl {
                let num_keys = [
                    Key::Num1,
                    Key::Num2,
                    Key::Num3,
                    Key::Num4,
                    Key::Num5,
                    Key::Num6,
                    Key::Num7,
                    Key::Num8,
                    Key::Num9,
                    Key::Num0,
                ];
                for (idx, key) in num_keys.iter().enumerate() {
                    if i.key_pressed(*key) {
                        if let Some(cat) = Category::from_hotkey_index(idx) {
                            self.select_category(cat);
                        }
                    }
                }
            }
        });

        if trigger_undo && !self.busy {
            if let Some(entry) = self.undo_stack.last() {
                pending.push(entry.command());
            }
        }

        if toggle_theme {
            self.cycle_theme();
        }

        if open_settings {
            self.open_settings();
        }
    }

    fn dismiss_confirm(&mut self, target: ConfirmTarget, ctx: &egui::Context) {
        if matches!(target, ConfirmTarget::DriversNoRestore(..))
            && std::mem::take(&mut self.drivers.restart_search)
        {
            self.start_driver_search(ctx);
        }
    }

    fn open_settings(&mut self) {
        self.settings_open = true;
        self.search_query.clear();
    }

    fn ensure_cjk_font(&mut self, ctx: &egui::Context) {
        if !self.cjk_loaded {
            crate::load_windows_fonts(ctx, true);
            self.cjk_loaded = true;
            ctx.request_repaint();
        }
    }

    fn cycle_theme(&mut self) {
        let next = match self.settings.theme_mode {
            ThemeMode::Auto => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Auto,
        };
        self.set_theme(next);
    }

    fn set_theme(&mut self, mode: ThemeMode) {
        self.settings.theme_mode = mode;
        self.settings.save();
        self.chrome_needs_refresh = true;
    }

    fn set_language(&mut self, lang: Language, ctx: &egui::Context) {
        self.settings.language = lang;
        if lang == Language::Zh {
            self.ensure_cjk_font(ctx);
        }
        self.settings.save();
    }

    fn active_count_for_category(&self, cat: Category) -> usize {
        TweakId::by_category(cat)
            .into_iter()
            .filter(|id| self.states.active.get(id).copied().unwrap_or(false))
            .count()
    }

    fn select_category(&mut self, cat: Category) {
        self.settings.active_category = cat;
        self.settings_open = false;
        self.search_query.clear();
        self.sys.tamper_protection_on = detect_tamper_protection();
        self.settings.save();
    }

    fn drivers_visible(&self) -> bool {
        !self.settings_open
            && self.search_query.trim().is_empty()
            && self.settings.active_category == Category::Drivers
    }

    fn driver_notify(ctx: &egui::Context) -> drivers::Notify {
        let ctx = ctx.clone();
        Arc::new(move || ctx.request_repaint())
    }

    fn ensure_component_icons(&mut self, ctx: &egui::Context) {
        let px = (LEAD_ICON_SIZE * ctx.pixels_per_point()).round().clamp(16.0, 256.0) as u32;
        let page = &mut self.drivers;
        if page.component_icon_px == px {
            return;
        }
        page.component_icon_px = px;
        page.component_icons = ComponentId::ALL
            .into_iter()
            .filter_map(|id| {
                let image = runtimes::component_icon(id, px)?;
                let size = [image.width() as usize, image.height() as usize];
                let texture = ctx.load_texture(
                    format!("component_icon_{id:?}"),
                    ColorImage::from_rgba_premultiplied(size, image.as_raw()),
                    TextureOptions::LINEAR,
                );
                Some((id, texture))
            })
            .collect();
    }

    fn start_driver_icon_loader(&mut self, ctx: &egui::Context, refresh: bool) {
        let page = &mut self.drivers;
        let px = (LEAD_ICON_SIZE * ctx.pixels_per_point()).round().clamp(16.0, 256.0) as u32;
        if !refresh && page.icon_px == px {
            return;
        }
        if page.icon_px != px {
            page.icons.clear();
            page.icon_px = px;
        }
        let request = page.icon_request.fetch_add(1, Ordering::Relaxed) + 1;
        let ids: Vec<_> = page
            .devices
            .iter()
            .map(|device| device.instance_id.clone())
            .collect();
        if ids.is_empty() {
            page.icons.clear();
            return;
        }
        let current = Arc::clone(&page.icon_request);
        let tx = self.driver_tx.clone();
        let notify = Self::driver_notify(ctx);
        thread::spawn(move || {
            let mut images = Vec::with_capacity(ids.len());
            for id in ids {
                if current.load(Ordering::Relaxed) != request {
                    return;
                }
                if let Some(image) = drivers::load_device_icon(&id, px) {
                    images.push((id, image));
                }
            }
            let _ = tx.send((0, DriverEvent::Icons { request, images }));
            notify();
        });
    }

    fn start_driver_search(&mut self, ctx: &egui::Context) {
        if self.drivers.installing || self.drivers.searching {
            return;
        }
        let page = &mut self.drivers;
        page.restart_search = false;
        page.started = true;
        page.searching = true;
        page.search_cancelled = false;
        page.search_cancel = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&page.search_cancel);
        page.generation += 1;
        page.offers.clear();
        page.progress = (0, 0);
        page.wu_blocked = false;
        page.failed_sources.clear();
        page.components_loaded = false;
        page.tasks.clear();
        let generation = page.generation;
        let build = self.sys.build_number;
        let tx = self.driver_tx.clone();
        let notify = Self::driver_notify(ctx);
        thread::spawn(move || drivers::run_search(generation, build, tx, notify, cancel));
    }

    fn start_driver_jobs(&mut self, jobs: Vec<InstallJob>, skip_restore: bool, ctx: &egui::Context) {
        if jobs.is_empty() || self.drivers.installing || self.drivers.searching {
            return;
        }
        self.drivers.installing = true;
        for job in &jobs {
            self.drivers.tasks.insert(job.key(), TaskState::Queued);
        }
        let tx = self.driver_tx.clone();
        let notify = Self::driver_notify(ctx);
        thread::spawn(move || drivers::run_installs(jobs, skip_restore, tx, notify));
    }

    fn request_driver_jobs(&mut self, jobs: Vec<InstallJob>, ctx: &egui::Context) {
        if jobs.is_empty() || self.drivers.installing || self.drivers.searching {
            return;
        }
        let laptop = self.drivers.laptop;
        let sensitive = jobs.iter().any(|job| match job {
            InstallJob::Driver(device, _) => device.is_sensitive(laptop),
            _ => false,
        });
        if sensitive {
            self.pending_confirm = Some(ConfirmTarget::Drivers(jobs));
        } else {
            self.start_driver_jobs(jobs, false, ctx);
        }
    }

    fn open_driver_backups(&mut self) {
        let dir = drivers::driver_backup_dir();
        if let Err(err) = std::fs::create_dir_all(&dir) {
            self.show_toast(err.to_string(), true);
            return;
        }
        let path = dir.to_string_lossy().to_string();
        if let Err(err) = crate::system::exec::spawn_detached("explorer.exe", &[&path]) {
            self.show_toast(err, true);
        }
    }

    fn handle_driver_action(&mut self, action: UiAction, ctx: &egui::Context) {
        match action {
            UiAction::DriverRescan => self.start_driver_search(ctx),
            UiAction::DriverCancelSearch => {
                let page = &mut self.drivers;
                page.search_cancel.store(true, Ordering::Relaxed);
                page.generation += 1;
                page.searching = false;
                page.search_cancelled = true;
                page.restart_search = false;
            }
            UiAction::DriverInstall(instance_id) => {
                let job = self.drivers.device(&instance_id).cloned().and_then(|device| {
                    let offer = self.drivers.offers.get(&instance_id)?.clone();
                    Some(InstallJob::Driver(device, offer))
                });
                if let Some(job) = job {
                    self.request_driver_jobs(vec![job], ctx);
                }
            }
            UiAction::DriverUpdateAll => {
                let jobs = self.drivers.update_all_jobs();
                self.start_driver_jobs(jobs, false, ctx);
            }
            UiAction::DriverRollback(instance_id) => {
                if self.drivers.installing || self.drivers.searching {
                    return;
                }
                if let Some(entry) = self.drivers.history.iter().find(|e| e.instance_id == instance_id) {
                    self.pending_confirm = Some(ConfirmTarget::Rollback(entry.clone()));
                }
            }
            UiAction::ComponentInstall(id) => {
                self.start_driver_jobs(vec![InstallJob::Component(id)], true, ctx);
            }
            UiAction::ToggleCurrentDrivers => {
                self.drivers.show_current = !self.drivers.show_current;
                self.settings.drivers_show_current = self.drivers.show_current;
                self.settings.save();
            }
            UiAction::OpenDriverBackups => self.open_driver_backups(),
            _ => {}
        }
    }

    fn receive_driver_events(&mut self, strings: &Strings, ctx: &egui::Context) {
        let mut refresh_icons = false;
        while let Ok((generation, event)) = self.driver_rx.try_recv() {
            if generation != 0 && generation != self.drivers.generation {
                continue;
            }
            let page = &mut self.drivers;
            match event {
                DriverEvent::Devices(list) => {
                    let live: HashSet<_> = list.iter().map(|device| device.instance_id.as_str()).collect();
                    page.icons.retain(|id, _| live.contains(id.as_str()));
                    page.devices = list;
                    refresh_icons = true;
                }
                DriverEvent::Icons { request, images } => {
                    if refresh_icons || request != page.icon_request.load(Ordering::Relaxed) {
                        continue;
                    }
                    page.icons = images
                        .into_iter()
                        .map(|(id, image)| {
                            let size = [image.width() as usize, image.height() as usize];
                            let texture = ctx.load_texture(
                                format!("driver_icon_{id}"),
                                ColorImage::from_rgba_premultiplied(size, image.as_raw()),
                                TextureOptions::LINEAR,
                            );
                            (id, texture)
                        })
                        .collect();
                }
                DriverEvent::Offers(list) => {
                    for offer in list {
                        let replace = page
                            .offers
                            .get(&offer.instance_id)
                            .map(|current| drivers::better_offer(&offer, current))
                            .unwrap_or(true);
                        if replace {
                            page.offers.insert(offer.instance_id.clone(), offer);
                        }
                    }
                }
                DriverEvent::Progress { done, total } => page.progress = (page.progress.0.max(done), total),
                DriverEvent::SourceFailed(source, reason) => {
                    if !page.failed_sources.iter().any(|(failed, _)| *failed == source) {
                        page.failed_sources.push((source, reason));
                    }
                }
                DriverEvent::WuBlocked => page.wu_blocked = true,
                DriverEvent::Components(list) => {
                    page.components = list;
                    page.components_loaded = true;
                }
                DriverEvent::ComponentRefreshed(status) => {
                    if let Some(slot) = page.components.iter_mut().find(|c| c.id == status.id) {
                        *slot = status;
                    }
                }
                DriverEvent::SearchFinished => {
                    page.searching = false;
                    if std::mem::take(&mut page.restart_search) {
                        self.start_driver_search(ctx);
                    }
                }
                DriverEvent::Task(key, state) => {
                    match (&key, &state) {
                        (TaskKey::Rollback(id), TaskState::Done { .. }) => {
                            page.tasks.remove(&TaskKey::Device(id.clone()));
                        }
                        (TaskKey::Device(id), TaskState::Done { .. }) => {
                            page.tasks.remove(&TaskKey::Rollback(id.clone()));
                        }
                        _ => {}
                    }
                    page.tasks.insert(key, state);
                }
                DriverEvent::DeviceRefreshed(device) => {
                    if let Some(slot) = page.devices.iter_mut().find(|d| d.instance_id == device.instance_id) {
                        *slot = device;
                    }
                }
                DriverEvent::RestoreFailed(jobs, reason) => {
                    page.installing = false;
                    for job in &jobs {
                        page.tasks.remove(&job.key());
                    }
                    self.pending_confirm = Some(ConfirmTarget::DriversNoRestore(jobs, reason));
                }
                DriverEvent::History(list) => page.history = list,
                DriverEvent::BatchFinished { reboot, failed, updated, history_saved } => {
                    page.installing = false;
                    page.reboot_needed |= reboot;
                    refresh_icons |= updated;
                    if failed > 0 {
                        self.show_toast(strings.toast_drivers_failed(failed), true);
                    } else if !history_saved {
                        self.show_toast(strings.toast_drivers_history_failed(), true);
                    } else if updated {
                        self.show_toast(strings.toast_drivers_done(reboot), false);
                    }
                    if std::mem::take(&mut self.drivers.restart_search) {
                        self.start_driver_search(ctx);
                    }
                }
            }
        }
        if refresh_icons {
            self.start_driver_icon_loader(ctx, true);
        }
    }
}

impl eframe::App for OverloadApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let strings = Strings::new(self.settings.language);
        if self.drivers.installing && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.show_toast(strings.toast_close_blocked_installing(), true);
        }

        let mut apps_changed = false;
        while let Ok(res) = self.rx.try_recv() {
            self.busy = false;
            let was_full_block = self.states.active.get(&TweakId::UpdatesFullBlock).copied().unwrap_or(false);
            self.states = res.states;
            self.backup = res.backup;
            self.sys.refresh_dynamic();
            if res.undo_succeeded {
                self.undo_stack.pop();
            }
            self.undo_stack.retain(|entry| {
                !matches!(entry, UndoEntry::Tweak(id, _) if res.restored_tweaks.contains(id))
            });
            if let Some(undo) = res.undo_entry {
                self.undo_stack.push(undo);
            }
            if let Some(list) = res.apps {
                self.apps = list;
                self.apps_loaded = true;
                apps_changed = true;
            }
            if let Some(list) = res.startup {
                if let Some(Ok(existing)) = &self.startup_items {
                    for item in existing {
                        self.app_icons.remove(&item.id);
                    }
                }
                self.startup_items = Some(list);
                apps_changed = true;
            }
            self.factory_selection.retain(|id| self.states.bloat_apps.iter().any(|app| {
                &app.package_id == id && !app.protected
            }));
            let full_block_lifted = was_full_block
                && !self.states.active.get(&TweakId::UpdatesFullBlock).copied().unwrap_or(false);
            if full_block_lifted && self.drivers.started {
                if self.drivers.searching || self.drivers.installing {
                    self.drivers.restart_search = true;
                } else {
                    self.start_driver_search(ctx);
                }
            }
            match res.notice {
                WorkerNotice::None => {}
                WorkerNotice::Synced => self.show_toast(strings.toast_synced(), false),
                WorkerNotice::TweakDone(id, enabled) => {
                    self.show_toast(strings.toast_tweak_done(id, enabled), false);
                }
                WorkerNotice::TweakUnconfirmed(id) => {
                    self.show_toast(format!("{} · {}", strings.tweak_title(id), strings.tweak_status_label(self.states.status(id))), true);
                }
                WorkerNotice::ActionDone(action, detail) => {
                    self.show_toast(strings.toast_action_done(action, &detail), false);
                }
                WorkerNotice::PresetDone(count) => {
                    self.show_toast(strings.toast_preset_done(count), false);
                }
                WorkerNotice::RestoredAll(count) => {
                    self.show_toast(strings.toast_restored_all(count), false);
                }
                WorkerNotice::Imported(count) => {
                    self.show_toast(strings.toast_imported(count), false);
                }
                WorkerNotice::AppRemoved(name) => {
                    self.show_toast(strings.toast_app_removed(&name), false);
                }
                WorkerNotice::AppxRemoved(report) => {
                    self.factory_selection.clear();
                    for item in &report.outcomes {
                        if item.removed_instances == 0 && item.deprovisioned_instances == 0 {
                            continue;
                        }
                        let entry = self.settings.factory_removals.entry(item.package_id.clone()).or_default();
                        entry.name = item.display_name.clone();
                        if report.scope == AppxScope::AllUsers {
                            entry.uninstalled_from_all_users = item.installed_before && !item.installed_after;
                        }
                        if report.deprovision_available && report.deprovision_error.is_none() {
                            entry.deprovisioned = item.provisioned_before && !item.provisioned_after;
                        }
                    }
                    self.settings.save();
                    self.pending_confirm = Some(ConfirmTarget::BloatReport(report));
                }
                WorkerNotice::AppKept(name) => {
                    self.show_toast(strings.toast_app_kept(&name), false);
                }
                WorkerNotice::Failed(issue) => {
                    let text = match &issue {
                        Issue::Startup(err) => strings.startup_error(err),
                        Issue::Uninstall(name, err) => strings.uninstall_error(name, err),
                        Issue::Appx(err) => strings.appx_error(err),
                        Issue::Action(err) => strings.action_issue(err),
                        Issue::Tweak(errs) => errs
                            .iter()
                            .map(|err| strings.tweak_issue(err))
                            .collect::<Vec<_>>()
                            .join(" | "),
                    };
                    self.show_toast(text, true);
                }
            }
        }

        if apps_changed {
            self.start_icon_loader(ctx);
        }
        self.receive_icons(ctx);
        self.receive_driver_events(&strings, ctx);

        if let Some(ref toast) = self.toast {
            if Instant::now() >= toast.expires_at {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        let ppp = ctx.pixels_per_point();
        if (ppp - self.icon_ppp).abs() > 0.001 {
            self.icon_ppp = ppp;
            crate::system::dwm::apply_window_icon(Self::extract_hwnd(frame));
            if self.apps_loaded || self.startup_items.is_some() {
                self.start_icon_loader(ctx);
            }
            if self.drivers.started {
                self.start_driver_icon_loader(ctx, false);
            }
        }

        let system_theme = ctx.input(|i| i.raw.system_theme);
        let mut system_theme_changed = false;
        if system_theme != self.last_system_theme {
            if self.last_system_theme.is_some() {
                self.chrome_needs_refresh = true;
                system_theme_changed = true;
            }
            self.last_system_theme = system_theme;
        }

        if self.chrome_needs_refresh {
            self.chrome_needs_refresh = false;
            self.sys.refresh_dynamic();
        }

        let is_dark = Self::resolve_dark(self.settings.theme_mode, self.sys.system_dark_mode);
        let pal = GlassPalette::build(is_dark);
        if self.last_dark != Some(is_dark) {
            pal.apply_to_egui(ctx);
            apply_window_chrome(Self::extract_hwnd(frame), self.sys.build_number, is_dark);
            self.last_dark = Some(is_dark);
        } else if system_theme_changed {
            apply_window_chrome(Self::extract_hwnd(frame), self.sys.build_number, is_dark);
        }

        let strings = Strings::new(self.settings.language);
        let mut pending: Vec<PendingCommand> = Vec::new();
        let mut ui_actions: Vec<UiAction> = Vec::new();
        self.handle_hotkeys(ctx, &mut pending);

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let screen_rect = ctx.screen_rect();
        let search_id = Id::new("global_search_input");

        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let painter = ui.painter().clone();
                paint_background(&painter, full, &pal);
                if !self.sys.is_windows_11 && !is_maximized {
                    painter.rect_stroke(
                        full,
                        CornerRadius::ZERO,
                        Stroke::new(1.0_f32, pal.surface_border),
                        StrokeKind::Inside,
                    );
                }

                let title_h = 44.0;
                let caption_w = 46.0;
                let title_rect = Rect::from_min_size(full.min, vec2(full.width(), title_h));
                let cy = title_rect.center().y;
                let caption_left = full.right() - caption_w * 3.0;

                let mut x = full.left() + 16.0;
                if let Some((logo_id, side)) = self.logo_texture(ctx, 18.0, is_dark) {
                    let min = pos2(x + 9.0 - side * 0.5, cy - side * 0.5)
                        .round_to_pixels(painter.pixels_per_point());
                    Image::from_texture(SizedTexture::new(logo_id, vec2(side, side)))
                        .paint_at(ui, Rect::from_min_size(min, vec2(side, side)));
                    x += 28.0;
                }
                let name_rect = painter.text(
                    pos2(x, cy),
                    Align2::LEFT_CENTER,
                    "Overload Optimizer",
                    FontId::proportional(12.5),
                    pal.text_secondary,
                );
                let left_end = name_rect.right();

                let mut cap_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            pos2(caption_left, title_rect.top()),
                            title_rect.right_bottom(),
                        ))
                        .layout(Layout::left_to_right(Align::Min)),
                );
                cap_ui.spacing_mut().item_spacing.x = 0.0;
                let cap_size = vec2(caption_w, title_h);
                if caption_button(&mut cap_ui, icon::MINIMIZE, cap_size, false, &pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                let max_glyph = if is_maximized {
                    icon::RESTORE
                } else {
                    icon::MAXIMIZE
                };
                if caption_button(&mut cap_ui, max_glyph, cap_size, false, &pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                }
                if caption_button(&mut cap_ui, icon::CLOSE, cap_size, true, &pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }

                let mut tools_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            pos2(left_end + 12.0, title_rect.top()),
                            pos2(caption_left - 6.0, title_rect.bottom()),
                        ))
                        .layout(Layout::right_to_left(Align::Center)),
                );
                tools_ui.spacing_mut().item_spacing.x = 4.0;
                if icon_button(&mut tools_ui, icon::REFRESH, !self.busy, &pal)
                    .on_hover_text(format!("{} (F5)", strings.btn_rescan()))
                    .clicked()
                {
                    pending.push(PendingCommand::RescanAll);
                }
                let can_undo = !self.busy && !self.undo_stack.is_empty();
                if icon_button(&mut tools_ui, icon::UNDO, can_undo, &pal)
                    .on_hover_text(format!("{} (Ctrl+Z)", strings.btn_undo()))
                    .clicked()
                {
                    if let Some(entry) = self.undo_stack.last() {
                        pending.push(entry.command());
                    }
                }
                if self.busy {
                    tools_ui.add_space(6.0);
                    tools_ui.label(
                        RichText::new(strings.working_label())
                            .size(12.0)
                            .color(pal.text_muted),
                    );
                    tools_ui.add(egui::Spinner::new().size(14.0).color(pal.text_secondary));
                }
                let tools_left = tools_ui.min_rect().left();

                let drag_rect = Rect::from_min_max(
                    title_rect.min,
                    pos2(tools_left.max(title_rect.left()), title_rect.bottom()),
                );
                let drag_resp =
                    ui.interact(drag_rect, Id::new("titlebar_drag"), Sense::click_and_drag());
                if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag_resp.double_clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                }

                let avail_left = left_end + 16.0;
                let avail_right = tools_left - 16.0;
                let search_w = (avail_right - avail_left).min(380.0).max(0.0);
                if search_w >= 120.0 {
                    let sx = (full.center().x - search_w * 0.5)
                        .clamp(avail_left, (avail_right - search_w).max(avail_left));
                    let search_rect =
                        Rect::from_min_size(pos2(sx, cy - 16.0), vec2(search_w, 32.0));
                    let pill_resp =
                        ui.interact(search_rect, Id::new("search_pill"), Sense::click_and_drag());
                    if pill_resp.clicked() {
                        ctx.memory_mut(|m| m.request_focus(search_id));
                    }
                    if pill_resp.hovered() {
                        ctx.set_cursor_icon(CursorIcon::Text);
                    }
                    let focused = ctx.memory(|m| m.has_focus(search_id));
                    let hovered = ui.rect_contains_pointer(search_rect);
                    let fill = if focused || hovered {
                        pal.card_hover
                    } else {
                        pal.card
                    };
                    paint_glass(&painter, search_rect, 16, fill, pal.card_border, &pal);
                    painter.text(
                        pos2(search_rect.left() + 20.0, cy),
                        Align2::CENTER_CENTER,
                        icon::SEARCH,
                        icon_font(13.0),
                        pal.text_muted,
                    );
                    let has_query = !self.search_query.is_empty();
                    let clear_w = if has_query { 30.0 } else { 0.0 };
                    if !has_query && !focused {
                        painter.text(
                            pos2(search_rect.right() - 16.0, cy),
                            Align2::RIGHT_CENTER,
                            "Ctrl+F",
                            FontId::proportional(11.5),
                            pal.text_muted,
                        );
                    }
                    let edit_rect = Rect::from_min_max(
                        pos2(search_rect.left() + 36.0, search_rect.top()),
                        pos2(search_rect.right() - 14.0 - clear_w, search_rect.bottom()),
                    );
                    let mut edit_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(edit_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let resp = edit_ui.add(
                        TextEdit::singleline(&mut self.search_query)
                            .id(search_id)
                            .frame(false)
                            .margin(Margin::ZERO)
                            .font(FontId::proportional(13.0))
                            .text_color(pal.text)
                            .hint_text(
                                RichText::new(strings.search_placeholder()).color(pal.text_muted),
                            )
                            .desired_width(edit_rect.width()),
                    );
                    if self.focus_search_next {
                        resp.request_focus();
                        self.focus_search_next = false;
                    }
                    if has_query {
                        let clear_rect = Rect::from_center_size(
                            pos2(search_rect.right() - 22.0, cy),
                            vec2(24.0, 24.0),
                        );
                        let clear_resp =
                            ui.interact(clear_rect, Id::new("search_clear"), Sense::click());
                        if clear_resp.hovered() {
                            ctx.set_cursor_icon(CursorIcon::PointingHand);
                            painter.rect_filled(clear_rect, CornerRadius::same(12), pal.hover);
                        }
                        painter.text(
                            clear_rect.center(),
                            Align2::CENTER_CENTER,
                            icon::CLOSE,
                            icon_font(9.0),
                            pal.text_secondary,
                        );
                        if clear_resp.clicked() {
                            self.search_query.clear();
                        }
                    }
                } else {
                    self.focus_search_next = false;
                }

                let compact = full.width() < 900.0;
                let nav_w = if compact { 64.0 } else { 236.0 };
                let body_top = title_rect.bottom();
                let nav_rect = Rect::from_min_max(
                    pos2(full.left() + 10.0, body_top + 4.0),
                    pos2(full.left() + nav_w - 10.0, full.bottom() - 10.0),
                );
                let searching = !self.search_query.trim().is_empty()
                    && !search_is_section_local(
                        self.settings.active_category,
                        self.settings_open,
                        self.settings.apps_section,
                    );

                let mut nav_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(nav_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                nav_ui.spacing_mut().item_spacing.y = 2.0;
                let groups = [
                    (
                        strings.group_system(),
                        &[
                            Category::Overview,
                            Category::AiCopilot,
                            Category::WindowsUpdate,
                            Category::Privacy,
                            Category::Defender,
                        ][..],
                    ),
                    (
                        strings.group_tuning(),
                        &[
                            Category::DebloatUi,
                            Category::Performance,
                            Category::Maintenance,
                            Category::Network,
                            Category::Apps,
                            Category::Drivers,
                        ][..],
                    ),
                ];
                let mut clicked_cat: Option<Category> = None;
                for (gi, (label, cats)) in groups.iter().enumerate() {
                    if compact {
                        if gi > 0 {
                            nav_ui.add_space(6.0);
                            let (r, _) = nav_ui.allocate_exact_size(
                                vec2(nav_ui.available_width(), 9.0),
                                Sense::hover(),
                            );
                            nav_ui.painter().hline(
                                (r.left() + 10.0)..=(r.right() - 10.0),
                                r.center().y,
                                Stroke::new(1.0_f32, pal.divider),
                            );
                            nav_ui.add_space(6.0);
                        }
                    } else {
                        if gi > 0 {
                            nav_ui.add_space(12.0);
                        }
                        let (r, _) = nav_ui.allocate_exact_size(
                            vec2(nav_ui.available_width(), 24.0),
                            Sense::hover(),
                        );
                        nav_ui.painter().text(
                            pos2(r.left() + 12.0, r.center().y),
                            Align2::LEFT_CENTER,
                            *label,
                            semibold(11.0),
                            pal.text_muted,
                        );
                    }
                    for cat in cats.iter() {
                        let name = strings.category_name(*cat);
                        let selected = !self.settings_open
                            && !searching
                            && self.settings.active_category == *cat;
                        let count = match *cat {
                            Category::Overview => 0,
                            Category::Drivers => self.drivers.pending_count(),
                            _ => self.active_count_for_category(*cat),
                        };
                        let resp = nav_item(
                            &mut nav_ui,
                            category_glyph(*cat),
                            if compact { None } else { Some(name) },
                            count,
                            selected,
                            &pal,
                        );
                        let resp = if compact {
                            resp.on_hover_text(name)
                        } else {
                            resp
                        };
                        if resp.clicked() {
                            clicked_cat = Some(*cat);
                        }
                    }
                }
                if let Some(cat) = clicked_cat {
                    self.select_category(cat);
                }

                let settings_rect = Rect::from_min_max(
                    pos2(nav_rect.left(), nav_rect.bottom() - 38.0),
                    nav_rect.right_bottom(),
                );
                let mut settings_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(settings_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                let settings_name = strings.settings_title();
                let resp = nav_item(
                    &mut settings_ui,
                    icon::SETTINGS,
                    if compact { None } else { Some(settings_name) },
                    0,
                    self.settings_open && !searching,
                    &pal,
                );
                let resp = if compact {
                    resp.on_hover_text(settings_name)
                } else {
                    resp
                };
                if resp.clicked() {
                    self.open_settings();
                }

                let surface = Rect::from_min_max(
                    pos2(full.left() + nav_w, body_top),
                    pos2(full.right() - 10.0, full.bottom() - 10.0),
                );
                paint_glass(&painter, surface, 16, pal.surface, pal.surface_border, &pal);

                let page_key = if searching {
                    100usize
                } else if self.settings_open {
                    99usize
                } else {
                    self.settings.active_category as usize
                };
                let mut surface_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(surface.shrink(1.0))
                        .layout(Layout::top_down(Align::Min)),
                );
                egui::ScrollArea::vertical()
                    .id_salt(("main_canvas_scroll", page_key))
                    .auto_shrink([false, false])
                    .show(&mut surface_ui, |ui| {
                        let avail = ui.available_width();
                        let col_w = (avail - 64.0).clamp(280.0, 860.0);
                        let margin = ((avail - col_w) * 0.5).max(0.0);
                        ui.add_space(28.0);
                        ui.horizontal(|ui| {
                            ui.add_space((margin - ui.spacing().item_spacing.x).max(0.0));
                            ui.vertical(|ui| {
                                ui.set_width(col_w);
                                if !self.sys.is_admin {
                                    let w = ui.available_width();
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
                                    ui.painter().rect_filled(
                                        r,
                                        CornerRadius::same(12),
                                        pal.danger.gamma_multiply(0.12),
                                    );
                                    ui.painter().text(
                                        pos2(r.left() + 24.0, r.center().y),
                                        Align2::CENTER_CENTER,
                                        icon::WARNING,
                                        icon_font(14.0),
                                        pal.danger,
                                    );
                                    ui.painter().text(
                                        pos2(r.left() + 42.0, r.center().y),
                                        Align2::LEFT_CENTER,
                                        strings.admin_badge_warn(),
                                        FontId::proportional(13.0),
                                        pal.danger,
                                    );
                                    ui.add_space(18.0);
                                }
                                if self.drivers_visible() {
                                    self.ensure_component_icons(ctx);
                                }
                                let overview_logo = self.logo_texture(ctx, 56.0, is_dark);
                                let mut vc = ViewContext {
                                    strings: &strings,
                                    pal: &pal,
                                    sys: &self.sys,
                                    states: &self.states,
                                    backup: &self.backup,
                                    logo: overview_logo,
                                    busy: self.busy,
                                    search_query: &self.search_query,
                                    theme_mode: self.settings.theme_mode,
                                    language: self.settings.language,
                                    apps: &self.apps,
                                    apps_loaded: self.apps_loaded,
                                    apps_section: self.settings.apps_section,
                                    startup_items: self.startup_items.as_ref(),
                                    factory_selection: &self.factory_selection,
                                    factory_all_users: self.settings.factory_all_users,
                                    factory_deprovision: self.settings.factory_deprovision,
                                    factory_removals: &self.settings.factory_removals,
                                    app_icons: &self.app_icons,
                                    drivers: &self.drivers,
                                    commands: &mut pending,
                                    ui_actions: &mut ui_actions,
                                };
                                render_main_view(
                                    ui,
                                    self.settings.active_category,
                                    self.settings_open,
                                    &mut vc,
                                );
                            });
                        });
                        ui.add_space(28.0);
                    });
            });

        handle_window_resize_borders(ctx, screen_rect, self.pending_confirm.is_some());

        let decision = match &self.pending_confirm {
            Some(ConfirmTarget::Tweak(tweak_id)) => {
                let (title, body) = tweak_confirm_text(*tweak_id, &strings);
                render_confirm_modal(ctx, title, body, strings.btn_confirm(), &strings, &pal)
            }
            Some(ConfirmTarget::App(app)) => {
                let title = strings.uninstall_title(&app.name);
                let body = uninstall_confirm_body(app, &strings);
                render_confirm_modal(ctx, &title, &body, strings.btn_uninstall(), &strings, &pal)
            }
            Some(ConfirmTarget::Profile(changes, _)) => {
                let mut body = String::from(strings.profile_review_body());
                for (id, desired) in changes {
                    let label = if *desired { strings.profile_enable_label() } else { strings.btn_revert() };
                    body.push_str(&format!("\n\n{} · {}", label, strings.tweak_title(*id)));
                    if *desired && id.requires_confirmation() {
                        body.push_str(&format!("\n{}", tweak_confirm_text(*id, &strings).1));
                    }
                }
                render_confirm_modal(ctx, strings.profile_review_title(), &body, strings.btn_confirm(), &strings, &pal)
            }
            Some(ConfirmTarget::BloatRemoval(request, names)) => {
                let message = strings.bloat_scope_warning(request.scope, request.deprovision);
                let body = format!("{}\n\n{}", message, names.join("\n"));
                render_confirm_modal(ctx, strings.action_title(ActionId::RemoveBloatwareAppx), &body, strings.btn_confirm(), &strings, &pal)
            }
            Some(ConfirmTarget::BloatReport(report)) => {
                let mut lines: Vec<_> = report.outcomes.iter().map(|item| {
                    let label = strings.appx_outcome_label(item.status);
                    match &item.error {
                        Some(error) => format!("{} · {}\n{}", item.display_name, label, error.lines().next().unwrap_or("")),
                        None => format!("{} · {}", item.display_name, label),
                    }
                }).collect();
                if let Some(error) = &report.deprovision_error {
                    lines.push(error.clone());
                }
                render_confirm_modal(ctx, strings.bloat_report_title(), &lines.join("\n\n"), strings.btn_confirm(), &strings, &pal)
            }
            Some(ConfirmTarget::Drivers(jobs)) => {
                let laptop = self.drivers.laptop;
                let names: Vec<&str> = jobs
                    .iter()
                    .filter_map(|job| match job {
                        InstallJob::Driver(device, _) if device.is_sensitive(laptop) => {
                            Some(device.display_name())
                        }
                        _ => None,
                    })
                    .collect();
                let body = format!("{}\n\n{}", strings.drivers_sensitive_body(), names.join("\n"));
                render_confirm_modal(
                    ctx,
                    strings.drivers_sensitive_title(),
                    &body,
                    strings.btn_update(),
                    &strings,
                    &pal,
                )
            }
            Some(ConfirmTarget::DriversNoRestore(_, reason)) => render_confirm_modal(
                ctx,
                strings.drivers_restore_failed_title(),
                &format!("{}\n\n{}", strings.drivers_restore_failed_body(), strings.restore_issue(reason)),
                strings.btn_continue(),
                &strings,
                &pal,
            ),
            Some(ConfirmTarget::Rollback(entry)) => {
                let body = strings.drivers_rollback_body(&entry.name, &entry.old_version);
                render_confirm_modal(
                    ctx,
                    strings.drivers_rollback_title(),
                    &body,
                    strings.btn_rollback_confirm(),
                    &strings,
                    &pal,
                )
            }
            Some(ConfirmTarget::RestoreAll) => {
                let body = strings.restore_all_confirm_body(self.backup.count());
                render_confirm_modal(
                    ctx,
                    strings.restore_all_confirm_title(),
                    &body,
                    strings.btn_revert_all(),
                    &strings,
                    &pal,
                )
            }
            Some(ConfirmTarget::Action(action)) => {
                let (title, body) = strings.action_confirm_text(*action);
                render_confirm_modal(ctx, title, body, strings.btn_confirm(), &strings, &pal)
            }
            None => None,
        };
        if let Some(confirmed) = decision {
            if let Some(target) = self.pending_confirm.take() {
                if confirmed {
                    match target {
                        ConfirmTarget::Tweak(tweak_id) => {
                            pending.push(PendingCommand::ToggleTweak(tweak_id, true));
                        }
                        ConfirmTarget::App(app) => pending.push(PendingCommand::UninstallApp(app)),
                        ConfirmTarget::Profile(changes, preset) => pending.push(PendingCommand::ApplyReviewedProfile(changes, preset)),
                        ConfirmTarget::BloatRemoval(request, _) => pending.push(PendingCommand::RemoveAppx(request)),
                        ConfirmTarget::BloatReport(_) => {},
                        ConfirmTarget::Drivers(jobs) => self.start_driver_jobs(jobs, false, ctx),
                        ConfirmTarget::DriversNoRestore(jobs, _) => {
                            self.start_driver_jobs(jobs, true, ctx)
                        }
                        ConfirmTarget::Rollback(entry) => {
                            self.start_driver_jobs(vec![InstallJob::Rollback(entry)], true, ctx)
                        }
                        ConfirmTarget::RestoreAll => pending.push(PendingCommand::RestoreAllBackups),
                        ConfirmTarget::Action(action) => pending.push(PendingCommand::RunAction(action)),
                    }
                } else {
                    self.dismiss_confirm(target, ctx);
                }
            }
        }

        let apps_visible = !self.settings_open && self.settings.active_category == Category::Apps;
        let startup_visible = apps_visible && self.settings.apps_section == AppsSection::Startup;
        let wants_apps = !startup_visible && (!self.search_query.trim().is_empty() || apps_visible);
        if wants_apps && !self.apps_loaded && !self.busy && pending.is_empty() {
            pending.push(PendingCommand::ScanApps);
        }
        if startup_visible && self.startup_items.is_none() && !self.busy && pending.is_empty() {
            pending.push(PendingCommand::ScanStartup);
        }
        if self.drivers_visible() && !self.drivers.started {
            self.start_driver_search(ctx);
        }

        if let Some(ref toast) = self.toast {
            render_toast(ctx, toast, &pal);
        }

        for action in ui_actions {
            match action {
                UiAction::SetTheme(mode) => self.set_theme(mode),
                UiAction::SetLanguage(lang) => self.set_language(lang, ctx),
                UiAction::ExportProfile => self.export_profile(&strings, frame),
                UiAction::ImportProfile => self.import_profile(&strings, frame),
                UiAction::OpenCategory(cat) => self.select_category(cat),
                UiAction::PrepareCjkFont => self.ensure_cjk_font(ctx),
                UiAction::SelectAppsSection(section) => {
                    self.settings.apps_section = section;
                    self.settings.save();
                }
                UiAction::SelectFactoryApp(id) => {
                    if !self.factory_selection.remove(&id) {
                        self.factory_selection.insert(id);
                    }
                }
                UiAction::SetFactoryAllUsers(enabled) => {
                    self.settings.factory_all_users = enabled;
                    self.settings.save();
                }
                UiAction::SetFactoryDeprovision(enabled) => {
                    self.settings.factory_deprovision = enabled;
                    self.settings.save();
                }
                other => self.handle_driver_action(other, ctx),
            }
        }

        for cmd in pending {
            self.dispatch_command(cmd, ctx);
        }
    }
}
