use crate::backup::BackupStore;
use crate::config::{AppSettings, AppsSection, ProfileExport, ThemeMode};
use crate::history::{Activity, History, Outcome};
use crate::i18n::{Language, Strings};
use crate::system::dwm::apply_window_chrome;
use crate::system::info::SystemInfo;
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
use crate::ui::theme::Palette;
use crate::ui::views::{
    render_confirm_modal, render_main_view, render_modal, render_toast, search_is_section_local,
    tweak_confirm_text, uninstall_confirm_body, ViewContext,
};
use crate::ui::widgets::{
    caption_button, handle_window_resize_borders, icon, icon_button, icon_font, nav_item,
    panel, semibold, LEAD_ICON_SIZE,
};
use egui::{
    load::SizedTexture, pos2, vec2, Align, Align2, ColorImage, CursorIcon, FontId,
    Id, Image, Key, Layout, Margin, Rect, RichText, Sense, Stroke, TextEdit,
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

fn restored_target(id: TweakId, backup: &BackupStore) -> Option<bool> {
    use crate::system::exec::RegValueSnapshot;
    if id != TweakId::EnableGameMode {
        return Some(false);
    }
    let value = backup.entries.get(id.key())?.registry.iter()
        .find(|item| item.name.eq_ignore_ascii_case("AutoGameModeEnabled"))?;
    match value.original {
        RegValueSnapshot::Dword(v) => Some(v == 1),
        RegValueSnapshot::Missing => Some(true),
        RegValueSnapshot::String(_) => None,
    }
}

pub enum PendingCommand {
    ToggleTweak(TweakId, bool),
    UndoTweak(TweakId, TweakStatus),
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
    ApplyReviewedProfile(Vec<(TweakId, bool)>, Option<PresetKind>, Option<TweakId>),
    ConfirmBloatRemoval,
    ReviewAppxRemoval(AppxRemovalRequest),
    RemoveAppx(AppxRemovalRequest),
}

impl PendingCommand {
    fn activity(&self) -> Option<Activity> {
        match self {
            Self::ToggleTweak(id, value) => Some(Activity::Tweak(*id, *value)),
            Self::UndoTweak(id, status) => Some(Activity::Tweak(*id, status.applied())),
            Self::RevertSingleBackup(id) => Some(Activity::Tweak(*id, false)),
            Self::RestoreAllBackups => Some(Activity::RestoreAll),
            Self::RunAction(action) => Some(Activity::Action(*action)),
            Self::ToggleStartup(_) | Self::UndoStartup(..) => Some(Activity::Startup),
            Self::UninstallApp(_) => Some(Activity::Uninstall),
            Self::RemoveAppx(_) => Some(Activity::AppRemoval),
            Self::ApplyReviewedProfile(_, preset, _) => Some(preset.map(Activity::Preset).unwrap_or(Activity::Import)),
            Self::RescanAll => Some(Activity::Scan),
            _ => None,
        }
    }
}

pub enum UiAction {
    CloseWindow,
    OpenSecurity,
    ClearHistory,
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
    offers: HashMap<String, drivers::DriverCandidates>,
    pub progress: (usize, usize),
    pub catalog_checked: usize,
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
            catalog_checked: 0,
            wu_blocked: false,
            failed_sources: Vec::new(),
            components: Vec::new(),
            components_loaded: false,
            component_icons: HashMap::new(),
            component_icon_px: 0,
            tasks: HashMap::new(),
            history: Vec::new(),
            show_current,
            reboot_needed: false,
            laptop: drivers::is_laptop(),
            restart_search: false,
        }
    }

    pub fn search_complete(&self) -> bool {
        self.started && !self.searching && !self.search_cancelled && !self.wu_blocked
            && self.failed_sources.is_empty() && !self.devices.is_empty() && self.components_loaded
            && !self.components.iter().any(|c| c.state == ComponentState::Unverified)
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
        self.offers.values().filter_map(drivers::DriverCandidates::preferred).filter(|o| !self.offer_settled(o)).count()
            + self.components.iter().filter(|component| component.state == ComponentState::Outdated).count()
    }

    pub fn offer(&self, instance_id: &str) -> Option<&DriverOffer> {
        self.offers.get(instance_id)?.preferred()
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
                let offer = self.offer(&device.instance_id)?;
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
    ScanPartial,
    StartupUnconfirmed,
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

impl WorkerNotice {
    fn outcome(&self) -> Outcome {
        use debloat::AppxPackageStatus;
        match self {
            Self::Failed(_) => Outcome::Failed,
            Self::TweakUnconfirmed(_) | Self::AppKept(_) | Self::ScanPartial | Self::StartupUnconfirmed => Outcome::Unconfirmed,
            Self::AppxRemoved(report) if report.deprovision_error.is_some()
                || report.outcomes.is_empty()
                || report.outcomes.iter().any(|item| !matches!(
                    item.status, AppxPackageStatus::Removed | AppxPackageStatus::NotInstalled
                )) => Outcome::Unconfirmed,
            _ => Outcome::Done,
        }
    }
}

enum Issue {
    Startup(startup::StartupError),
    Uninstall(String, apps::UninstallError),
    Appx(debloat::AppxError),
    Action(crate::tweaks::ActionIssue),
    Tweak(Vec<TweakIssue>),
}

struct WorkerResult {
    activity: Option<Activity>,
    states: TweakStates,
    backup: BackupStore,
    notice: WorkerNotice,
    undo_entry: Option<UndoEntry>,
    undo_succeeded: bool,
    restored_tweaks: Vec<TweakId>,
    apps: Option<apps::Inventory>,
    startup: Option<Result<Vec<StartupItem>, String>>,
}

enum UndoEntry {
    Tweak(TweakId, TweakStatus),
    Startup(String, bool),
}

impl UndoEntry {
    fn command(&self) -> PendingCommand {
        match self {
            Self::Tweak(id, previous) => PendingCommand::UndoTweak(*id, *previous),
            Self::Startup(id, enabled) => PendingCommand::UndoStartup(id.clone(), *enabled),
        }
    }
}

enum ConfirmTarget {
    Tweak(TweakId),
    App(InstalledApp),
    Profile(Vec<(TweakId, bool)>, Option<PresetKind>, Option<TweakId>),
    BloatRemoval(AppxRemovalRequest, Vec<String>),
    BloatReport(AppxRemovalReport),
    Drivers(Vec<InstallJob>),
    DriversNoRestore(Vec<InstallJob>, RestoreIssue),
    Rollback(HistoryEntry),
    RestoreAll,
    ClearHistory,
    Action(ActionId),
}

enum AppListUpdate {
    Desktop(Vec<InstalledApp>),
    Complete(apps::Inventory),
}

struct IconResult {
    generation: u64,
    id: String,
    image: Option<image::RgbaImage>,
}

#[derive(Default)]
struct Diagnostic<T> {
    value: Option<T>,
    pending: Option<Receiver<T>>,
    refreshed: Option<Instant>,
}

impl<T: Default + Send + 'static> Diagnostic<T> {
    fn request(&mut self, ctx: &egui::Context, force: bool, read: fn() -> T) {
        if self.pending.is_some() || !force && self.refreshed.is_some_and(|t| t.elapsed() < Duration::from_secs(15)) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.value = None;
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(read());
            ctx.request_repaint();
        });
    }

    fn receive(&mut self) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => self.value = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => self.value = Some(T::default()),
                Err(mpsc::TryRecvError::Empty) => return,
            }
            self.pending = None;
            self.refreshed = Some(Instant::now());
        }
    }
}

