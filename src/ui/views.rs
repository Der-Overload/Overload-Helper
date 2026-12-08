use crate::app::{PendingCommand, ToastMessage};
use crate::backup::BackupStore;
use crate::i18n::Strings;
use crate::system::info::SystemInfo;
use crate::tweaks::{ActionId, Category, PresetKind, RiskLevel, TweakId, TweakStates};
use crate::ui::theme::GlassPalette;
use crate::ui::widgets::{
    badge_pill, glass_button, glass_card, glass_pill_chip, paint_brand_mark, pill_toggle,
};
use egui::{
    load::SizedTexture, vec2, Align, Color32, CornerRadius, Image, Layout, Margin, RichText,
    Stroke, TextureId, Ui,
};

pub struct ViewContext<'a> {
    pub strings: &'a Strings,
    pub pal: &'a GlassPalette,
    pub sys: &'a SystemInfo,
    pub states: &'a TweakStates,
    pub backup: &'a BackupStore,
    pub logo: Option<TextureId>,
    pub busy: bool,
    pub search_query: &'a str,
    pub commands: &'a mut Vec<PendingCommand>,
}

pub fn render_main_view(ui: &mut Ui, active_category: Category, vc: &mut ViewContext<'_>) {
    let query = vc.search_query.trim().to_lowercase();
    if !query.is_empty() {
        render_search_results(ui, &query, vc);
        return;
    }

    match active_category {
        Category::Overview => render_overview(ui, vc),
        Category::Maintenance => render_maintenance(ui, vc),
        Category::Network => render_network(ui, vc),
        Category::DebloatUi => render_debloat_ui(ui, vc),
        cat => render_category_tweaks(ui, cat, vc),
    }
}

