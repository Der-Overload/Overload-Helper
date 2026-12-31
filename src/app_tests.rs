use super::*;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Vec2};

struct Screen {
    ctx: egui::Context,
    app: OverloadApp,
    size: Vec2,
    dark: bool,
}

#[derive(Default)]
struct Output {
    text: Vec<(String, Rect)>,
    switches: Vec<Pos2>,
    pending: Vec<PendingCommand>,
    actions: Vec<UiAction>,
    repaint_delay: Duration,
}

impl Output {
    fn locate(&self, label: &str) -> Rect {
        self.text
            .iter()
            .find(|(name, _)| name == label)
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("Missing visible label {label:?}"))
    }
}

impl Screen {
    fn new() -> Self {
        let ctx = egui::Context::default();
        crate::load_windows_fonts(&ctx, true);
        let mut app = OverloadApp::from_state(
            AppSettings::default(),
            SystemInfo::detect(),
            BackupStore::default(),
            History::default(),
            1.0,
        );
        for &id in TweakId::all() {
            app.states.set_status(id, TweakStatus::Off);
        }
        app.apps_loaded = true;
        app.startup_items = Some(Ok(Vec::new()));
        app.drivers.started = true;
        app.drivers.search_cancelled = true;
        app.history.record(Activity::Scan, Outcome::Unconfirmed);
        Palette::build(true).apply_to_egui(&ctx);
        Self {
            ctx,
            app,
            size: vec2(1140.0, 744.0),
            dark: true,
        }
    }

    fn frame(&mut self, events: Vec<Event>, modifiers: Modifiers) -> Output {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            modifiers,
            ..Default::default()
        };
        let mut out = Output::default();
        let result = self.ctx.run(input, |ctx| {
            let strings = Strings::new(self.app.settings.language);
            self.app.handle_hotkeys(ctx, &mut out.pending);
            self.app.draw_workspace(
                ctx,
                &strings,
                &Palette::build(self.dark),
                &mut out.pending,
                &mut out.actions,
            );
        });
        out.repaint_delay = result.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        for clipped in result.shapes {
            if let egui::Shape::Rect(ref shape) = clipped.shape {
                if shape.rect.size() == vec2(40.0, 22.0)
                    && clipped.clip_rect.contains(shape.rect.center())
                {
                    out.switches.push(shape.rect.center());
                }
            }
            if let egui::Shape::Text(text) = clipped.shape {
                let bounds = Rect::from_min_size(text.pos, text.galley.size());
                if bounds.intersects(clipped.clip_rect) {
                    out.text.push((text.galley.job.text.clone(), bounds));
                }
            }
        }
        out
    }

    fn draw(&mut self) -> Output {
        self.frame(Vec::new(), Modifiers::NONE)
    }

    fn click_at(&mut self, pos: Pos2) -> Output {
        let pointer = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(
            vec![Event::PointerMoved(pos), pointer(true)],
            Modifiers::NONE,
        );
        self.frame(vec![pointer(false)], Modifiers::NONE)
    }

    fn click(&mut self, label: &str) -> Output {
        let rect = self.draw().locate(label);
        self.click_at(rect.center())
    }

    fn key(&mut self, key: Key, ctrl: bool) -> Output {
        let modifiers = Modifiers {
            ctrl,
            command: ctrl,
            ..Default::default()
        };
        let key_event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let result = self.frame(vec![key_event(true)], modifiers);
        self.frame(vec![key_event(false)], Modifiers::NONE);
        result
    }
}

