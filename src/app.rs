use crate::backup::BackupStore;
use crate::config::{AppSettings, ProfileExport, ThemeMode};
use crate::i18n::{Language, Strings};
use crate::system::dwm::apply_window_chrome;
use crate::system::info::SystemInfo;
use crate::tweaks::{
    apply_tweak, debloat, network, refresh_tweak_state, run_action, scan_all, ActionId, Category,
    PresetKind, TweakId, TweakStates,
};
use crate::ui::theme::GlassPalette;
use crate::ui::views::{render_confirm_modal, render_main_view, render_toast, ViewContext};
use crate::ui::widgets::{
    caption_button, handle_window_resize_borders, icon, icon_button, icon_font, nav_item,
    paint_background, paint_glass, semibold,
};
use egui::{
    load::SizedTexture, pos2, vec2, Align, Align2, ColorImage, CornerRadius, CursorIcon, FontId,
    Id, Image, Key, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, TextureId, TextureOptions, UiBuilder, ViewportCommand,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const APP_LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

pub enum PendingCommand {
    ToggleTweak(TweakId, bool),
    UndoTweak(TweakId, bool),
    RequestConfirmation(TweakId),
    RevertSingleBackup(TweakId),
    RestoreAllBackups,
    ApplyPreset(PresetKind),
    RunAction(ActionId),
    RescanAll,
    ImportProfile(BTreeMap<String, bool>),
}

pub enum UiAction {
    SetTheme(ThemeMode),
    SetLanguage(Language),
    ExportProfile,
    ImportProfile,
    PrepareCjkFont,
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
    ActionDone(ActionId, String),
    PresetDone(usize),
    RestoredAll(usize),
    Imported(usize),
    Error(String),
}

struct WorkerResult {
    states: TweakStates,
    backup: BackupStore,
    notice: WorkerNotice,
    undo_entry: Option<(TweakId, bool)>,
}

pub struct OverloadApp {
    settings: AppSettings,
    sys: SystemInfo,
    states: TweakStates,
    backup: BackupStore,
    chrome_needs_refresh: bool,
    last_dark: Option<bool>,
    cjk_loaded: bool,
    logo_dark: Option<TextureHandle>,
    logo_light: Option<TextureHandle>,
    settings_open: bool,
    search_query: String,
    focus_search_next: bool,
    busy: bool,
    pending_confirm: Option<TweakId>,
    undo_stack: Vec<(TweakId, bool)>,
    toast: Option<ToastMessage>,
    rx: Receiver<WorkerResult>,
    tx: Sender<WorkerResult>,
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
    }
}