fn render_overview(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    ui.add_space(14.0);
    ui.vertical_centered(|ui| {
        if let Some(logo_id) = vc.logo {
            ui.add(Image::from_texture(SizedTexture::new(
                logo_id,
                vec2(66.0, 66.0),
            )));
        } else {
            let (mark_rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), egui::Sense::hover());
            paint_brand_mark(ui.painter(), mark_rect.center(), 22.0, pal);
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new(s.hero_title())
                .size(26.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(s.hero_subtitle())
                .size(13.5)
                .color(pal.text_secondary),
        );
        ui.add_space(8.0);
        let sys_line = format!(
            "{} {} (Build {})  |  {:.1} GB RAM ({}%)  |  {}",
            vc.sys.os_name,
            vc.sys.display_version,
            vc.sys.build_number,
            vc.sys.total_ram_gb,
            vc.sys.used_ram_percent,
            vc.sys.cpu_name
        );
        ui.label(RichText::new(sys_line).size(11.5).color(pal.text_muted));
    });

    ui.add_space(18.0);

    ui.label(
        RichText::new(s.quick_actions_heading())
            .size(12.5)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(6.0);

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);

        if glass_pill_chip(ui, s.tweak_title(TweakId::RemoveCopilot), pal.accent, pal, !vc.busy).clicked() {
            let cur = vc.states.active.get(&TweakId::RemoveCopilot).copied().unwrap_or(false);
            vc.commands.push(PendingCommand::ToggleTweak(TweakId::RemoveCopilot, !cur));
        }
        if glass_pill_chip(ui, s.tweak_title(TweakId::RemoveOneDrive), pal.warn_fg, pal, !vc.busy).clicked() {
            let cur = vc.states.active.get(&TweakId::RemoveOneDrive).copied().unwrap_or(false);
            if !cur {
                vc.commands.push(PendingCommand::RequestConfirmation(TweakId::RemoveOneDrive));
            } else {
                vc.commands.push(PendingCommand::ToggleTweak(TweakId::RemoveOneDrive, false));
            }
        }
        if glass_pill_chip(ui, s.tweak_title(TweakId::UpdatesSafePause), pal.warn_fg, pal, !vc.busy).clicked() {
            let cur = vc.states.active.get(&TweakId::UpdatesSafePause).copied().unwrap_or(false);
            vc.commands.push(PendingCommand::ToggleTweak(TweakId::UpdatesSafePause, !cur));
        }
        if glass_pill_chip(ui, s.action_title(ActionId::CleanTempFiles), pal.safe_fg, pal, !vc.busy).clicked() {
            vc.commands.push(PendingCommand::RunAction(ActionId::CleanTempFiles));
        }
        if glass_pill_chip(ui, s.action_title(ActionId::CreateRestorePoint), pal.accent, pal, !vc.busy).clicked() {
            vc.commands.push(PendingCommand::RunAction(ActionId::CreateRestorePoint));
        }
        if glass_pill_chip(ui, s.action_title(ActionId::RestartExplorer), pal.text_secondary, pal, !vc.busy).clicked() {
            vc.commands.push(PendingCommand::RunAction(ActionId::RestartExplorer));
        }
        if vc.backup.count() > 0 {
            if glass_pill_chip(ui, s.btn_revert_all(), pal.danger_fg, pal, !vc.busy).clicked() {
                vc.commands.push(PendingCommand::RestoreAllBackups);
            }
        }
    });

    ui.add_space(18.0);

    let active_count = vc.states.active.values().filter(|&&v| v).count();
    let total_count = TweakId::all().len();

    ui.columns(3, |cols| {
        glass_card(&mut cols[0], pal, 14, Margin::same(14), |ui| {
            ui.label(RichText::new(s.status_active_tweaks()).size(11.5).color(pal.text_muted));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("{} / {}", active_count, total_count))
                    .size(21.0)
                    .strong()
                    .color(pal.text_primary),
            );
        });

        glass_card(&mut cols[1], pal, 14, Margin::same(14), |ui| {
            ui.label(RichText::new(s.status_backups()).size(11.5).color(pal.text_muted));
            ui.add_space(4.0);
            ui.label(
                RichText::new(vc.backup.count().to_string())
                    .size(21.0)
                    .strong()
                    .color(pal.safe_fg),
            );
        });

        glass_card(&mut cols[2], pal, 14, Margin::same(14), |ui| {
            ui.label(RichText::new(s.status_memory()).size(11.5).color(pal.text_muted));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("{}% ({:.1} GB)", vc.sys.used_ram_percent, vc.sys.total_ram_gb))
                    .size(21.0)
                    .strong()
                    .color(pal.accent),
            );
        });
    });

    ui.add_space(18.0);

    ui.label(
        RichText::new(s.profiles_heading())
            .size(12.5)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(6.0);

    ui.columns(3, |cols| {
        for (idx, preset) in [
            PresetKind::EssentialSafe,
            PresetKind::LowEndPc,
            PresetKind::Gamer,
        ]
        .iter()
        .enumerate()
        {
            let count = preset.tweaks(vc.sys).len();
            glass_card(&mut cols[idx], pal, 16, Margin::same(15), |ui| {
                ui.set_min_height(112.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.preset_name(*preset))
                            .size(14.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        badge_pill(ui, &format!("{}", count), pal.accent, pal.accent_soft);
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(s.preset_desc(*preset))
                        .size(12.0)
                        .color(pal.text_secondary),
                );
                ui.add_space(10.0);
                if glass_button(ui, s.btn_apply(), idx == 0, pal, !vc.busy).clicked() {
                    vc.commands.push(PendingCommand::ApplyPreset(*preset));
                }
            });
        }
    });
}

fn render_category_tweaks(ui: &mut Ui, cat: Category, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    ui.label(
        RichText::new(s.category_name(cat))
            .size(21.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(10.0);

    for id in TweakId::by_category(cat) {
        render_tweak_card(ui, id, vc);
        ui.add_space(8.0);
    }
}

fn render_debloat_ui(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    render_category_tweaks(ui, Category::DebloatUi, vc);

    let s = vc.strings;
    let pal = vc.pal;

    ui.add_space(6.0);
    glass_card(ui, pal, 14, Margin::same(14), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.action_title(ActionId::RemoveBloatwareAppx))
                            .size(14.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                    badge_pill(
                        ui,
                        &s.bloat_found_label(vc.states.bloat_count),
                        if vc.states.bloat_count > 0 { pal.warn_fg } else { pal.safe_fg },
                        if vc.states.bloat_count > 0 { pal.warn_bg } else { pal.safe_bg },
                    );
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(s.action_desc(ActionId::RemoveBloatwareAppx))
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glass_button(
                    ui,
                    s.btn_run(),
                    true,
                    pal,
                    !vc.busy && vc.states.bloat_count > 0,
                )
                .clicked()
                {
                    vc.commands
                        .push(PendingCommand::RunAction(ActionId::RemoveBloatwareAppx));
                }
            });
        });
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if glass_button(
            ui,
            s.action_title(ActionId::RestartExplorer),
            false,
            pal,
            !vc.busy,
        )
        .clicked()
        {
            vc.commands
                .push(PendingCommand::RunAction(ActionId::RestartExplorer));
        }
    });
}

