use crate::backup::BackupStore;
use crate::config::{AppSettings, ProfileExport, ThemeMode};
use crate::i18n::{Language, Strings};
use crate::system::dwm::{apply_window_backdrop, BackdropMode};
use crate::system::info::SystemInfo;
use crate::tweaks::{
    apply_tweak, debloat, network, refresh_tweak_state, run_action, scan_all, ActionId, Category,
    PresetKind, TweakId, TweakStates,
};
use crate::ui::theme::GlassPalette;
use crate::ui::views::{render_confirm_modal, render_main_view, render_toast, ViewContext};
use crate::ui::widgets::{
    badge_pill, glass_button, handle_window_resize_borders, paint_ambient_glass, paint_brand_mark,
    paint_rail_button, window_control_btn,
};
use egui::{
    load::SizedTexture, pos2, vec2, Align, Color32, ColorImage, CornerRadius, CursorIcon, Id,
    Image, Key, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, TextureId, TextureOptions, ViewportCommand,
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
    dwm_active: bool,
    dwm_needs_refresh: bool,
    last_visual_key: Option<(bool, bool)>,
    cjk_loaded: bool,
    logo_dark: Option<TextureHandle>,
    logo_light: Option<TextureHandle>,
    sidebar_open: bool,
    search_query: String,
    focus_search_next: bool,
    busy: bool,
    pending_confirm: Option<TweakId>,
    undo_stack: Vec<(TweakId, bool)>,
    toast: Option<ToastMessage>,
    rx: Receiver<WorkerResult>,
    tx: Sender<WorkerResult>,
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
        let hwnd_raw = Self::extract_hwnd(cc);
        let dwm_active = apply_window_backdrop(
            hwnd_raw,
            sys.build_number,
            is_dark,
            sys.transparency_enabled,
            settings.backdrop_mode,
        );

        let pal = GlassPalette::build(is_dark, dwm_active);
        pal.apply_to_egui(&cc.egui_ctx);

        let (logo_dark, logo_light) = Self::load_logo_textures(&cc.egui_ctx);

        let mut app = Self {
            settings,
            sys,
            states: TweakStates::default(),
            backup,
            dwm_active,
            dwm_needs_refresh: false,
            last_visual_key: Some((is_dark, dwm_active)),
            cjk_loaded,
            logo_dark,
            logo_light,
            sidebar_open: true,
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
                            self.settings.active_category = cat;
                            self.settings.save();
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
    }

    fn cycle_theme(&mut self) {
        self.settings.theme_mode = match self.settings.theme_mode {
            ThemeMode::Auto => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Auto,
        };
        self.settings.save();
        self.dwm_needs_refresh = true;
    }

    fn cycle_backdrop(&mut self) {
        self.settings.backdrop_mode = match self.settings.backdrop_mode {
            BackdropMode::Auto => BackdropMode::Acrylic,
            BackdropMode::Acrylic => BackdropMode::Mica,
            BackdropMode::Mica => BackdropMode::Solid,
            BackdropMode::Solid => BackdropMode::Auto,
        };
        self.settings.save();
        self.dwm_needs_refresh = true;
    }

    fn cycle_language(&mut self, ctx: &egui::Context) {
        let all = Language::all();
        let pos = all
            .iter()
            .position(|&l| l == self.settings.language)
            .unwrap_or(0);
        self.settings.language = all[(pos + 1) % all.len()];
        if self.settings.language == Language::Zh && !self.cjk_loaded {
            crate::load_windows_fonts(ctx, true);
            self.cjk_loaded = true;
        }
        self.settings.save();
    }

    fn active_count_for_category(&self, cat: Category) -> usize {
        TweakId::by_category(cat)
            .into_iter()
            .filter(|id| self.states.active.get(id).copied().unwrap_or(false))
            .count()
    }
}