#[test]
fn every_page_fits_both_window_sizes_themes_and_all_languages() {
    let mut screen = Screen::new();
    for &lang in Language::all() {
        screen.app.settings.language = lang;
        let s = Strings::new(lang);
        for dark in [true, false] {
            screen.dark = dark;
            Palette::build(dark).apply_to_egui(&screen.ctx);
            for size in [vec2(840.0, 540.0), vec2(1140.0, 744.0)] {
                screen.size = size;
                for &cat in Category::all() {
                    screen.app.settings_open = false;
                    screen.app.settings.active_category = cat;
                    screen.app.settings.apps_section = AppsSection::Installed;
                    let frame = screen.draw();
                    assert!(frame.pending.is_empty());
                    for &nav in Category::all() {
                        let rect = frame.locate(s.category_name(nav));
                        assert!(
                            rect.left() > 0.0
                                && rect.right() < (size.x * 0.194).clamp(202.0, 238.0),
                            "{lang:?} {size:?} {nav:?} {rect:?}"
                        );
                        assert!(rect.top() > 66.0 && rect.bottom() <= size.y);
                    }
                    let last = frame.locate(s.category_name(Category::Drivers));
                    let history = frame.locate(s.category_name(Category::History));
                    assert!(last.bottom() < history.top() - 8.0);
                    let title = if cat == Category::Overview {
                        s.overview()
                    } else {
                        s.category_name(cat)
                    };
                    assert!(
                        frame
                            .text
                            .iter()
                            .any(|(label, rect)| label == title && rect.left() > 202.0),
                        "Missing title {lang:?} {size:?} {cat:?}"
                    );
                }
                for tab in [AppsSection::Startup, AppsSection::Factory] {
                    screen.app.settings.active_category = Category::Apps;
                    screen.app.settings.apps_section = tab;
                    let frame = screen.draw();
                    for label in [
                        s.apps_installed_tab(),
                        s.apps_startup_tab(),
                        s.apps_factory_tab(),
                    ] {
                        assert!(frame.locate(label).right() <= size.x);
                    }
                }
                screen.app.settings_open = true;
                let settings = screen.draw();
                for label in [
                    s.appearance_heading(),
                    s.theme_heading(),
                    s.language_heading(),
                ] {
                    assert!(settings.locate(label).right() <= size.x);
                }
                screen.app.search_query = "qqqq94738".into();
                screen.draw().locate(s.search_no_results());
                screen.app.search_query.clear();
            }
        }
    }
}

#[test]
fn navigation_and_shortcuts_reach_the_same_pages() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::PtBr);
    screen.size = vec2(840.0, 540.0);
    let keys = [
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
        Key::Minus,
        Key::H,
    ];
    assert_eq!(Category::all().len(), keys.len());
    for (&cat, key) in Category::all().iter().zip(keys) {
        screen.click(s.category_name(cat));
        assert_eq!(screen.app.settings.active_category, cat);
        screen.app.settings.active_category = Category::Overview;
        screen.key(key, true);
        assert_eq!(screen.app.settings.active_category, cat);
        assert!(!screen.app.settings_open);
    }
    screen.key(Key::Comma, true);
    assert!(screen.app.settings_open);
    assert!(matches!(
        screen.key(Key::F5, false).pending.as_slice(),
        [PendingCommand::RescanAll]
    ));
    assert!(matches!(
        screen.key(Key::R, true).pending.as_slice(),
        [PendingCommand::RescanAll]
    ));
    for theme in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Auto] {
        screen.key(Key::T, true);
        assert_eq!(screen.app.settings.theme_mode, theme);
    }
    assert!(screen.app.settings_changed.is_some());
    screen.key(Key::F, true);
    assert!(screen
        .ctx
        .memory(|m| m.has_focus(Id::new("global_search_input"))));
    screen.frame(vec![Event::Text("teste".into())], Modifiers::NONE);
    assert_eq!(screen.app.search_query, "teste");
    screen.key(Key::Escape, false);
    assert!(screen.app.search_query.is_empty());
}

#[test]
fn importing_does_not_reset_unowned_or_unverified_settings() {
    assert!(!should_change_profile(TweakStatus::On, false, false));
    assert!(!should_change_profile(TweakStatus::Off, false, true));
    assert!(!should_change_profile(TweakStatus::Unverified, true, true));
    assert!(!should_change_profile(TweakStatus::Absent, true, false));
    assert!(should_change_profile(TweakStatus::On, false, true));
    assert!(should_change_profile(TweakStatus::Partial, true, false));
}