fn render_maintenance(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    ui.label(
        RichText::new(s.category_name(Category::Maintenance))
            .size(21.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(10.0);

    let actions = [
        (ActionId::CreateRestorePoint, true),
        (ActionId::CleanTempFiles, false),
        (ActionId::CleanUpdateCache, false),
        (ActionId::EmptyRecycleBin, false),
        (ActionId::CleanupWinSxs, false),
    ];

    for (action, primary) in actions {
        render_action_card(ui, action, primary, vc);
        ui.add_space(8.0);
    }
}

fn render_network(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    ui.label(
        RichText::new(s.category_name(Category::Network))
            .size(21.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(10.0);

    glass_card(ui, pal, 14, Margin::same(14), |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.dns_heading())
                    .size(14.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge_pill(
                    ui,
                    &format!("{}: {}", s.status_dns(), vc.states.current_dns),
                    pal.accent,
                    pal.accent_soft,
                );
            });
        });
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for (action, dot) in [
                (ActionId::SetDnsCloudflare, pal.accent),
                (ActionId::SetDnsGoogle, pal.safe_fg),
                (ActionId::SetDnsQuad9, pal.warn_fg),
                (ActionId::SetDnsDhcp, pal.text_secondary),
            ] {
                if glass_pill_chip(ui, s.action_title(action), dot, pal, !vc.busy).clicked() {
                    vc.commands.push(PendingCommand::RunAction(action));
                }
            }
        });
    });

    ui.add_space(10.0);

    for id in TweakId::by_category(Category::Network) {
        render_tweak_card(ui, id, vc);
        ui.add_space(8.0);
    }

    render_action_card(ui, ActionId::FlushDns, false, vc);
    ui.add_space(8.0);
    render_action_card(ui, ActionId::ResetNetworkStack, false, vc);
}

fn render_search_results(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    let mut matched_any = false;
    for &id in TweakId::all() {
        let title = s.tweak_title(id).to_lowercase();
        let desc = s.tweak_desc(id).to_lowercase();
        if title.contains(query) || desc.contains(query) {
            matched_any = true;
            render_tweak_card(ui, id, vc);
            ui.add_space(8.0);
        }
    }

    let actions = [
        ActionId::CleanTempFiles,
        ActionId::CleanUpdateCache,
        ActionId::EmptyRecycleBin,
        ActionId::CleanupWinSxs,
        ActionId::CreateRestorePoint,
        ActionId::RemoveBloatwareAppx,
        ActionId::RestartExplorer,
        ActionId::FlushDns,
        ActionId::ResetNetworkStack,
        ActionId::SetDnsCloudflare,
        ActionId::SetDnsGoogle,
        ActionId::SetDnsQuad9,
        ActionId::SetDnsDhcp,
    ];
    for action in actions {
        let title = s.action_title(action).to_lowercase();
        let desc = s.action_desc(action).to_lowercase();
        if title.contains(query) || desc.contains(query) {
            matched_any = true;
            render_action_card(ui, action, false, vc);
            ui.add_space(8.0);
        }
    }

    if !matched_any {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("—").size(22.0).color(pal.text_muted));
        });
    }
}