impl OverloadApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = AppSettings::load();
        let sys = SystemInfo::detect();
        let backup = BackupStore::load();
        let (tx, rx) = mpsc::channel();

        let cjk_loaded = if settings.language == Language::Zh {
            crate::load_windows_fonts(&cc.egui_ctx, true);
            true
        } else {
            false
        };

        let is_dark = Self::resolve_dark(settings.theme_mode, sys.system_dark_mode);
        apply_window_chrome(Self::extract_hwnd(cc), sys.build_number, is_dark);
        GlassPalette::build(is_dark).apply_to_egui(&cc.egui_ctx);

        let (logo_dark, logo_light) = Self::load_logo_textures(&cc.egui_ctx);

        let mut app = Self {
            settings,
            sys,
            states: TweakStates::default(),
            backup,
            chrome_needs_refresh: false,
            last_dark: Some(is_dark),
            cjk_loaded,
            logo_dark,
            logo_light,
            settings_open: false,
            search_query: String::new(),
            focus_search_next: false,
            busy: false,
            pending_confirm: None,
            undo_stack: Vec::new(),
            toast: None,
            rx,
            tx,
        };

        app.spawn_rescan(cc.egui_ctx.clone());
        app
    }

    fn load_logo_textures(ctx: &egui::Context) -> (Option<TextureHandle>, Option<TextureHandle>) {
        let Ok(decoded) = image::load_from_memory(APP_LOGO_PNG) else {
            return (None, None);
        };
        let rgba = decoded.to_rgba8();
        let (w, h) = rgba.dimensions();
        let size = [w as usize, h as usize];
        let dark_raw = rgba.into_raw();

        let mut light_raw = dark_raw.clone();
        for px in light_raw.chunks_exact_mut(4) {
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

        let dark_img = ColorImage::from_rgba_unmultiplied(size, &dark_raw);
        let light_img = ColorImage::from_rgba_unmultiplied(size, &light_raw);
        let dark_tex = ctx.load_texture("overload_logo_dark", dark_img, TextureOptions::LINEAR);
        let light_tex = ctx.load_texture("overload_logo_light", light_img, TextureOptions::LINEAR);
        (Some(dark_tex), Some(light_tex))
    }

    fn active_logo_id(&self, is_dark: bool) -> Option<TextureId> {
        let tex = if is_dark {
            self.logo_dark.as_ref()
        } else {
            self.logo_light.as_ref().or(self.logo_dark.as_ref())
        };
        tex.map(|t| t.id())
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
            let states = scan_all(&sys);
            let _ = tx.send(WorkerResult {
                states,
                backup,
                notice: WorkerNotice::None,
                undo_entry: None,
            });
            ctx.request_repaint();
        });
    }

    fn dispatch_command(&mut self, cmd: PendingCommand, ctx: &egui::Context) {
        if let PendingCommand::RequestConfirmation(id) = cmd {
            self.pending_confirm = Some(id);
            return;
        }
        if self.busy {
            return;
        }
        self.busy = true;
        let sys = self.sys.clone();
        let mut backup = self.backup.clone();
        let mut cur_states = self.states.clone();
        let tx = self.tx.clone();
        let repaint_ctx = ctx.clone();

        thread::spawn(move || {
            let (notice, undo_entry, need_full_scan) = match cmd {
                PendingCommand::ToggleTweak(id, target) => {
                    match apply_tweak(id, target, &mut backup, &sys) {
                        Ok(_) => {
                            refresh_tweak_state(&mut cur_states, id, &sys);
                            (WorkerNotice::TweakDone(id, target), Some((id, !target)), false)
                        }
                        Err(err) => (WorkerNotice::Error(err), None, false),
                    }
                }
                PendingCommand::UndoTweak(id, target) => {
                    match apply_tweak(id, target, &mut backup, &sys) {
                        Ok(_) => {
                            refresh_tweak_state(&mut cur_states, id, &sys);
                            (WorkerNotice::TweakDone(id, target), None, false)
                        }
                        Err(err) => (WorkerNotice::Error(err), None, false),
                    }
                }
                PendingCommand::RevertSingleBackup(id) => {
                    match apply_tweak(id, false, &mut backup, &sys) {
                        Ok(_) => {
                            refresh_tweak_state(&mut cur_states, id, &sys);
                            (WorkerNotice::TweakDone(id, false), None, false)
                        }
                        Err(err) => (WorkerNotice::Error(err), None, false),
                    }
                }
                PendingCommand::RestoreAllBackups => {
                    let keys: Vec<String> = backup.entries.keys().cloned().collect();
                    let mut errs = Vec::new();
                    let mut restored = 0usize;
                    for key in keys {
                        if let Some(id) = TweakId::from_key(&key) {
                            match apply_tweak(id, false, &mut backup, &sys) {
                                Ok(_) => restored += 1,
                                Err(e) => errs.push(e),
                            }
                        } else {
                            match backup.restore_entry(&key) {
                                Ok(_) => restored += 1,
                                Err(e) => errs.push(e),
                            }
                        }
                    }
                    let n = if errs.is_empty() {
                        WorkerNotice::RestoredAll(restored)
                    } else {
                        WorkerNotice::Error(errs.join(" | "))
                    };
                    (n, None, true)
                }
                PendingCommand::ApplyPreset(preset) => {
                    let tweaks = preset.tweaks(&sys);
                    let mut ok_count = 0usize;
                    let mut errs = Vec::new();
                    for id in tweaks {
                        match apply_tweak(id, true, &mut backup, &sys) {
                            Ok(_) => {
                                refresh_tweak_state(&mut cur_states, id, &sys);
                                ok_count += 1;
                            }
                            Err(e) => errs.push(e),
                        }
                    }
                    let n = if errs.is_empty() {
                        WorkerNotice::PresetDone(ok_count)
                    } else {
                        WorkerNotice::Error(errs.join(" | "))
                    };
                    (n, None, false)
                }
                PendingCommand::RunAction(action) => match run_action(action) {
                    Ok(detail) => {
                        if action == ActionId::RemoveBloatwareAppx {
                            cur_states.bloat_count = debloat::count_installed_bloatware();
                        }
                        if matches!(
                            action,
                            ActionId::SetDnsCloudflare
                                | ActionId::SetDnsGoogle
                                | ActionId::SetDnsQuad9
                                | ActionId::SetDnsDhcp
                        ) {
                            cur_states.current_dns = network::detect_current_dns();
                        }
                        (WorkerNotice::ActionDone(action, detail), None, false)
                    }
                    Err(err) => (WorkerNotice::Error(err), None, false),
                },
                PendingCommand::RescanAll => (WorkerNotice::Synced, None, true),
                PendingCommand::ImportProfile(map) => {
                    let mut applied = 0usize;
                    let mut errs = Vec::new();
                    for (key, desired) in map {
                        if let Some(id) = TweakId::from_key(&key) {
                            if id.requires_win11() && !sys.is_windows_11 {
                                continue;
                            }
                            match apply_tweak(id, desired, &mut backup, &sys) {
                                Ok(_) => {
                                    refresh_tweak_state(&mut cur_states, id, &sys);
                                    applied += 1;
                                }
                                Err(e) => errs.push(e),
                            }
                        }
                    }
                    let n = if errs.is_empty() {
                        WorkerNotice::Imported(applied)
                    } else {
                        WorkerNotice::Error(errs.join(" | "))
                    };
                    (n, None, false)
                }
                PendingCommand::RequestConfirmation(_) => (WorkerNotice::None, None, false),
            };

            let states = if need_full_scan {
                scan_all(&sys)
            } else {
                cur_states
            };

            let _ = tx.send(WorkerResult {
                states,
                backup,
                notice,
                undo_entry,
            });
            repaint_ctx.request_repaint();
        });
    }

    fn export_profile(&mut self, strings: &Strings) {
        let mut map = BTreeMap::new();
        for (&id, &active) in &self.states.active {
            map.insert(id.key().to_string(), active);
        }
        let export = ProfileExport {
            app: "Overload Optimizer".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            tweaks: map,
        };
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("overload-profile.json")
            .add_filter("JSON", &["json"])
            .save_file()
        {
            match export.save_to_file(&path) {
                Ok(()) => self.show_toast(strings.toast_exported(), false),
                Err(e) => self.show_toast(e, true),
            }
        }
    }

    fn import_profile(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        {
            match ProfileExport::load_from_file(&path) {
                Ok(profile) => {
                    self.dispatch_command(PendingCommand::ImportProfile(profile.tweaks), ctx);
                }
                Err(e) => self.show_toast(e, true),
            }
        }
    }


    fn handle_hotkeys(&mut self, ctx: &egui::Context, pending: &mut Vec<PendingCommand>) {
        if self.pending_confirm.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.pending_confirm = None;
            }
            return;
        }

        let typing = ctx.wants_keyboard_input();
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
            if let Some((id, prev_state)) = self.undo_stack.pop() {
                pending.push(PendingCommand::UndoTweak(id, prev_state));
            }
        }

        if toggle_theme {
            self.cycle_theme();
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
        self.settings.save();
    }
}