#[test]
fn unknown_profile_items_do_not_look_already_applied() {
    let mut screen = Screen::new();
    let id = TweakId::RemoveCopilot;
    screen.app.states.set_status(id, TweakStatus::Unverified);
    screen.app.review_profile(vec![(id, true)], None);
    assert!(screen.app.pending_confirm.is_none());
    assert!(screen.app.toast.as_ref().unwrap().is_error);
    screen.app.states.set_status(id, TweakStatus::On);
    screen.app.review_profile(vec![(id, true)], None);
    assert!(!screen.app.toast.as_ref().unwrap().is_error);
}

#[test]
fn profile_and_history_clicks_only_queue_the_review() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::PtBr);
    for preset in [
        PresetKind::EssentialSafe,
        PresetKind::LowEndPc,
        PresetKind::Gamer,
    ] {
        let mut tap = screen.click(s.preset_name(preset));
        assert!(matches!(tap.pending.as_slice(), [PendingCommand::ApplyPreset(p)] if *p == preset));
        screen
            .app
            .dispatch_command(tap.pending.remove(0), &screen.ctx);
        assert!(
            matches!(&screen.app.pending_confirm, Some(ConfirmTarget::Profile(rows, Some(p), None)) if *p == preset && !rows.is_empty())
        );
        screen.key(Key::Escape, false);
        assert!(screen.app.pending_confirm.is_none());
    }
    screen.app.busy = true;
    assert!(screen
        .click(s.preset_name(PresetKind::Gamer))
        .pending
        .is_empty());
    screen.app.busy = false;
    screen.app.select_category(Category::History);
    let tap = screen.click(s.history_clear());
    assert!(matches!(tap.actions.as_slice(), [UiAction::ClearHistory]));
    assert_eq!(screen.app.history.events().len(), 1);
    screen.app.select_category(Category::Defender);
    let tap = screen.click(s.security_open());
    assert!(matches!(tap.actions.as_slice(), [UiAction::OpenSecurity]));
    assert!(tap.pending.is_empty());
}

#[test]
fn every_setting_and_action_is_localized_and_addressable() {
    let keys: HashSet<_> = TweakId::all().iter().map(TweakId::key).collect();
    assert_eq!(keys.len(), TweakId::all().len());
    assert_eq!(
        TweakId::by_category(Category::Defender),
        vec![TweakId::RemoveDefenderFull]
    );
    for &lang in Language::all() {
        let s = Strings::new(lang);
        for &id in TweakId::all() {
            assert_eq!(TweakId::from_key(id.key()), Some(id));
            assert!(Category::all().contains(&id.category()));
            assert!(!s.tweak_title(id).trim().is_empty() && !s.tweak_desc(id).trim().is_empty());
            assert!(s
                .tweak_info(id)
                .iter()
                .all(|(head, body)| !head.is_empty() && !body.is_empty()));
        }
        for action in ActionId::ALL {
            assert!(
                !s.action_title(action).trim().is_empty()
                    && !s.action_desc(action).trim().is_empty()
            );
            assert!(s
                .action_info(action)
                .iter()
                .all(|(head, body)| !head.is_empty() && !body.is_empty()));
        }
    }
}

#[test]
fn search_routes_every_toggle_without_applying_it() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::PtBr);
    for &id in TweakId::all() {
        screen.app.search_query = s.tweak_title(id).into();
        for status in [TweakStatus::Off, TweakStatus::On] {
            screen.app.states.set_status(id, status);
            let frame = screen.draw();
            let title = frame.locate(s.tweak_title(id));
            let hit = frame
                .switches
                .iter()
                .min_by_key(|pos| (pos.y - title.center().y).abs() as i32)
                .unwrap_or_else(|| panic!("No switch for {id:?}"));
            let commands = screen.click_at(*hit).pending;
            let expected = status == TweakStatus::Off;
            if expected && id.requires_confirmation() {
                assert!(
                    matches!(commands.as_slice(), [PendingCommand::RequestConfirmation(key)] if *key == id),
                    "{id:?}"
                );
            } else {
                assert!(
                    matches!(commands.as_slice(), [PendingCommand::ToggleTweak(key, value)] if *key == id && *value == expected),
                    "{id:?}"
                );
            }
        }
        screen.app.states.set_status(id, TweakStatus::Off);
    }
    for state in [
        TweakStatus::Unverified,
        TweakStatus::Unavailable,
        TweakStatus::Absent,
        TweakStatus::RestartNeeded,
    ] {
        screen.app.search_query = s.tweak_title(TweakId::DisableRecall).into();
        screen.app.states.set_status(TweakId::DisableRecall, state);
        assert!(screen.draw().switches.is_empty());
    }
}