fn render_tweak_card(ui: &mut Ui, id: TweakId, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let is_on = vc.states.active.get(&id).copied().unwrap_or(false);
    let win11_locked = id.requires_win11() && !vc.sys.is_windows_11;
    let can_interact = !vc.busy && !win11_locked;
    let has_bk = vc.backup.has_backup(id.key());

    glass_card(ui, pal, 14, Margin::same(14), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 150.0).max(200.0));
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.tweak_title(id))
                            .size(14.0)
                            .strong()
                            .color(if win11_locked { pal.text_muted } else { pal.text_primary }),
                    );
                    let (fg, bg) = match id.risk() {
                        RiskLevel::Safe => (pal.safe_fg, pal.safe_bg),
                        RiskLevel::Advanced => (pal.warn_fg, pal.warn_bg),
                    };
                    badge_pill(ui, s.risk_label(id.risk()), fg, bg);
                    if win11_locked {
                        badge_pill(ui, s.win11_only_note(), pal.text_muted, pal.pill_bg);
                    }
                });
                ui.add_space(3.0);
                ui.label(
                    RichText::new(s.tweak_desc(id))
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill_toggle(ui, is_on, can_interact, pal).clicked() {
                    let target = !is_on;
                    if target && id.requires_confirmation() {
                        vc.commands.push(PendingCommand::RequestConfirmation(id));
                    } else {
                        vc.commands.push(PendingCommand::ToggleTweak(id, target));
                    }
                }
                if has_bk {
                    ui.add_space(6.0);
                    if glass_button(ui, s.btn_revert(), false, pal, !vc.busy).clicked() {
                        vc.commands.push(PendingCommand::RevertSingleBackup(id));
                    }
                }
            });
        });
    });
}

fn render_action_card(ui: &mut Ui, action: ActionId, primary: bool, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;

    glass_card(ui, pal, 14, Margin::same(14), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 130.0).max(200.0));
                ui.label(
                    RichText::new(s.action_title(action))
                        .size(14.0)
                        .strong()
                        .color(pal.text_primary),
                );
                let desc = s.action_desc(action);
                if !desc.is_empty() {
                    ui.add_space(3.0);
                    ui.label(RichText::new(desc).size(12.0).color(pal.text_secondary));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glass_button(ui, s.btn_run(), primary, pal, !vc.busy).clicked() {
                    vc.commands.push(PendingCommand::RunAction(action));
                }
            });
        });
    });
}

pub fn render_toast(ctx: &egui::Context, toast: &ToastMessage, pal: &GlassPalette) {
    let fg = if toast.is_error {
        pal.danger_fg
    } else {
        pal.safe_fg
    };

    egui::Area::new(egui::Id::new("toast_overlay"))
        .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-22.0, -22.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(pal.canvas_bg)
                .stroke(Stroke::new(1.0, fg.gamma_multiply(0.75)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (dot_r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 4.0, fg);
                        ui.add_space(4.0);
                        ui.label(RichText::new(&toast.text).size(12.5).color(pal.text_primary));
                    });
                });
        });
}

pub fn render_confirm_modal(
    ctx: &egui::Context,
    tweak: TweakId,
    strings: &Strings,
    pal: &GlassPalette,
    outer_radius: u8,
) -> Option<bool> {
    let mut decision: Option<bool> = None;

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, egui::Sense::click());
            ui.painter().rect_filled(
                screen,
                CornerRadius::same(outer_radius),
                Color32::from_black_alpha(135),
            );
            if resp.clicked() {
                decision = Some(false);
            }
        });

    egui::Area::new(egui::Id::new("confirm_modal_card"))
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(pal.canvas_bg)
                .stroke(Stroke::new(1.0, pal.warn_fg.gamma_multiply(0.7)))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(Margin::same(22))
                .show(ui, |ui| {
                    ui.set_max_width(430.0);
                    let title = match tweak {
                        TweakId::UpdatesFullBlock => strings.full_block_warning_title(),
                        TweakId::RemoveOneDrive => strings.onedrive_warning_title(),
                        _ => strings.tweak_title(tweak),
                    };
                    let body = match tweak {
                        TweakId::UpdatesFullBlock => strings.full_block_warning_body(),
                        TweakId::RemoveOneDrive => strings.onedrive_warning_body(),
                        _ => strings.tweak_desc(tweak),
                    };

                    ui.label(RichText::new(title).size(16.5).strong().color(pal.text_primary));
                    ui.add_space(10.0);
                    ui.label(RichText::new(body).size(13.0).color(pal.text_secondary));
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if glass_button(ui, strings.btn_confirm(), true, pal, true).clicked() {
                                decision = Some(true);
                            }
                            ui.add_space(8.0);
                            if glass_button(ui, strings.btn_cancel(), false, pal, true).clicked() {
                                decision = Some(false);
                            }
                        });
                    });
                });
        });

    decision
}