pub struct OverloadApp {
    settings: AppSettings,
    history: History,
    first_read: Option<Receiver<TweakStates>>,
    dns: Diagnostic<String>,
    protection: Diagnostic<defender::ProtectionStatus>,
    visible_section: Option<Category>,
    memory_read: Instant,
    settings_changed: Option<Instant>,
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
    writing: bool,
    pending_confirm: Option<ConfirmTarget>,
    queued_confirms: std::collections::VecDeque<ConfirmTarget>,
    apps: Vec<InstalledApp>,
    apps_loaded: bool,
    apps_partial: bool,
    apps_rx: Option<Receiver<AppListUpdate>>,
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
        Category::History => icon::HISTORY,
    }
}

impl OverloadApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = AppSettings::load();
        crate::load_windows_fonts(&cc.egui_ctx, settings.language == Language::Zh);
        let sys = SystemInfo::detect();
        let backup = BackupStore::load();
        let is_dark = Self::resolve_dark(settings.theme_mode, sys.system_dark_mode);
        apply_window_chrome(Self::extract_hwnd(cc), sys.build_number, is_dark);
        Palette::build(is_dark).apply_to_egui(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|options| options.zoom_with_keyboard = false);

        let hwnd = Self::extract_hwnd(cc);
        crate::system::dwm::apply_window_icon(hwnd);
        let mut app = Self::from_state(settings, sys, backup, History::load(), cc.egui_ctx.pixels_per_point());
        app.start_initial_scan(cc.egui_ctx.clone());
        app
    }

    fn from_state(
        settings: AppSettings, sys: SystemInfo, backup: BackupStore, history: History, ppp: f32,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let (icon_tx, icon_rx) = mpsc::channel();
        let (driver_tx, driver_rx) = mpsc::channel();
        let drivers = DriverPage::new(settings.drivers_show_current);
        let cjk_loaded = settings.language == Language::Zh;
        let is_dark = Self::resolve_dark(settings.theme_mode, sys.system_dark_mode);
        Self {
            settings,
            history,
            first_read: None,
            dns: Diagnostic::default(),
            protection: Diagnostic::default(),
            visible_section: None,
            memory_read: Instant::now(),
            settings_changed: None,
            sys,
            states: TweakStates::default(),
            backup,
            chrome_needs_refresh: false,
            last_dark: Some(is_dark),
            last_system_theme: None,
            cjk_loaded,
            logo_src: Self::load_logo_sources(),
            logo_cache: Vec::new(),
            icon_ppp: ppp,
            settings_open: false,
            search_query: String::new(),
            focus_search_next: false,
            busy: false,
            writing: false,
            pending_confirm: None,
            queued_confirms: Default::default(),
            apps: Vec::new(),
            apps_loaded: false,
            apps_partial: false,
            apps_rx: None,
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
        }
    }

    fn load_logo_sources() -> Option<[image::RgbaImage; 2]> {
        let dark = image::load_from_memory(APP_LOGO_PNG).ok()?.to_rgba8();
        let mut pair = [dark.clone(), dark];
        for (index, img) in pair.iter_mut().enumerate() {
            let colors = Palette::build(index == 0);
            for px in img.chunks_exact_mut(4) {
                let a = px[3] as u16;
                let color = if px[0].saturating_sub(px[1]) > 40 { colors.accent } else { colors.text };
                px[..3].copy_from_slice(&color.to_array()[..3]);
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

    fn scan_apps(&mut self, ctx: &egui::Context) {
        if self.apps_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.apps_rx = Some(rx);
        let preview = !self.apps_loaded;
        let ctx = ctx.clone();
        thread::spawn(move || {
            let inventory = apps::scan_installed_apps(|desktop| {
                if preview && tx.send(AppListUpdate::Desktop(desktop.to_vec())).is_ok() {
                    ctx.request_repaint();
                }
            });
            let _ = tx.send(AppListUpdate::Complete(inventory));
            ctx.request_repaint();
        });
    }

    fn set_apps(&mut self, inventory: apps::Inventory) {
        self.apps_rx = None;
        self.apps_loaded = true;
        self.apps_partial = !inventory.complete;
        self.apps = inventory.apps;
    }

    fn receive_apps(&mut self) -> bool {
        let mut changed = false;
        while let Some(rx) = &self.apps_rx {
            match rx.try_recv() {
                Ok(AppListUpdate::Desktop(list)) => self.apps = list,
                Ok(AppListUpdate::Complete(inventory)) => self.set_apps(inventory),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.apps_rx = None;
                    self.apps_partial = true;
                    self.apps_loaded = true;
                }
            }
            changed = true;
        }
        changed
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

    fn save_settings(&mut self) {
        self.settings_changed = Some(Instant::now());
    }

    fn flush_settings(&mut self) {
        if self.settings_changed.take().is_some() && !self.settings.save() {
            self.show_toast(Strings::new(self.settings.language).settings_failed(), true);
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        let text: String = text.into().chars().take(300).collect();
        let ttl = if is_error {
            Duration::from_secs(8)
        } else {
            Duration::from_secs(4)
        };
        self.toast = Some(ToastMessage {
            text,
            is_error,
            expires_at: Instant::now() + ttl,
        });
    }

    fn start_initial_scan(&mut self, ctx: egui::Context) {
        self.busy = true;
        let sys = self.sys.clone();
        let (tx, rx) = mpsc::channel();
        self.first_read = Some(rx);
        thread::spawn(move || {
            let states = scan_all(&sys, |initial| {
                let _ = tx.send(initial.clone());
                ctx.request_repaint();
            });
            let _ = tx.send(states);
            ctx.request_repaint();
        });
    }

    fn receive_initial_scan(&mut self) {
        if self.busy && !self.states.statuses.is_empty() {
            return;
        }
        while let Some(rx) = &self.first_read {
            match rx.try_recv() {
                Ok(initial) if self.states.statuses.is_empty() => {
                    self.states = initial;
                    self.busy = false;
                }
                Ok(complete) => {
                    if !self.states.inventory_loaded {
                        self.states.inventory_loaded = complete.inventory_loaded;
                        self.states.bloat_apps = complete.bloat_apps;
                        self.states.bloat_scan_error = complete.bloat_scan_error;
                    }
                    for (id, status) in complete.statuses {
                        if !self.states.statuses.contains_key(&id) {
                            self.states.set_status(id, status);
                        }
                    }
                    self.first_read = None;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    for &id in TweakId::all() {
                        if !self.states.statuses.contains_key(&id) {
                            self.states.set_status(id, TweakStatus::Unverified);
                        }
                    }
                    self.first_read = None;
                    self.busy = false;
                    let s = Strings::new(self.settings.language);
                    if !self.states.inventory_loaded {
                        self.states.inventory_loaded = true;
                        self.states.bloat_scan_error = Some(s.scan_partial().into());
                    }
                    self.show_toast(s.scan_partial(), true);
                }
            }
        }
    }

    fn queue_confirm(&mut self, target: ConfirmTarget) {
        if self.pending_confirm.is_none() {
            self.pending_confirm = Some(target);
        } else {
            self.queued_confirms.push_back(target);
        }
    }

    fn advance_confirm(&mut self, ctx: &egui::Context) {
        if self.pending_confirm.is_none() {
            self.pending_confirm = self.queued_confirms.pop_front();
            if self.pending_confirm.is_some() {
                ctx.request_repaint();
            }
        }
    }

    fn close_blocked(&self) -> bool {
        self.writing || self.drivers.installing
    }

    fn finish_close_request(&mut self, ctx: &egui::Context, clicked: bool, strings: &Strings) {
        let requested = ctx.input(|input| input.viewport().close_requested());
        if !clicked && !requested {
            return;
        }
        if self.close_blocked() {
            if requested {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            self.show_toast(strings.toast_close_blocked(), true);
        } else if clicked {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn active_section(&self) -> Option<Category> {
        let category = self.settings.active_category;
        let local = search_is_section_local(category, self.settings_open, self.settings.apps_section);
        (!self.settings_open && (self.search_query.trim().is_empty() || local)).then_some(category)
    }

    fn review_profile(&mut self, mut changes: Vec<(TweakId, bool)>, preset: Option<PresetKind>) {
        let strings = Strings::new(self.settings.language);
        let unverified = changes.iter().find_map(|&(id, _)| {
            (self.states.status(id) == TweakStatus::Unverified).then_some(id)
        });
        changes.retain(|&(id, desired)| {
            let status = self.states.status(id);
            should_change_profile(status, desired, self.backup.has_backup(id.key()))
        });
        changes.sort_by_key(|&(id, desired)| (desired, id));
        if changes.is_empty() {
            if unverified.is_some() {
                self.show_toast(strings.scan_partial(), true);
            } else {
                self.show_toast(strings.profile_no_changes(), false);
            }
        } else {
            self.queue_confirm(ConfirmTarget::Profile(changes, preset, unverified));
        }
    }

    fn review_appx_removal(&mut self, request: AppxRemovalRequest) {
        let names: Vec<_> = self.states.bloat_apps.iter()
            .filter(|app| !app.protected && request.package_ids.contains(&app.package_id))
            .map(|app| app.display_name.clone())
            .collect();
        if !names.is_empty() {
            self.queue_confirm(ConfirmTarget::BloatRemoval(request, names));
        }
    }

    fn dispatch_command(&mut self, cmd: PendingCommand, ctx: &egui::Context) {
        if matches!(cmd, PendingCommand::ScanApps) {
            self.scan_apps(ctx);
            return;
        }
        if self.busy {
            return;
        }
        let cmd = match cmd {
            PendingCommand::RequestConfirmation(id) => {
                self.queue_confirm(ConfirmTarget::Tweak(id));
                return;
            }
            PendingCommand::RequestUninstall(app) => {
                self.queue_confirm(ConfirmTarget::App(app));
                return;
            }
            PendingCommand::RequestRestoreAll => {
                if self.backup.restorable_keys().next().is_some() {
                    self.queue_confirm(ConfirmTarget::RestoreAll);
                }
                return;
            }
            PendingCommand::RequestAction(action) => {
                self.queue_confirm(ConfirmTarget::Action(action));
                return;
            }
            PendingCommand::ApplyPreset(preset) => {
                self.review_profile(preset.tweaks(&self.sys).into_iter().map(|id| (id, true)).collect(), Some(preset));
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
        if matches!(cmd, PendingCommand::RescanAll) {
            match self.active_section() {
                Some(Category::Apps) if self.settings.apps_section == AppsSection::Installed => {
                    self.scan_apps(ctx);
                    return;
                }
                Some(Category::Apps) if self.settings.apps_section == AppsSection::Startup => {
                    self.dispatch_command(PendingCommand::ScanStartup, ctx);
                    return;
                }
                Some(Category::Apps) => self.scan_apps(ctx),
                Some(Category::Drivers) => {
                    self.start_driver_search(ctx);
                    return;
                }
                Some(Category::Defender) => {
                    self.protection.request(ctx, true, defender::status);
                    return;
                }
                Some(Category::Network) => self.dns.request(ctx, true, network::detect_current_dns),
                _ => {}
            }
        }
        if matches!(cmd, PendingCommand::RescanAll) && self.first_read.is_some() {
            return;
        }
        self.busy = true;
        let activity = cmd.activity();
        self.writing = activity.is_some_and(|item| item != Activity::Scan);
        let rescan_apps = self.apps_loaded || self.apps_rx.is_some();
        let rescan_startup = self.startup_items.is_some();
        let sys = self.sys.clone();
        let mut backup = self.backup.clone();
        let mut cur_states = self.states.clone();
        let tx = self.tx.clone();
        let repaint_ctx = ctx.clone();

        thread::spawn(move || {
            let mut apps_result: Option<apps::Inventory> = None;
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
                            if !target && id == TweakId::RemoveDefenderFull {
                                restored_tweaks.push(id);
                            }
                            let undo = (status != previous && previous.available()
                                && id != TweakId::RemoveCopilot
                                && (target && backup.has_backup(id.key()) || !target && !id.requires_confirmation()))
                                .then_some(UndoEntry::Tweak(id, previous));
                            let notice = if !status.confirms(target) {
                                WorkerNotice::TweakUnconfirmed(id)
                            } else {
                                WorkerNotice::TweakDone(id, target)
                            };
                            (notice, undo, false)
                        }
                        Err(err) => {
                            let undo = (id == TweakId::RemoveDefenderFull
                                && backup.has_backup(id.key())
                                && previous.available())
                                .then_some(UndoEntry::Tweak(id, previous));
                            (WorkerNotice::Failed(Issue::Tweak(vec![err])), undo, false)
                        }
                    }
                }
                PendingCommand::UndoTweak(id, previous) => {
                    let target = previous.applied();
                    let has_backup = backup.has_backup(id.key());
                    if !target && !has_backup {
                        undo_succeeded = true;
                        (WorkerNotice::TweakUnconfirmed(id), None, false)
                    } else {
                        let result = if target || id == TweakId::EnableGameMode {
                            apply_tweak_reported(id, target, &mut backup, &sys)
                        } else {
                            revert_tweak(id, &mut backup, &sys)
                        };
                        refresh_tweak_state(&mut cur_states, id, &sys);
                        let current = cur_states.status(id);
                        let consumed = has_backup && !backup.has_backup(id.key());
                        undo_succeeded = consumed || (result.is_ok() && current == previous);
                        match result {
                            Ok(_) if current == previous => (WorkerNotice::TweakDone(id, target), None, false),
                            Ok(_) => (WorkerNotice::TweakUnconfirmed(id), None, false),
                            Err(err) => (WorkerNotice::Failed(Issue::Tweak(vec![err])), None, false),
                        }
                    }
                }
                PendingCommand::RevertSingleBackup(id) => {
                    let target = restored_target(id, &backup);
                    let result = revert_tweak(id, &mut backup, &sys);
                    refresh_tweak_state(&mut cur_states, id, &sys);
                    match result {
                        Ok(_) => {
                            restored_tweaks.push(id);
                            let notice = if target.is_some_and(|value| cur_states.status(id).confirms(value)) {
                                WorkerNotice::TweakDone(id, false)
                            } else {
                                WorkerNotice::TweakUnconfirmed(id)
                            };
                            (notice, None, false)
                        }
                        Err(err) => (WorkerNotice::Failed(Issue::Tweak(vec![err])), None, false),
                    }
                }
                PendingCommand::RestoreAllBackups => {
                    let mut keys: Vec<String> = backup.restorable_keys().cloned().collect();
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
                    Ok(detail) => (WorkerNotice::ActionDone(action, detail), None, false),
                    Err(err) => (WorkerNotice::Failed(Issue::Action(err)), None, false),
                },
                PendingCommand::RescanAll => {
                    if rescan_startup {
                        startup_result = Some(startup::list_startup_items());
                    }
                    (WorkerNotice::Synced, None, true)
                }
                PendingCommand::ScanStartup => {
                    startup_result = Some(startup::list_startup_items());
                    (WorkerNotice::None, None, false)
                }
                PendingCommand::ToggleStartup(item) => {
                    let outcome = startup::toggle_startup_item(&item);
                    startup_result = Some(startup::list_startup_items());
                    match outcome {
                        Ok(state) if state.can_toggle() && state.is_enabled() != item.status.is_enabled() => {
                            (WorkerNotice::None, Some(UndoEntry::Startup(item.id, item.status.is_enabled())), false)
                        }
                        Ok(_) => (WorkerNotice::StartupUnconfirmed, None, false),
                        Err(err) => (WorkerNotice::Failed(Issue::Startup(err)), None, false),
                    }
                }
                PendingCommand::UndoStartup(id, enabled) => {
                    let outcome = startup::list_startup_items()
                        .map_err(startup::StartupError::Windows)
                        .and_then(|items| {
                            let item = items.iter().find(|item| item.id == id)
                                .ok_or(startup::StartupError::Missing)?;
                            if item.has_backup_conflict {
                                return Err(startup::StartupError::EntryExists);
                            }
                            if item.status.is_enabled() == enabled {
                                Ok(item.status)
                            } else {
                                startup::set_startup_enabled(item, enabled)
                            }
                        });
                    startup_result = Some(startup::list_startup_items());
                    match outcome {
                        Ok(state) if state.can_toggle() && state.is_enabled() == enabled => {
                            undo_succeeded = true;
                            (WorkerNotice::None, None, false)
                        }
                        Ok(_) => (WorkerNotice::StartupUnconfirmed, None, false),
                        Err(err) => {
                            (WorkerNotice::Failed(Issue::Startup(err)), None, false)
                        }
                    }
                }
                PendingCommand::UninstallApp(app) => {
                    let outcome = apps::uninstall_app(&app);
                    let fresh = apps::scan_installed_apps(|_| {});
                    let removed = fresh.complete && !apps::is_still_installed(&app, &fresh.apps);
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
                        apps_result = Some(apps::scan_installed_apps(|_| {}));
                    }
                    let notice = match result {
                        Ok(report) => WorkerNotice::AppxRemoved(report),
                        Err(err) => WorkerNotice::Failed(Issue::Appx(err)),
                    };
                    (notice, None, false)
                }
                PendingCommand::ApplyReviewedProfile(changes, preset, mut unconfirmed) => {
                    let mut applied = 0usize;
                    let mut errs = Vec::new();
                    for (id, desired) in changes {
                        let status = read_tweak_status(id, &sys);
                        if !should_change_profile(status, desired, backup.has_backup(id.key())) {
                            cur_states.set_status(id, status);
                            if !status.confirms(desired) {
                                unconfirmed = Some(id);
                            }
                            continue;
                        }
                        let outcome = apply_tweak_reported(id, desired, &mut backup, &sys);
                        refresh_tweak_state(&mut cur_states, id, &sys);
                        match outcome {
                            Ok(_) if cur_states.status(id).confirms(desired) => {
                                applied += 1;
                                restored_tweaks.push(id);
                            }
                            Ok(_) => unconfirmed = Some(id),
                            Err(err) => errs.push(err),
                        }
                    }
                    let notice = if !errs.is_empty() {
                        WorkerNotice::Failed(Issue::Tweak(errs))
                    } else if let Some(id) = unconfirmed {
                        WorkerNotice::TweakUnconfirmed(id)
                    } else if preset.is_some() {
                        WorkerNotice::PresetDone(applied)
                    } else {
                        WorkerNotice::Imported(applied)
                    };
                    (notice, None, false)
                }
                PendingCommand::RequestConfirmation(_)
                | PendingCommand::ScanApps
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
                scan_all(&sys, |_| {})
            } else {
                cur_states
            };

            let notice = if matches!(notice, WorkerNotice::Synced)
                && (!states.scan_complete() || startup_result.as_ref().is_some_and(Result::is_err)) {
                WorkerNotice::ScanPartial
            } else {
                notice
            };
            let _ = tx.send(WorkerResult {
                states,
                backup,
                activity,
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
            let result = export.save_to_file(&path);
            self.history.record(Activity::Export, if result.is_ok() { Outcome::Done } else { Outcome::Failed });
            match result {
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
                    self.review_profile(changes, None);
                }
                Err(e) => {
                    self.history.record(Activity::Import, Outcome::Failed);
                    self.show_toast(strings.profile_error(e), true);
                }
            }
        }
    }


    fn handle_hotkeys(&mut self, ctx: &egui::Context, pending: &mut Vec<PendingCommand>) {
        let drivers_shortcut = ctx.input(|i| {
            i.modifiers.matches_exact(egui::Modifiers::COMMAND) && i.key_pressed(Key::Minus)
        });
        if self.pending_confirm.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.pending_confirm = None;
            }
            return;
        }

        let search = Id::new("global_search_input");
        let typing = ctx.memory(|m| m.has_focus(search));
        if drivers_shortcut && !typing {
            self.select_category(Category::Drivers);
        }
        let mut trigger_undo = false;
        let mut toggle_theme = false;
        let mut open_settings = false;
        let mut open_history = false;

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
            if ctrl && i.key_pressed(Key::H) {
                open_history = true;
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

        if open_history {
            self.select_category(Category::History);
        }
        if open_settings {
            self.open_settings();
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
        self.save_settings();
        self.chrome_needs_refresh = true;
    }

    fn set_language(&mut self, lang: Language, ctx: &egui::Context) {
        self.toast = None;
        self.settings.language = lang;
        if lang == Language::Zh {
            self.ensure_cjk_font(ctx);
        }
        self.save_settings();
    }

    fn select_category(&mut self, cat: Category) {
        self.settings.active_category = cat;
        self.settings_open = false;
        self.search_query.clear();
        self.save_settings();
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

    fn should_search_drivers(&self) -> bool {
        !self.drivers.installing && !self.drivers.searching
            && self.pending_confirm.is_none() && self.queued_confirms.is_empty()
            && (self.drivers.restart_search || (!self.drivers.started && self.drivers_visible()))
    }

    fn start_driver_search(&mut self, ctx: &egui::Context) {
        if self.pending_confirm.is_some() || !self.queued_confirms.is_empty() {
            self.drivers.restart_search = true;
            return;
        }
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
        page.catalog_checked = 0;
        page.devices.clear();
        page.components.clear();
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
            self.queue_confirm(ConfirmTarget::Drivers(jobs));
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
                self.history.record(Activity::DriverSearch, Outcome::Cancelled);
            }
            UiAction::DriverInstall(instance_id) => {
                let job = self.drivers.device(&instance_id).cloned().and_then(|device| {
                    let offer = self.drivers.offer(&instance_id)?.clone();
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
                    self.queue_confirm(ConfirmTarget::Rollback(entry.clone()));
                }
            }
            UiAction::ComponentInstall(id) => {
                self.start_driver_jobs(vec![InstallJob::Component(id)], true, ctx);
            }
            UiAction::ToggleCurrentDrivers => {
                self.drivers.show_current = !self.drivers.show_current;
                self.settings.drivers_show_current = self.drivers.show_current;
                self.save_settings();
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
                        page.offers.entry(offer.instance_id.clone()).or_default().consider(offer);
                    }
                }
                DriverEvent::CatalogProgress(checked) => page.catalog_checked += checked,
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
                    let complete = page.search_complete();
                    self.history.record(Activity::DriverSearch, if complete { Outcome::Done } else { Outcome::Unconfirmed });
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
                    let outcome = match &state {
                        TaskState::Done { reboot: false } => Some(Outcome::Done),
                        TaskState::Done { reboot: true } => Some(Outcome::RestartNeeded),
                        TaskState::Kept => Some(Outcome::Unconfirmed),
                        TaskState::Failed(_) => Some(Outcome::Failed),
                        _ => None,
                    };
                    if let Some(outcome) = outcome {
                        let activity = match &key {
                            TaskKey::Device(_) => Activity::DriverUpdate,
                            TaskKey::Rollback(_) => Activity::DriverRollback,
                            TaskKey::Component(_) => Activity::Component,
                        };
                        self.history.record(activity, outcome);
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
                    self.queue_confirm(ConfirmTarget::DriversNoRestore(jobs, reason));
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
                }
            }
        }
        if refresh_icons {
            self.start_driver_icon_loader(ctx, true);
        }
    }

    fn draw_workspace(
        &mut self,
        ctx: &egui::Context,
        strings: &Strings,
        pal: &Palette,
        pending: &mut Vec<PendingCommand>,
        ui_actions: &mut Vec<UiAction>,
    ) {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(Margin::ZERO).fill(pal.canvas))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let rail_w = (full.width() * 0.194).clamp(202.0, 238.0);
                let rail = Rect::from_min_size(full.min, vec2(rail_w, full.height()));
                let header = Rect::from_min_size(full.min, vec2(full.width(), 66.0));
                let p = ui.painter().clone();
                p.rect_filled(rail, 0, pal.rail);
                p.vline(rail.right(), rail.y_range(), Stroke::new(1.0_f32, pal.surface_border));
                p.hline(rail.right()..=full.right(), header.bottom(), Stroke::new(1.0_f32, pal.divider));
                let drag = ui.interact(header, Id::new("window_header"), Sense::click_and_drag());
                if drag.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                let cy = header.center().y;
                if let Some((logo, side)) = self.logo_texture(ctx, 29.0, pal.is_dark) {
                    let center = pos2(rail.left() + 34.0, cy);
                    let min = (center - vec2(side, side) * 0.5).round_to_pixels(p.pixels_per_point());
                    Image::from_texture(SizedTexture::new(logo, vec2(side, side)))
                        .paint_at(ui, Rect::from_min_size(min, vec2(side, side)));
                }
                p.text(pos2(rail.left() + 59.0, cy - 8.0), Align2::LEFT_CENTER,
                    "Overload", semibold(18.0), pal.text);
                p.text(pos2(rail.left() + 60.0, cy + 11.0), Align2::LEFT_CENTER,
                    "Optimizer", FontId::proportional(12.0), pal.text_muted);

                let caption_left = full.right() - 132.0;
                let mut window_ui = ui.new_child(UiBuilder::new()
                    .id_salt("window_controls")
                    .max_rect(Rect::from_min_size(pos2(caption_left, cy - 21.0), vec2(132.0, 42.0)))
                    .layout(Layout::left_to_right(Align::Center)));
                window_ui.spacing_mut().item_spacing.x = 0.0;
                let button_size = vec2(44.0, 42.0);
                if caption_button(&mut window_ui, icon::MINIMIZE, button_size, false, pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                let glyph = if maximized { icon::RESTORE } else { icon::MAXIMIZE };
                if caption_button(&mut window_ui, glyph, button_size, false, pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                if caption_button(&mut window_ui, icon::CLOSE, button_size, true, pal).clicked() {
                    ui_actions.push(UiAction::CloseWindow);
                }
                let tools_rect = Rect::from_min_max(
                    pos2(caption_left - 130.0, cy - 17.0), pos2(caption_left - 16.0, cy + 17.0),
                );
                let mut tools = ui.new_child(UiBuilder::new()
                    .id_salt("page_tools").max_rect(tools_rect).layout(Layout::right_to_left(Align::Center)));
                tools.spacing_mut().item_spacing.x = 6.0;
                let theme_glyph = if pal.is_dark { icon::DARK } else { icon::LIGHT };
                if icon_button(&mut tools, theme_glyph, true, pal)
                    .on_hover_text(format!("{} · {}   Ctrl+T", strings.theme_heading(), strings.theme_label(self.settings.theme_mode))).clicked() {
                    self.cycle_theme();
                }
                if self.busy || self.first_read.is_some() {
                    let (r, _) = tools.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                    egui::Spinner::new().size(16.0).color(pal.accent).paint_at(&tools, r.shrink(7.0));
                    tools.interact(r, Id::new("working"), Sense::hover()).on_hover_text(strings.working_label());
                } else if icon_button(&mut tools, icon::REFRESH, true, pal)
                    .on_hover_text(format!("{}   F5", strings.btn_rescan())).clicked() {
                    pending.push(PendingCommand::RescanAll);
                }
                if icon_button(&mut tools, icon::UNDO, !self.busy && !self.undo_stack.is_empty(), pal)
                    .on_hover_text(format!("{}   Ctrl+Z", strings.btn_undo())).clicked() {
                    if let Some(entry) = self.undo_stack.last() {
                        pending.push(entry.command());
                    }
                }
                let pad: f32 = if full.width() < 980.0 { 22.0 } else { 32.0 };
                let search_left = rail.right() + 1.0 + pad.max((full.width() - rail_w - 1041.0) * 0.5);
                let search_w = (tools_rect.left() - search_left - 24.0).min(394.0);
                let search_rect = Rect::from_min_size(pos2(search_left, cy - 18.0), vec2(search_w, 36.0));
                self.draw_search(ui, search_rect, strings, pal);

                let local = search_is_section_local(self.settings.active_category, self.settings_open, self.settings.apps_section);
                let searching = !self.search_query.trim().is_empty() && !local;
                let footer_h = if full.height() < 620.0 { 83.0 } else { 105.0 };
                let footer_y = rail.bottom() - footer_h;
                let left = rail.left() + 12.0;
                let right = rail.right() - 12.0;
                let nav_rect = Rect::from_min_max(pos2(left, header.bottom() + 6.0), pos2(right, footer_y - 6.0));
                let labels = nav_rect.height() >= 469.0;
                let groups = if labels { 62.0 } else { 0.0 };
                let height = ((nav_rect.height() - groups - 21.0) / 11.0).floor().clamp(30.0, 39.0);
                let mut nav = ui.new_child(UiBuilder::new().id_salt("sidebar")
                    .max_rect(nav_rect).layout(Layout::top_down(Align::Min)));
                nav.set_clip_rect(nav_rect);
                nav.spacing_mut().item_spacing.y = 2.0;
                egui::ScrollArea::vertical().id_salt("nav_scroll").auto_shrink([false, false]).show(&mut nav, |ui| {
                    for (i, &category) in Category::all().iter().take_while(|&&c| c != Category::History).enumerate() {
                        if labels && (i == 1 || i == 5) {
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 29.0), Sense::hover());
                            let group = if i == 1 { strings.group_system() } else { strings.group_tuning() };
                            p.text(pos2(r.left() + 12.0, r.center().y + 2.0), Align2::LEFT_CENTER,
                                group.to_uppercase(), semibold(10.5), pal.text_muted);
                        }
                        let selected = !self.settings_open && !searching && self.settings.active_category == category;
                        let label = strings.category_name(category);
                        let key = ["1","2","3","4","5","6","7","8","9","0","-"][i];
                        if nav_item(ui, category_glyph(category), label, height, selected, pal)
                            .on_hover_text(format!("{label}    Ctrl+{key}")).clicked() {
                            self.select_category(category);
                        }
                    }
                });
                p.hline((left + 6.0)..=(right - 6.0), footer_y, Stroke::new(1.0_f32, pal.divider));
                let mut footer = ui.new_child(UiBuilder::new().id_salt("nav_footer")
                    .max_rect(Rect::from_min_max(pos2(left, footer_y + 7.0), pos2(right, rail.bottom())))
                    .layout(Layout::top_down(Align::Min)));
                footer.spacing_mut().item_spacing.y = 2.0;
                let history = strings.category_name(Category::History);
                if nav_item(&mut footer, icon::HISTORY, history, height,
                    !self.settings_open && !searching && self.settings.active_category == Category::History, pal)
                    .on_hover_text(format!("{history}    Ctrl+H")).clicked() {
                    self.select_category(Category::History);
                }
                if nav_item(&mut footer, icon::SETTINGS, strings.settings_title(), height,
                    self.settings_open && !searching, pal).on_hover_text(format!("{}    Ctrl+,", strings.settings_title())).clicked() {
                    self.open_settings();
                }

                let surface = Rect::from_min_max(pos2(rail.right() + 1.0, header.bottom() + 1.0), full.max);
                let page = if searching { 100 } else if self.settings_open { 99 } else { self.settings.active_category as usize };
                let page_key = (page, if !searching && page == Category::Apps as usize { self.settings.apps_section as usize } else { 0 });
                let mut content = ui.new_child(UiBuilder::new()
                    .id_salt(("page", page_key)).max_rect(surface).layout(Layout::top_down(Align::Min)));
                content.set_clip_rect(surface);
                egui::ScrollArea::vertical().id_salt(("scroll", page_key))
                    .auto_shrink([false, false])
                    .show(&mut content, |ui| {
                        let available = ui.available_width();
                        let col = (available - pad * 2.0).clamp(320.0, 1040.0);
                        let margin = ((available - col) * 0.5).round();
                        ui.add_space(if full.height() < 640.0 { 12.0 } else { 22.0 });
                        let mut bounds = ui.available_rect_before_wrap();
                        bounds.min.x += margin;
                        bounds.max.x = bounds.min.x + col;
                        ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
                            ui.set_width(col);
                            ui.spacing_mut().item_spacing.y = 3.0;
                            if !self.sys.is_admin {
                                ui.colored_label(pal.warn, strings.admin_badge_warn());
                                ui.add_space(8.0);
                            }
                            if self.settings.save_blocked() {
                                ui.colored_label(pal.warn, strings.settings_failed());
                                ui.add_space(8.0);
                            }
                            if self.drivers_visible() {
                                self.ensure_component_icons(ctx);
                            }
                            let mut vc = ViewContext {
                                strings, pal, sys: &self.sys, states: &self.states,
                                dns: self.dns.value.as_deref(), protection: self.protection.value.as_ref(),
                                backup: &self.backup, history: &self.history, busy: self.busy,
                                search_query: &self.search_query, theme_mode: self.settings.theme_mode,
                                language: self.settings.language, apps: &self.apps, apps_loaded: self.apps_loaded,
                                apps_loading: self.apps_rx.is_some(), apps_partial: self.apps_partial,
                                apps_section: self.settings.apps_section, startup_items: self.startup_items.as_ref(),
                                factory_selection: &self.factory_selection, factory_all_users: self.settings.factory_all_users,
                                factory_deprovision: self.settings.factory_deprovision,
                                factory_removals: &self.settings.factory_removals, app_icons: &self.app_icons,
                                drivers: &self.drivers, commands: pending, ui_actions,
                            };
                            render_main_view(ui, self.settings.active_category, self.settings_open, &mut vc);
                        });
                        ui.add_space(20.0);
                    });
            });
    }

    fn draw_search(&mut self, ui: &mut egui::Ui, rect: Rect, s: &Strings, pal: &Palette) {
        let ctx = ui.ctx().clone();
        let search_id = Id::new("global_search_input");
        let focused = ctx.memory(|m| m.has_focus(search_id));
        let active = !self.search_query.is_empty();
        let p = ui.painter().clone();
        let hit = ui.interact(rect, Id::new("search_box"), Sense::click());
        if hit.clicked() {
            ctx.memory_mut(|m| m.request_focus(search_id));
        }
        hit.on_hover_cursor(CursorIcon::Text);
        let fill = if focused { pal.card_hover } else { pal.card };
        panel(&p, rect, 9, fill, if focused { pal.accent } else { pal.card_border });
        let cy = rect.center().y;
        p.text(pos2(rect.left() + 19.0, cy), Align2::CENTER_CENTER, icon::SEARCH, icon_font(15.0),
            if focused { pal.accent } else { pal.text_muted });
        let local = search_is_section_local(self.settings.active_category, self.settings_open, self.settings.apps_section);
        let hint = if local { s.filter_apps() } else { s.search_placeholder() };
        let hint_width = if active { 34.0 } else if !focused && rect.width() >= 320.0 { 68.0 } else { 12.0 };
        if !active && hint_width > 40.0 {
            p.text(pos2(rect.right() - 14.0, cy), Align2::RIGHT_CENTER, "Ctrl+F", FontId::proportional(12.0), pal.text_muted);
        }
        let field = Rect::from_min_max(pos2(rect.left() + 37.0, rect.top()), pos2(rect.right() - hint_width, rect.bottom()));
        let mut edit = ui.new_child(UiBuilder::new().max_rect(field).layout(Layout::left_to_right(Align::Center)));
        let resp = edit.add(TextEdit::singleline(&mut self.search_query).id(search_id)
            .font(FontId::proportional(14.0)).desired_width(field.width()).margin(Margin::ZERO)
            .frame(false).hint_text(RichText::new(hint).color(pal.text_muted)));
        if std::mem::take(&mut self.focus_search_next) {
            resp.request_focus();
        }
        if active {
            let clear = Rect::from_center_size(pos2(rect.right() - 17.0, cy), vec2(30.0, 30.0));
            let clear_hit = ui.interact(clear, Id::new("clear_search"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            p.text(clear.center(), Align2::CENTER_CENTER, icon::CLOSE, icon_font(11.0), if clear_hit.hovered() { pal.text } else { pal.text_muted });
            if clear_hit.clicked() {
                self.search_query.clear();
                resp.request_focus();
            }
        }
    }
}

impl eframe::App for OverloadApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let strings = Strings::new(self.settings.language);

        self.dns.receive();
        self.protection.receive();
        let mut apps_changed = self.receive_apps();
        while let Ok(res) = self.rx.try_recv() {
            self.writing = false;
            if matches!(res.activity, Some(Activity::RestoreAll | Activity::Action(
                ActionId::SetDnsCloudflare | ActionId::SetDnsGoogle | ActionId::SetDnsQuad9 |
                ActionId::SetDnsDhcp | ActionId::RestoreDnsOriginal | ActionId::ResetNetworkStack
            ))) {
                self.dns = Diagnostic::default();
                if self.visible_section == Some(Category::Network) {
                    self.dns.request(ctx, true, network::detect_current_dns);
                }
            }
            self.busy = false;
            let was_full_block = self.states.active.get(&TweakId::UpdatesFullBlock).copied().unwrap_or(false);
            self.states = res.states;
            self.backup = res.backup;
            self.sys.refresh_dynamic();
            let defender_changed = matches!(
                res.activity,
                Some(
                    Activity::Tweak(TweakId::RemoveDefenderFull, _)
                        | Activity::Import
                        | Activity::Preset(_)
                        | Activity::RestoreAll
                )
            );
            if defender_changed {
                self.protection = Diagnostic::default();
                if self.visible_section == Some(Category::Defender) {
                    self.protection.request(ctx, true, defender::status);
                }
            }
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
                self.set_apps(list);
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
                self.drivers.restart_search = true;
            }
            if let Some(activity) = res.activity {
                self.history.record(activity, res.notice.outcome());
            }
            match res.notice {
                WorkerNotice::None => {}
                WorkerNotice::Synced => self.show_toast(strings.toast_synced(), false),
                WorkerNotice::ScanPartial => self.show_toast(strings.scan_partial(), true),
                WorkerNotice::StartupUnconfirmed => self.show_toast(
                    format!("{} · {}", strings.apps_startup_tab(), strings.unconfirmed()), true
                ),
                WorkerNotice::TweakDone(id, enabled) => {
                    self.show_toast(strings.toast_tweak_done(id, enabled), false);
                }
                WorkerNotice::TweakUnconfirmed(id) => {
                    self.show_toast(format!("{} · {}", strings.tweak_title(id), strings.unconfirmed()), true);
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
                    self.save_settings();
                    self.queue_confirm(ConfirmTarget::BloatReport(report));
                }
                WorkerNotice::AppKept(name) => {
                    self.show_toast(strings.toast_app_kept(&name), true);
                }
                WorkerNotice::Failed(issue) => {
                    let text = match &issue {
                        Issue::Startup(err) => strings.startup_error(err),
                        Issue::Uninstall(name, err) => strings.uninstall_error(name, err),
                        Issue::Appx(err) => strings.appx_error(err),
                        Issue::Action(err) => strings.action_issue(err),
                        Issue::Tweak(errs) => {
                            let mut text = errs
                                .iter()
                                .take(3)
                                .map(|err| strings.tweak_issue(err))
                                .collect::<Vec<_>>()
                                .join(" | ");
                            if errs.len() > 3 {
                                text.push_str(&format!(" +{}", errs.len() - 3));
                            }
                            text
                        }
                    };
                    self.show_toast(text, true);
                }
            }
        }

        self.receive_initial_scan();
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
        let pal = Palette::build(is_dark);
        if self.last_dark != Some(is_dark) {
            pal.apply_to_egui(ctx);
            apply_window_chrome(Self::extract_hwnd(frame), self.sys.build_number, is_dark);
            self.last_dark = Some(is_dark);
        } else if system_theme_changed {
            apply_window_chrome(Self::extract_hwnd(frame), self.sys.build_number, is_dark);
        }

        let mut pending: Vec<PendingCommand> = Vec::new();
        let mut ui_actions: Vec<UiAction> = Vec::new();
        self.handle_hotkeys(ctx, &mut pending);

        let section = self.active_section();
        if self.visible_section != section || ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true)))) {
            self.visible_section = section;
            match section {
                Some(Category::Network) => self.dns.request(ctx, false, network::detect_current_dns),
                Some(Category::Defender) => self.protection.request(ctx, false, defender::status),
                _ => {}
            }
        }
        if section == Some(Category::Overview) && !ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            let interval = Duration::from_secs(3);
            if self.memory_read.elapsed() >= interval {
                self.sys.refresh_memory();
                self.memory_read = Instant::now();
            }
            ctx.request_repaint_after(interval.saturating_sub(self.memory_read.elapsed()));
        }
        self.draw_workspace(ctx, &strings, &pal, &mut pending, &mut ui_actions);
        handle_window_resize_borders(ctx, ctx.screen_rect(), self.pending_confirm.is_some());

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
            Some(ConfirmTarget::Profile(changes, _, unverified)) => {
                let mut body = String::from(strings.profile_review_body());
                if unverified.is_some() {
                    body.push_str(&format!("\n\n{}", strings.scan_partial()));
                }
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
                render_modal(ctx, strings.bloat_report_title(), &lines.join("\n\n"), None, &strings, &pal)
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
            Some(ConfirmTarget::ClearHistory) => render_confirm_modal(
                ctx, strings.history_clear(), strings.history_clear_body(), strings.history_clear(), &strings, &pal,
            ),
            Some(ConfirmTarget::RestoreAll) => {
                let body = strings.restore_all_confirm_body(self.backup.restorable_keys().count());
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
                        ConfirmTarget::Profile(changes, preset, unverified) => {
                            pending.push(PendingCommand::ApplyReviewedProfile(changes, preset, unverified));
                        }
                        ConfirmTarget::BloatRemoval(request, _) => pending.push(PendingCommand::RemoveAppx(request)),
                        ConfirmTarget::BloatReport(_) => {},
                        ConfirmTarget::Drivers(jobs) => self.start_driver_jobs(jobs, false, ctx),
                        ConfirmTarget::DriversNoRestore(jobs, _) => {
                            self.start_driver_jobs(jobs, true, ctx)
                        }
                        ConfirmTarget::Rollback(entry) => {
                            self.start_driver_jobs(vec![InstallJob::Rollback(entry)], true, ctx)
                        }
                        ConfirmTarget::ClearHistory => {
                            if !self.history.clear() {
                                self.show_toast(strings.history_failed(), true);
                            }
                        }
                        ConfirmTarget::RestoreAll => pending.push(PendingCommand::RestoreAllBackups),
                        ConfirmTarget::Action(action) => pending.push(PendingCommand::RunAction(action)),
                    }
                }
            }
        }

        let apps_visible = !self.settings_open && self.settings.active_category == Category::Apps;
        let startup_visible = apps_visible && self.settings.apps_section == AppsSection::Startup;
        let wants_apps = !startup_visible && (!self.search_query.trim().is_empty() || apps_visible);
        if wants_apps && !self.apps_loaded && self.apps_rx.is_none() && pending.is_empty() {
            pending.push(PendingCommand::ScanApps);
        }
        if startup_visible && self.startup_items.is_none() && !self.busy && pending.is_empty() {
            pending.push(PendingCommand::ScanStartup);
        }

        if let Some(ref toast) = self.toast {
            render_toast(ctx, toast, &pal);
        }

        let mut close_clicked = false;
        for action in ui_actions {
            match action {
                UiAction::CloseWindow => close_clicked = true,
                UiAction::OpenSecurity => {
                    if crate::system::exec::spawn_detached("explorer.exe", &["windowsdefender:"]).is_err() {
                        self.show_toast(strings.security_unavailable(), true);
                    }
                }
                UiAction::ClearHistory => self.queue_confirm(ConfirmTarget::ClearHistory),
                UiAction::SetTheme(mode) => self.set_theme(mode),
                UiAction::SetLanguage(lang) => self.set_language(lang, ctx),
                UiAction::ExportProfile => self.export_profile(&strings, frame),
                UiAction::ImportProfile => self.import_profile(&strings, frame),
                UiAction::OpenCategory(cat) => self.select_category(cat),
                UiAction::PrepareCjkFont => self.ensure_cjk_font(ctx),
                UiAction::SelectAppsSection(section) => {
                    self.settings.apps_section = section;
                    self.save_settings();
                }
                UiAction::SelectFactoryApp(id) => {
                    if !self.factory_selection.remove(&id) {
                        self.factory_selection.insert(id);
                    }
                }
                UiAction::SetFactoryAllUsers(enabled) => {
                    self.settings.factory_all_users = enabled;
                    self.save_settings();
                }
                UiAction::SetFactoryDeprovision(enabled) => {
                    self.settings.factory_deprovision = enabled;
                    self.save_settings();
                }
                other => self.handle_driver_action(other, ctx),
            }
        }

        for cmd in pending {
            self.dispatch_command(cmd, ctx);
        }
        self.advance_confirm(ctx);
        if self.should_search_drivers() {
            self.start_driver_search(ctx);
        }
        self.finish_close_request(ctx, close_clicked, &strings);
        if self.history.poll() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if let Some(changed) = self.settings_changed {
            let delay = Duration::from_millis(180).saturating_sub(changed.elapsed());
            if delay.is_zero() || ctx.input(|i| i.viewport().close_requested()) {
                self.flush_settings();
            } else {
                ctx.request_repaint_after(delay);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.flush_settings();
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod app_tests;