#[test]
fn search_routes_every_action_and_preserves_confirmation_gates() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::PtBr);
    for action in ActionId::ALL {
        screen.app.search_query = s.action_title(action).into();
        let frame = screen.draw();
        let title = frame.locate(s.action_title(action));
        let (_, run) = frame
            .text
            .iter()
            .filter(|(label, _)| label == s.btn_run())
            .min_by_key(|(_, rect)| (rect.center().y - title.center().y).abs() as i32)
            .unwrap_or_else(|| panic!("No button for {action:?}"));
        let commands = screen.click_at(run.center()).pending;
        if action == ActionId::RestoreDnsOriginal {
            assert!(commands.is_empty());
        } else if action.requires_confirmation() {
            assert!(
                matches!(commands.as_slice(), [PendingCommand::RequestAction(key)] if *key == action),
                "{action:?}"
            );
        } else {
            assert!(
                matches!(commands.as_slice(), [PendingCommand::RunAction(key)] if *key == action),
                "{action:?}"
            );
        }
    }
}

#[test]
fn a_disconnected_inventory_is_incomplete_and_a_late_preview_cannot_replace_it() {
    let mut screen = Screen::new();
    let (sender, receiver) = mpsc::channel();
    screen.app.apps_rx = Some(receiver);
    drop(sender);
    assert!(screen.app.receive_apps());
    assert!(screen.app.apps_partial);
    assert!(screen.app.apps_loaded);
    let (sender, receiver) = mpsc::channel();
    screen.app.apps_rx = Some(receiver);
    screen.app.set_apps(apps::Inventory {
        apps: Vec::new(),
        complete: true,
    });
    assert!(sender.send(AppListUpdate::Desktop(Vec::new())).is_err());
    assert!(!screen.app.receive_apps());
    assert!(!screen.app.apps_partial);
}

#[test]
fn only_confirmed_results_are_successful() {
    let mut states = TweakStates::default();
    assert!(!states.scan_complete());
    for &id in TweakId::all() {
        states.set_status(id, TweakStatus::Off);
    }
    assert!(states.scan_complete());
    states.bloat_scan_error = Some(String::new());
    assert!(!states.scan_complete());
    states.bloat_scan_error = None;
    states.set_status(TweakId::RemoveCopilot, TweakStatus::Unverified);
    assert!(!states.scan_complete());
    assert!(!TweakStatus::Unverified.available());
    for status in [
        TweakStatus::Partial,
        TweakStatus::RestartNeeded,
        TweakStatus::Unverified,
        TweakStatus::Unavailable,
    ] {
        assert!(!status.confirms(false) && !status.confirms(true));
    }
    assert_eq!(
        WorkerNotice::StartupUnconfirmed.outcome(),
        Outcome::Unconfirmed
    );
    assert_eq!(WorkerNotice::ScanPartial.outcome(), Outcome::Unconfirmed);
    assert_eq!(
        WorkerNotice::TweakUnconfirmed(TweakId::DisableWidgets).outcome(),
        Outcome::Unconfirmed
    );
    assert_eq!(
        PendingCommand::ApplyReviewedProfile(Vec::new(), Some(PresetKind::Gamer), None).activity(),
        Some(Activity::Preset(PresetKind::Gamer))
    );
}