impl eframe::App for OverloadApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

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

        if self.dwm_needs_refresh {
            self.dwm_needs_refresh = false;
            self.sys.refresh_dynamic();
            let dark_now = Self::resolve_dark(self.settings.theme_mode, self.sys.system_dark_mode);
            let hwnd = Self::extract_hwnd(frame);
            self.dwm_active = apply_window_backdrop(
                hwnd,
                self.sys.build_number,
                dark_now,
                self.sys.transparency_enabled,
                self.settings.backdrop_mode,
            );
        }

        let is_dark = Self::resolve_dark(self.settings.theme_mode, self.sys.system_dark_mode);
        let pal = GlassPalette::build(is_dark, self.dwm_active);
        let visual_key = (is_dark, self.dwm_active);
        if self.last_visual_key != Some(visual_key) {
            pal.apply_to_egui(ctx);
            self.last_visual_key = Some(visual_key);
        }

        let strings = Strings::new(self.settings.language);
        let mut pending: Vec<PendingCommand> = Vec::new();
        self.handle_hotkeys(ctx, &mut pending);

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let outer_radius: u8 = if is_maximized { 0 } else { 18 };
        let screen_rect = ctx.screen_rect();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin::same(0)),
            )
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                ui.painter()
                    .rect_filled(full_rect, CornerRadius::same(outer_radius), pal.shell_bg);
                ui.painter().rect_stroke(
                    full_rect,
                    CornerRadius::same(outer_radius),
                    Stroke::new(1.0, pal.border_outer),
                    StrokeKind::Inside,
                );

                let topbar_h = 44.0;
                let topbar_rect =
                    Rect::from_min_size(full_rect.min, vec2(full_rect.width(), topbar_h));
                let drag_rect = Rect::from_min_max(
                    pos2(topbar_rect.left() + 8.0, topbar_rect.top() + 5.0),
                    pos2(topbar_rect.right() - 134.0, topbar_rect.bottom()),
                );
                let drag_resp = ui.interact(
                    drag_rect,
                    Id::new("titlebar_drag"),
                    Sense::click_and_drag(),
                );
                if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag_resp.double_clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                }

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(topbar_rect), |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(logo_id) = self.active_logo_id(is_dark) {
                                    ui.add(Image::from_texture(SizedTexture::new(
                                        logo_id,
                                        vec2(22.0, 22.0),
                                    )));
                                } else {
                                    let (mark_r, _) =
                                        ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                                    paint_brand_mark(ui.painter(), mark_r.center(), 9.0, &pal);
                                }
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Overload Optimizer")
                                        .size(13.5)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.add_space(8.0);
                                if self.sys.is_admin {
                                    badge_pill(
                                        ui,
                                        strings.admin_badge_ok(),
                                        pal.safe_fg,
                                        pal.safe_bg,
                                    );
                                } else {
                                    badge_pill(
                                        ui,
                                        strings.admin_badge_warn(),
                                        pal.danger_fg,
                                        pal.danger_bg,
                                    );
                                }

                                if self.busy {
                                    ui.add_space(8.0);
                                    badge_pill(
                                        ui,
                                        strings.working_label(),
                                        pal.accent,
                                        pal.accent_soft,
                                    );
                                }

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if window_control_btn(ui, 2, &pal).clicked() {
                                        ctx.send_viewport_cmd(ViewportCommand::Close);
                                    }
                                    if window_control_btn(ui, 1, &pal).clicked() {
                                        ctx.send_viewport_cmd(ViewportCommand::Maximized(
                                            !is_maximized,
                                        ));
                                    }
                                    if window_control_btn(ui, 0, &pal).clicked() {
                                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                                    }
                                });
                            });
                        });
                });

                let body_rect = Rect::from_min_max(
                    pos2(full_rect.left() + 8.0, full_rect.top() + topbar_h),
                    pos2(full_rect.right() - 8.0, full_rect.bottom() - 8.0),
                );

                let rail_w = 54.0;
                let sidebar_w = if self.sidebar_open { 222.0 } else { 0.0 };
                let gap = 8.0;

                let rail_rect = Rect::from_min_size(body_rect.min, vec2(rail_w, body_rect.height()));
                ui.painter()
                    .rect_filled(rail_rect, CornerRadius::same(14), pal.rail_bg);
                ui.painter().rect_stroke(
                    rail_rect,
                    CornerRadius::same(14),
                    Stroke::new(1.0, pal.border_glass),
                    StrokeKind::Inside,
                );

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rail_rect), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        for &cat in Category::all() {
                            let active = self.settings.active_category == cat;
                            let count = self.active_count_for_category(cat);
                            if paint_rail_button(
                                ui,
                                cat,
                                active,
                                count,
                                strings.category_name(cat),
                                &pal,
                            )
                            .clicked()
                            {
                                self.settings.active_category = cat;
                                self.search_query.clear();
                                self.settings.save();
                            }
                            ui.add_space(4.0);
                        }

                        ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                            ui.add_space(8.0);
                            let toggle_label = if self.sidebar_open { "<" } else { ">" };
                            let (btn_r, resp) =
                                ui.allocate_exact_size(vec2(34.0, 28.0), Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                btn_r,
                                CornerRadius::same(10),
                                if resp.hovered() {
                                    pal.pill_hover_bg
                                } else {
                                    pal.pill_bg
                                },
                            );
                            ui.painter().text(
                                btn_r.center(),
                                egui::Align2::CENTER_CENTER,
                                toggle_label,
                                egui::FontId::proportional(13.0),
                                pal.text_secondary,
                            );
                            if resp.clicked() {
                                self.sidebar_open = !self.sidebar_open;
                            }
                        });
                    });
                });

                let mut content_left = rail_rect.right() + gap;

                if self.sidebar_open {
                    let sidebar_rect = Rect::from_min_size(
                        pos2(content_left, body_rect.top()),
                        vec2(sidebar_w, body_rect.height()),
                    );
                    ui.painter()
                        .rect_filled(sidebar_rect, CornerRadius::same(14), pal.sidebar_bg);
                    ui.painter().rect_stroke(
                        sidebar_rect,
                        CornerRadius::same(14),
                        Stroke::new(1.0, pal.border_glass),
                        StrokeKind::Inside,
                    );

                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sidebar_rect), |ui| {
                        egui::Frame::new()
                            .inner_margin(Margin::same(11))
                            .show(ui, |ui| {
                                let footer_h = 136.0;
                                let avail_h = ui.available_height();
                                let nav_h = (avail_h - footer_h).max(120.0);

                                let search_id = Id::new("global_search_input");
                                let edit = TextEdit::singleline(&mut self.search_query)
                                    .id(search_id)
                                    .hint_text(strings.search_placeholder())
                                    .desired_width(f32::INFINITY)
                                    .margin(Margin::symmetric(10, 6));
                                let resp = ui.add(edit);
                                if self.focus_search_next {
                                    resp.request_focus();
                                    self.focus_search_next = false;
                                }

                                ui.add_space(6.0);

                                egui::ScrollArea::vertical()
                                    .id_salt("sidebar_nav_scroll")
                                    .max_height((nav_h - 38.0).max(80.0))
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        let system_cats = [
                                            Category::Overview,
                                            Category::AiCopilot,
                                            Category::WindowsUpdate,
                                            Category::Privacy,
                                        ];
                                        let tuning_cats = [
                                            Category::DebloatUi,
                                            Category::Performance,
                                            Category::Maintenance,
                                            Category::Network,
                                        ];

                                        ui.label(
                                            RichText::new(strings.group_system())
                                                .size(10.5)
                                                .strong()
                                                .color(pal.text_muted),
                                        );
                                        ui.add_space(3.0);
                                        for cat in system_cats {
                                            self.render_sidebar_item(ui, cat, &strings, &pal);
                                        }

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(strings.group_tuning())
                                                .size(10.5)
                                                .strong()
                                                .color(pal.text_muted),
                                        );
                                        ui.add_space(3.0);
                                        for cat in tuning_cats {
                                            self.render_sidebar_item(ui, cat, &strings, &pal);
                                        }
                                    });

                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(4.0);

                                ui.horizontal(|ui| {
                                    if glass_button(
                                        ui,
                                        strings.theme_label(self.settings.theme_mode),
                                        false,
                                        &pal,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        self.cycle_theme();
                                    }
                                });
                                ui.horizontal(|ui| {
                                    if glass_button(
                                        ui,
                                        strings.glass_label(self.settings.backdrop_mode),
                                        false,
                                        &pal,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        self.cycle_backdrop();
                                    }
                                    if glass_button(
                                        ui,
                                        self.settings.language.short_code(),
                                        false,
                                        &pal,
                                        true,
                                    )
                                    .on_hover_text(self.settings.language.native_name())
                                    .clicked()
                                    {
                                        self.cycle_language(ctx);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    if glass_button(
                                        ui,
                                        strings.btn_export(),
                                        false,
                                        &pal,
                                        !self.busy,
                                    )
                                    .clicked()
                                    {
                                        self.export_profile(&strings);
                                    }
                                    if glass_button(
                                        ui,
                                        strings.btn_import(),
                                        false,
                                        &pal,
                                        !self.busy,
                                    )
                                    .clicked()
                                    {
                                        self.import_profile(ctx);
                                    }
                                });
                            });
                    });

                    content_left = sidebar_rect.right() + gap;
                }

                let canvas_rect =
                    Rect::from_min_max(pos2(content_left, body_rect.top()), body_rect.max);
                paint_ambient_glass(ui.painter(), canvas_rect, 16, &pal);

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(canvas_rect), |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(22, 18))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("main_canvas_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut vc = ViewContext {
                                        strings: &strings,
                                        pal: &pal,
                                        sys: &self.sys,
                                        states: &self.states,
                                        backup: &self.backup,
                                        logo: self.active_logo_id(is_dark),
                                        busy: self.busy,
                                        search_query: &self.search_query,
                                        commands: &mut pending,
                                    };
                                    render_main_view(ui, self.settings.active_category, &mut vc);

                                    ui.add_space(20.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(strings.hotkeys_hint())
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if glass_button(
                                                    ui,
                                                    strings.btn_rescan(),
                                                    false,
                                                    &pal,
                                                    !self.busy,
                                                )
                                                .clicked()
                                                {
                                                    pending.push(PendingCommand::RescanAll);
                                                }
                                                if !self.undo_stack.is_empty() {
                                                    if glass_button(
                                                        ui,
                                                        strings.btn_undo(),
                                                        false,
                                                        &pal,
                                                        !self.busy,
                                                    )
                                                    .clicked()
                                                    {
                                                        if let Some((id, prev)) =
                                                            self.undo_stack.pop()
                                                        {
                                                            pending.push(
                                                                PendingCommand::UndoTweak(id, prev),
                                                            );
                                                        }
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                        });
                });
            });

        handle_window_resize_borders(ctx, screen_rect, self.pending_confirm.is_some());

        if let Some(tweak_id) = self.pending_confirm {
            if let Some(confirmed) =
                render_confirm_modal(ctx, tweak_id, &strings, &pal, outer_radius)
            {
                self.pending_confirm = None;
                if confirmed {
                    pending.push(PendingCommand::ToggleTweak(tweak_id, true));
                }
            }
        }

        if let Some(ref toast) = self.toast {
            render_toast(ctx, toast, &pal);
        }

        for cmd in pending {
            self.dispatch_command(cmd, ctx);
        }
    }
}

impl OverloadApp {
    fn render_sidebar_item(
        &mut self,
        ui: &mut egui::Ui,
        cat: Category,
        strings: &Strings,
        pal: &GlassPalette,
    ) {
        let active = self.settings.active_category == cat && self.search_query.trim().is_empty();
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let fill = if active {
            pal.accent_soft
        } else if resp.hovered() {
            pal.pill_hover_bg
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            pal.accent_border
        } else {
            Color32::TRANSPARENT
        };

        ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
        if active {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(10),
                Stroke::new(1.0, border),
                StrokeKind::Inside,
            );
        }

        let text_color = if active {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        ui.painter().text(
            pos2(rect.left() + 12.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            strings.category_name(cat),
            egui::FontId::proportional(12.8),
            text_color,
        );

        let count = self.active_count_for_category(cat);
        if count > 0 && cat != Category::Overview {
            ui.painter().text(
                pos2(rect.right() - 10.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                count.to_string(),
                egui::FontId::proportional(11.0),
                pal.accent,
            );
        }

        if resp.clicked() {
            self.settings.active_category = cat;
            self.search_query.clear();
            self.settings.save();
        }
    }
}