impl eframe::App for OverloadApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let strings = Strings::new(self.settings.language);

        while let Ok(res) = self.rx.try_recv() {
            self.busy = false;
            self.states = res.states;
            self.backup = res.backup;
            self.sys.refresh_dynamic();
            if let Some(undo) = res.undo_entry {
                self.undo_stack.push(undo);
            }
            match res.notice {
                WorkerNotice::None => {}
                WorkerNotice::Synced => self.show_toast(strings.toast_synced(), false),
                WorkerNotice::TweakDone(id, enabled) => {
                    self.show_toast(strings.toast_tweak_done(id, enabled), false);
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
                WorkerNotice::Error(err) => {
                    self.show_toast(err, true);
                }
            }
        }

        if let Some(ref toast) = self.toast {
            if Instant::now() >= toast.expires_at {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        if self.chrome_needs_refresh {
            self.chrome_needs_refresh = false;
            self.sys.refresh_dynamic();
            let dark_now = Self::resolve_dark(self.settings.theme_mode, self.sys.system_dark_mode);
            apply_window_chrome(Self::extract_hwnd(frame), self.sys.build_number, dark_now);
        }

        let is_dark = Self::resolve_dark(self.settings.theme_mode, self.sys.system_dark_mode);
        let pal = GlassPalette::build(is_dark);
        if self.last_dark != Some(is_dark) {
            pal.apply_to_egui(ctx);
            self.last_dark = Some(is_dark);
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
                if let Some(logo_id) = self.active_logo_id(is_dark) {
                    Image::from_texture(SizedTexture::new(logo_id, vec2(18.0, 18.0))).paint_at(
                        ui,
                        Rect::from_center_size(pos2(x + 9.0, cy), vec2(18.0, 18.0)),
                    );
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
                    if let Some((id, prev)) = self.undo_stack.pop() {
                        pending.push(PendingCommand::UndoTweak(id, prev));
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
                let searching = !self.search_query.trim().is_empty();

                let mut nav_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(nav_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                nav_ui.spacing_mut().item_spacing.y = 2.0;
                let groups = [
                    (
                        strings.group_system(),
                        [
                            Category::Overview,
                            Category::AiCopilot,
                            Category::WindowsUpdate,
                            Category::Privacy,
                        ],
                    ),
                    (
                        strings.group_tuning(),
                        [
                            Category::DebloatUi,
                            Category::Performance,
                            Category::Maintenance,
                            Category::Network,
                        ],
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
                    for cat in cats {
                        let name = strings.category_name(*cat);
                        let selected = !self.settings_open
                            && !searching
                            && self.settings.active_category == *cat;
                        let count = if *cat == Category::Overview {
                            0
                        } else {
                            self.active_count_for_category(*cat)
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

                let page_key = if !self.search_query.trim().is_empty() {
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
                                let mut vc = ViewContext {
                                    strings: &strings,
                                    pal: &pal,
                                    sys: &self.sys,
                                    states: &self.states,
                                    backup: &self.backup,
                                    logo: self.active_logo_id(is_dark),
                                    busy: self.busy,
                                    search_query: &self.search_query,
                                    theme_mode: self.settings.theme_mode,
                                    language: self.settings.language,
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

        if let Some(tweak_id) = self.pending_confirm {
            if let Some(confirmed) = render_confirm_modal(ctx, tweak_id, &strings, &pal) {
                self.pending_confirm = None;
                if confirmed {
                    pending.push(PendingCommand::ToggleTweak(tweak_id, true));
                }
            }
        }

        if let Some(ref toast) = self.toast {
            render_toast(ctx, toast, &pal);
        }

        for action in ui_actions {
            match action {
                UiAction::SetTheme(mode) => self.set_theme(mode),
                UiAction::SetLanguage(lang) => self.set_language(lang, ctx),
                UiAction::ExportProfile => self.export_profile(&strings),
                UiAction::ImportProfile => self.import_profile(ctx),
                UiAction::PrepareCjkFont => self.ensure_cjk_font(ctx),
            }
        }

        for cmd in pending {
            self.dispatch_command(cmd, ctx);
        }
    }
}