#[test]
fn cancelled_driver_results_do_not_replace_the_next_scan() {
    let mut screen = Screen::new();
    screen.app.drivers.started = true;
    screen.app.drivers.generation = 4;
    screen.app.drivers.searching = true;
    screen
        .app
        .handle_driver_action(UiAction::DriverCancelSearch, &screen.ctx);
    for event in [
        DriverEvent::CatalogProgress(23),
        DriverEvent::Progress { done: 5, total: 6 },
        DriverEvent::SearchFinished,
    ] {
        screen.app.driver_tx.send((4, event)).unwrap();
    }
    screen
        .app
        .receive_driver_events(&Strings::new(Language::PtBr), &screen.ctx);
    assert!(screen.app.drivers.search_cancelled);
    assert!(!screen.app.drivers.search_complete());
    assert_eq!(screen.app.drivers.progress, (0, 0));
    assert_eq!(screen.app.drivers.catalog_checked, 0);
    assert_eq!(screen.app.history.events()[0].outcome, Outcome::Cancelled);
}

#[test]
fn driver_progress_accumulates_without_regressing_or_claiming_success() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::En);
    screen.app.settings.language = Language::En;
    screen.app.settings.active_category = Category::Drivers;
    screen.app.drivers.started = true;
    screen.app.drivers.search_cancelled = false;
    screen.app.drivers.searching = true;
    screen.app.drivers.generation = 2;
    for (generation, event) in [
        (2, DriverEvent::Progress { done: 3, total: 5 }),
        (2, DriverEvent::CatalogProgress(15)),
        (1, DriverEvent::CatalogProgress(99)),
        (2, DriverEvent::Progress { done: 2, total: 5 }),
        (2, DriverEvent::CatalogProgress(10)),
        (1, DriverEvent::SearchFinished),
    ] {
        screen.app.driver_tx.send((generation, event)).unwrap();
    }
    screen.app.receive_driver_events(&s, &screen.ctx);
    assert!(screen.app.drivers.searching);
    assert_eq!(screen.app.drivers.progress, (3, 5));
    assert_eq!(screen.app.drivers.catalog_checked, 25);
    let progress = screen.draw();
    assert!(progress
        .text
        .iter()
        .any(|(label, _)| label.contains(&s.catalog_checked(25))));
    screen
        .app
        .driver_tx
        .send((2, DriverEvent::WuBlocked))
        .unwrap();
    screen
        .app
        .driver_tx
        .send((2, DriverEvent::SearchFinished))
        .unwrap();
    screen.app.receive_driver_events(&s, &screen.ctx);
    assert!(!screen.app.drivers.search_complete());
    assert_eq!(screen.app.history.events()[0].outcome, Outcome::Unconfirmed);
    screen.draw().locate(s.drivers_search_incomplete());
}

#[test]
fn live_driver_summary_fits_all_languages_and_blocks_updates_during_search() {
    let mut screen = Screen::new();
    screen.app.settings.active_category = Category::Drivers;
    screen.app.drivers.search_cancelled = false;
    screen.app.drivers.searching = true;
    screen.app.drivers.progress = (33, 41);
    screen.app.drivers.catalog_checked = 1234;
    screen.app.drivers.components_loaded = true;
    screen.app.drivers.components.push(ComponentStatus {
        id: ComponentId::VcModern,
        state: ComponentState::Outdated,
        installed: "1.0".into(),
        latest: "2.0".into(),
    });
    for &lang in Language::all() {
        screen.app.settings.language = lang;
        let s = Strings::new(lang);
        for dark in [true, false] {
            screen.dark = dark;
            Palette::build(dark).apply_to_egui(&screen.ctx);
            for size in [vec2(840.0, 540.0), vec2(1140.0, 744.0)] {
                screen.size = size;
                let view = screen.draw();
                let title = view.locate(&s.drivers_updates_count(1));
                let counter = view
                    .text
                    .iter()
                    .find(|(label, _)| label.contains("1234"))
                    .unwrap()
                    .1;
                let update = view.locate(s.btn_update_all());
                assert!(
                    counter.right() < update.left() && title.right() < update.left(),
                    "{lang:?} {size:?}"
                );
                assert!(view.locate(s.btn_cancel()).right() < size.x);
            }
        }
        assert!(screen.click(s.btn_update_all()).actions.is_empty());
        assert!(matches!(
            screen.click(s.btn_cancel()).actions.as_slice(),
            [UiAction::DriverCancelSearch]
        ));
    }
}

#[test]
fn pending_scan_unblocks_known_options_and_does_not_overwrite_a_newer_change() {
    let mut screen = Screen::new();
    let app = &mut screen.app;
    app.busy = true;
    app.states = TweakStates::default();
    let (tx, rx) = mpsc::channel();
    app.first_read = Some(rx);
    let mut preview = TweakStates::default();
    preview.set_status(TweakId::EnableGameMode, TweakStatus::Off);
    tx.send(preview.clone()).unwrap();
    app.receive_initial_scan();
    assert!(!app.busy);
    assert!(!app.close_blocked());
    assert!(app.first_read.is_some());
    assert_eq!(app.states.status(TweakId::EnableGameMode), TweakStatus::Off);
    assert_eq!(
        app.states.status(TweakId::DisableRecall),
        TweakStatus::Unverified
    );

    app.busy = true;
    app.writing = true;
    preview.set_status(TweakId::DisableRecall, TweakStatus::On);
    preview.set_status(TweakId::RemoveCopilot, TweakStatus::Off);
    preview.inventory_loaded = true;
    preview.bloat_scan_error = Some("inventory".into());
    tx.send(preview).unwrap();
    app.receive_initial_scan();
    assert!(app.close_blocked());
    assert!(app.first_read.is_some());
    app.states
        .set_status(TweakId::EnableGameMode, TweakStatus::On);
    app.states
        .set_status(TweakId::RemoveCopilot, TweakStatus::On);
    app.busy = false;
    app.writing = false;
    app.receive_initial_scan();
    assert!(app.first_read.is_none());
    assert_eq!(app.states.status(TweakId::EnableGameMode), TweakStatus::On);
    assert_eq!(app.states.status(TweakId::DisableRecall), TweakStatus::On);
    assert_eq!(app.states.status(TweakId::RemoveCopilot), TweakStatus::On);
    assert!(app.states.inventory_loaded);
    assert_eq!(app.states.bloat_scan_error.as_deref(), Some("inventory"));
}

#[test]
fn closing_is_blocked_only_during_writes_and_driver_installs() {
    let mut screen = Screen::new();
    let app = &mut screen.app;
    app.busy = true;
    app.drivers.searching = true;
    assert!(!app.close_blocked());
    app.drivers.installing = true;
    assert!(app.close_blocked());
    app.drivers.installing = false;
    app.writing = true;
    assert!(app.close_blocked());
}

#[test]
fn restore_failure_cannot_replace_a_confirmation_in_progress() {
    let mut screen = Screen::new();
    let app = &mut screen.app;
    app.queue_confirm(ConfirmTarget::ClearHistory);
    app.driver_tx
        .send((
            0,
            DriverEvent::RestoreFailed(Vec::new(), RestoreIssue::NotCreated),
        ))
        .unwrap();
    app.receive_driver_events(&Strings::new(Language::PtBr), &screen.ctx);
    app.advance_confirm(&screen.ctx);
    assert!(matches!(
        app.pending_confirm,
        Some(ConfirmTarget::ClearHistory)
    ));
    app.pending_confirm.take();
    app.advance_confirm(&screen.ctx);
    assert!(matches!(
        app.pending_confirm,
        Some(ConfirmTarget::DriversNoRestore(_, RestoreIssue::NotCreated))
    ));
    assert!(app.queued_confirms.is_empty());
}

#[test]
fn application_search_remains_local_for_refresh() {
    let mut screen = Screen::new();
    let app = &mut screen.app;
    app.search_query = "local".into();
    app.settings.active_category = Category::Apps;
    for tab in [
        AppsSection::Installed,
        AppsSection::Startup,
        AppsSection::Factory,
    ] {
        app.settings.apps_section = tab;
        assert_eq!(app.active_section(), Some(Category::Apps));
    }
    app.settings.active_category = Category::Privacy;
    assert_eq!(app.active_section(), None);
    app.search_query.clear();
    assert_eq!(app.active_section(), Some(Category::Privacy));
    app.settings_open = true;
    assert_eq!(app.active_section(), None);
}

#[test]
fn a_mixed_profile_keeps_unverified_items_out_of_the_apply_list_and_reports_them() {
    let mut screen = Screen::new();
    let unavailable = TweakId::RemoveCopilot;
    let known = TweakId::EnableGameMode;
    screen
        .app
        .states
        .set_status(unavailable, TweakStatus::Unverified);
    screen
        .app
        .review_profile(vec![(unavailable, true), (known, true)], None);
    assert!(
        matches!(&screen.app.pending_confirm, Some(ConfirmTarget::Profile(rows, None, Some(id)))
        if *id == unavailable && rows.as_slice() == [(known, true)])
    );
}

#[test]
fn game_mode_restore_uses_the_saved_value_including_the_enabled_default() {
    use crate::backup::{RegBackupEntry, TweakBackup};
    use crate::system::exec::{Hive, RegValueSnapshot};
    let id = TweakId::EnableGameMode;
    let mut backup = BackupStore::default();
    assert_eq!(restored_target(id, &backup), None);
    for (original, expected) in [
        (RegValueSnapshot::Missing, Some(true)),
        (RegValueSnapshot::Dword(1), Some(true)),
        (RegValueSnapshot::Dword(0), Some(false)),
        (RegValueSnapshot::String("wrong type".into()), None),
    ] {
        backup.entries.insert(
            id.key().into(),
            TweakBackup {
                registry: vec![RegBackupEntry {
                    hive: Hive::Hkcu,
                    path: "GameBar".into(),
                    name: "AutoGameModeEnabled".into(),
                    original,
                }],
                ..Default::default()
            },
        );
        assert_eq!(restored_target(id, &backup), expected);
    }
}

#[test]
fn waiting_for_catalog_results_does_not_continuously_redraw() {
    let mut screen = Screen::new();
    screen.app.settings.active_category = Category::Drivers;
    screen.app.drivers.search_cancelled = false;
    screen.app.drivers.searching = true;
    screen.app.drivers.progress = (13, 41);
    screen.app.drivers.catalog_checked = 99;
    for _ in 0..20 {
        screen.draw();
    }
    assert!(screen.draw().repaint_delay > Duration::from_millis(100));
}

#[test]
fn driver_refresh_waits_for_pending_dialogs_and_installation() {
    let mut screen = Screen::new();
    let app = &mut screen.app;
    app.drivers.restart_search = true;
    assert!(app.should_search_drivers());
    app.queue_confirm(ConfirmTarget::ClearHistory);
    app.queue_confirm(ConfirmTarget::Drivers(Vec::new()));
    app.settings.active_category = Category::Drivers;
    app.drivers.restart_search = false;
    app.dispatch_command(PendingCommand::RescanAll, &screen.ctx);
    assert!(app.drivers.restart_search);
    assert!(!app.drivers.searching);
    assert!(!app.should_search_drivers());
    app.pending_confirm.take();
    assert!(!app.should_search_drivers());
    app.advance_confirm(&screen.ctx);
    assert!(!app.should_search_drivers());
    app.pending_confirm.take();
    app.drivers.installing = true;
    assert!(!app.should_search_drivers());
    app.drivers.installing = false;
    assert!(app.should_search_drivers());
}

#[test]
fn close_requested_in_the_same_frame_as_a_write_is_cancelled() {
    let mut screen = Screen::new();
    let s = Strings::new(Language::PtBr);
    let mut raw = RawInput::default();
    raw.viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    let result = screen.ctx.run(raw, |ctx| {
        screen.app.writing = true;
        screen.app.finish_close_request(ctx, false, &s);
    });
    let commands = &result.viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(commands
        .iter()
        .any(|command| matches!(command, ViewportCommand::CancelClose)));
    assert!(screen.app.toast.as_ref().unwrap().is_error);
    let clicked = screen.ctx.run(RawInput::default(), |ctx| {
        screen.app.finish_close_request(ctx, true, &s);
    });
    assert!(!clicked.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .iter()
        .any(|command| matches!(command, ViewportCommand::Close)));
}
