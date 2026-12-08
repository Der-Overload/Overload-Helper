use crate::app::{PendingCommand, ToastMessage, UiAction};
use crate::backup::BackupStore;
use crate::config::ThemeMode;
use crate::i18n::{Language, Strings};
use crate::system::info::SystemInfo;
use crate::tweaks::apps::{InstalledApp, Remover};
use crate::tweaks::{ActionId, Category, PresetKind, RiskLevel, TweakId, TweakStates};
use crate::ui::theme::GlassPalette;
use crate::ui::widgets::{
    button, button_width, chip_at, chip_width, group, icon, icon_button, icon_font, keycap_row,
    page_title, paint_floating_glass, paint_glass, paint_tag, row, row_with_lead, section_label,
    segmented, semibold, tag_width, toggle, ButtonStyle, RowLead, RowSpec,
};
use egui::emath::GuiRounding;
use egui::text::LayoutJob;
use egui::{
    load::SizedTexture, pos2, vec2, Align, Align2, Color32, FontId, Image, Rect, RichText, Sense,
    Stroke, TextureHandle, TextureId, Ui,
};
use std::collections::HashMap;

pub struct ViewContext<'a> {
    pub strings: &'a Strings,
    pub pal: &'a GlassPalette,
    pub sys: &'a SystemInfo,
    pub states: &'a TweakStates,
    pub backup: &'a BackupStore,
    pub logo: Option<(TextureId, f32)>,
    pub busy: bool,
    pub search_query: &'a str,
    pub theme_mode: ThemeMode,
    pub language: Language,
    pub apps: &'a [InstalledApp],
    pub apps_loaded: bool,
    pub app_icons: &'a HashMap<String, Option<TextureHandle>>,
    pub commands: &'a mut Vec<PendingCommand>,
    pub ui_actions: &'a mut Vec<UiAction>,
}

pub fn render_main_view(
    ui: &mut Ui,
    active_category: Category,
    settings_open: bool,
    vc: &mut ViewContext<'_>,
) {
    let query = vc.search_query.trim().to_lowercase();
    if !query.is_empty() {
        render_search_results(ui, &query, vc);
        return;
    }
    if settings_open {
        render_settings(ui, vc);
        return;
    }

    match active_category {
        Category::Overview => render_overview(ui, vc),
        Category::Maintenance => render_maintenance(ui, vc),
        Category::Network => render_network(ui, vc),
        Category::DebloatUi => render_debloat_ui(ui, vc),
        Category::Apps => render_apps(ui, vc),
        cat => render_category_tweaks(ui, cat, vc),
    }
}

fn centered_text(ui: &mut Ui, text: &str, font: FontId, color: Color32, max_w: f32) {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, max_w);
    job.halign = Align::Center;
    let galley = ui.painter().layout_job(job);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, galley.size().y), Sense::hover());
    ui.painter()
        .galley(pos2(rect.center().x, rect.top()), galley, color);
}

fn render_overview(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let w = ui.available_width();

    ui.add_space(4.0);
    if let Some((logo_id, side)) = vc.logo {
        let (rect, _) = ui.allocate_exact_size(vec2(w, 56.0), Sense::hover());
        let min = (rect.center() - vec2(side, side) * 0.5).round_to_pixels(ui.pixels_per_point());
        Image::from_texture(SizedTexture::new(logo_id, vec2(side, side)))
            .paint_at(ui, Rect::from_min_size(min, vec2(side, side)));
        ui.add_space(14.0);
    }
    centered_text(ui, s.hero_title(), semibold(28.0), pal.text, w);
    ui.add_space(6.0);
    centered_text(
        ui,
        s.hero_subtitle(),
        FontId::proportional(13.5),
        pal.text_secondary,
        w.min(520.0),
    );
    ui.add_space(26.0);
    render_quick_chips(ui, vc);
    ui.add_space(30.0);

    section_label(ui, s.profiles_heading(), pal);
    render_preset_cards(ui, vc);

    ui.add_space(16.0);
    render_stats_strip(ui, vc);
}

fn render_quick_chips(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let enabled = !vc.busy;

    let mut chips: Vec<(&str, &str, u8)> = vec![
        (icon::ROBOT, s.tweak_title(TweakId::RemoveCopilot), 0),
        (icon::CLOUD, s.tweak_title(TweakId::RemoveOneDrive), 1),
        (icon::PAUSE, s.tweak_title(TweakId::UpdatesSafePause), 2),
        (icon::BROOM, s.action_title(ActionId::CleanTempFiles), 3),
        (icon::HISTORY, s.action_title(ActionId::CreateRestorePoint), 4),
        (icon::FOLDER, s.action_title(ActionId::RestartExplorer), 5),
    ];
    if vc.backup.count() > 0 {
        chips.push((icon::UNDO, s.btn_revert_all(), 6));
    }

    let avail = ui.available_width();
    let gap = 8.0;
    let h = 34.0;
    let mut rows: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
    let mut line_w = 0.0;
    for (idx, (_, label, _)) in chips.iter().enumerate() {
        let cw = chip_width(ui, label).min(avail);
        let needed = if line_w == 0.0 { cw } else { line_w + gap + cw };
        if needed > avail && line_w > 0.0 {
            rows.push(Vec::new());
            line_w = cw;
        } else {
            line_w = needed;
        }
        if let Some(last) = rows.last_mut() {
            last.push((idx, cw));
        }
    }

    let total_h = rows.len() as f32 * h + (rows.len().saturating_sub(1)) as f32 * gap;
    let (block, _) = ui.allocate_exact_size(vec2(avail, total_h), Sense::hover());

    let mut clicked: Option<u8> = None;
    for (r, items) in rows.iter().enumerate() {
        let row_w: f32 = items.iter().map(|(_, cw)| *cw).sum::<f32>()
            + (items.len().saturating_sub(1)) as f32 * gap;
        let mut x = block.center().x - row_w * 0.5;
        let y = block.top() + r as f32 * (h + gap);
        for (idx, cw) in items {
            let (glyph, label, code) = chips[*idx];
            let rect = Rect::from_min_size(pos2(x, y), vec2(*cw, h));
            if chip_at(ui, rect, glyph, label, enabled, pal).clicked() {
                clicked = Some(code);
            }
            x += cw + gap;
        }
    }

    let Some(code) = clicked else {
        return;
    };
    let is_on = |id: TweakId| vc.states.active.get(&id).copied().unwrap_or(false);
    match code {
        0 => {
            let cur = is_on(TweakId::RemoveCopilot);
            vc.commands
                .push(PendingCommand::ToggleTweak(TweakId::RemoveCopilot, !cur));
        }
        1 => {
            if is_on(TweakId::RemoveOneDrive) {
                vc.commands
                    .push(PendingCommand::ToggleTweak(TweakId::RemoveOneDrive, false));
            } else {
                vc.commands
                    .push(PendingCommand::RequestConfirmation(TweakId::RemoveOneDrive));
            }
        }
        2 => {
            let cur = is_on(TweakId::UpdatesSafePause);
            vc.commands
                .push(PendingCommand::ToggleTweak(TweakId::UpdatesSafePause, !cur));
        }
        3 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::CleanTempFiles)),
        4 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::CreateRestorePoint)),
        5 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::RestartExplorer)),
        _ => vc.commands.push(PendingCommand::RestoreAllBackups),
    }
}

fn render_preset_cards(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let presets = [
        PresetKind::EssentialSafe,
        PresetKind::LowEndPc,
        PresetKind::Gamer,
    ];
    let gap = 12.0;
    let avail = ui.available_width();
    let card_w = ((avail - gap * 2.0) / 3.0).max(120.0);
    let pad = 16.0;
    let inner_w = card_w - pad * 2.0;
    let painter = ui.painter().clone();

    let line_h = 20.0;
    let mut cards = Vec::new();
    let mut name_h: f32 = line_h;
    let mut max_desc_h: f32 = 0.0;
    for preset in presets {
        let count = preset.tweaks(vc.sys).len().to_string();
        let count_w = tag_width(&painter, &count);
        let name = painter.layout(
            s.preset_name(preset).to_owned(),
            semibold(14.5),
            pal.text,
            (inner_w - count_w - 8.0).max(1.0),
        );
        name_h = name_h.max(name.size().y);
        let desc = painter.layout(
            s.preset_desc(preset).to_owned(),
            FontId::proportional(12.5),
            pal.text_secondary,
            inner_w,
        );
        max_desc_h = max_desc_h.max(desc.size().y);
        cards.push((count, count_w, name, desc));
    }
    let card_h = pad + name_h + 8.0 + max_desc_h + 16.0 + 32.0 + pad;
    let (block, _) = ui.allocate_exact_size(vec2(avail, card_h), Sense::hover());

    for (idx, (preset, (count, count_w, name, desc))) in presets.iter().zip(cards).enumerate() {
        let rect = Rect::from_min_size(
            pos2(block.left() + idx as f32 * (card_w + gap), block.top()),
            vec2(card_w, card_h),
        );
        paint_glass(&painter, rect, 16, pal.card, pal.card_border, pal);

        let first_line_h = name
            .rows
            .first()
            .map_or(line_h, |row| row.height());
        painter.galley(
            pos2(rect.left() + pad, rect.top() + pad),
            name,
            pal.text,
        );
        paint_tag(
            &painter,
            pos2(rect.right() - pad - count_w, rect.top() + pad + first_line_h * 0.5),
            &count,
            pal.text_secondary,
        );
        painter.galley(
            pos2(rect.left() + pad, rect.top() + pad + name_h + 8.0),
            desc,
            pal.text_secondary,
        );

        let btn_rect = Rect::from_min_size(
            pos2(rect.left() + pad, rect.bottom() - pad - 32.0),
            vec2(inner_w, 32.0),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(btn_rect)
                .layout(egui::Layout::left_to_right(Align::Center)),
        );
        let style = if idx == 0 {
            ButtonStyle::Primary
        } else {
            ButtonStyle::Secondary
        };
        if button(&mut child, s.btn_apply(), style, !vc.busy, pal).clicked() {
            vc.commands.push(PendingCommand::ApplyPreset(*preset));
        }
    }
}

fn render_stats_strip(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let active_count = vc.states.active.values().filter(|&&v| v).count();
    let total_count = TweakId::all().len();
    let stats = [
        (
            s.status_active_tweaks(),
            format!("{} / {}", active_count, total_count),
        ),
        (s.status_backups(), vc.backup.count().to_string()),
        (
            s.status_memory(),
            format!(
                "{}%  ·  {:.1} GB",
                vc.sys.used_ram_percent, vc.sys.total_ram_gb
            ),
        ),
    ];

    let avail = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(avail, 68.0), Sense::hover());
    let painter = ui.painter();
    paint_glass(painter, rect, 16, pal.card, pal.card_border, pal);
    let col_w = rect.width() / 3.0;
    for (idx, (label, value)) in stats.iter().enumerate() {
        let left = rect.left() + idx as f32 * col_w;
        if idx > 0 {
            painter.vline(
                left,
                (rect.top() + 16.0)..=(rect.bottom() - 16.0),
                Stroke::new(1.0_f32, pal.divider),
            );
        }
        painter.text(
            pos2(left + 18.0, rect.top() + 22.0),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(12.0),
            pal.text_muted,
        );
        painter.text(
            pos2(left + 18.0, rect.top() + 45.0),
            Align2::LEFT_CENTER,
            value,
            semibold(17.0),
            pal.text,
        );
    }
}

fn render_category_tweaks(ui: &mut Ui, cat: Category, vc: &mut ViewContext<'_>) {
    page_title(ui, vc.strings.category_name(cat), vc.pal);
    let pal = vc.pal;
    let ids = TweakId::by_category(cat);
    group(ui, pal, |ui| {
        for (i, id) in ids.iter().enumerate() {
            render_tweak_row(ui, i == 0, *id, vc);
        }
    });
}

fn render_debloat_ui(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    render_category_tweaks(ui, Category::DebloatUi, vc);
    ui.add_space(16.0);

    let s = vc.strings;
    let pal = vc.pal;
    let count = vc.states.bloat_apps.len();
    let found = s.bloat_found_label(count);
    let bloat_desc = if count > 0 {
        format!(
            "{}\n{}",
            s.action_desc(ActionId::RemoveBloatwareAppx),
            vc.states.bloat_apps.join(", ")
        )
    } else {
        s.action_desc(ActionId::RemoveBloatwareAppx).to_string()
    };
    let tag_color = if count > 0 { pal.warn } else { pal.success };
    let run_w = button_width(ui, s.btn_run());
    group(ui, pal, |ui| {
        let tags = [(found.as_str(), tag_color)];
        row(
            ui,
            true,
            RowSpec {
                title: s.action_title(ActionId::RemoveBloatwareAppx),
                desc: &bloat_desc,
                tags: &tags,
                dim: false,
                controls_w: run_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_run(), ButtonStyle::Primary, !vc.busy && count > 0, pal)
                    .clicked()
                {
                    vc.commands
                        .push(PendingCommand::RunAction(ActionId::RemoveBloatwareAppx));
                }
            },
        );
        render_action_row(ui, false, ActionId::RestartExplorer, false, vc);
    });
}

fn render_maintenance(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    page_title(ui, vc.strings.category_name(Category::Maintenance), vc.pal);
    let pal = vc.pal;
    let actions = [
        (ActionId::CreateRestorePoint, true),
        (ActionId::CleanTempFiles, false),
        (ActionId::CleanUpdateCache, false),
        (ActionId::EmptyRecycleBin, false),
        (ActionId::CleanupWinSxs, false),
    ];
    group(ui, pal, |ui| {
        for (i, (action, primary)) in actions.iter().enumerate() {
            render_action_row(ui, i == 0, *action, *primary, vc);
        }
    });
}

fn render_network(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    page_title(ui, vc.strings.category_name(Category::Network), vc.pal);
    let s = vc.strings;
    let pal = vc.pal;

    let dns_desc = format!("{}: {}", s.status_dns(), vc.states.current_dns);
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title: s.dns_heading(),
                desc: &dns_desc,
                tags: &[],
                dim: false,
                controls_w: 0.0,
            },
            pal,
            |_| {},
        );
        let options = [
            (ActionId::SetDnsCloudflare, icon::GLOBE),
            (ActionId::SetDnsGoogle, icon::GLOBE),
            (ActionId::SetDnsQuad9, icon::SHIELD),
            (ActionId::SetDnsDhcp, icon::SYNC),
            (ActionId::RestoreDnsOriginal, icon::UNDO),
        ];
        let has_dns_backup = vc
            .backup
            .has_backup(crate::tweaks::network::DNS_BACKUP_KEY);
        let avail = ui.available_width() - 36.0;
        let gap = 8.0;
        let widths: Vec<f32> = options
            .iter()
            .map(|(a, _)| chip_width(ui, s.action_title(*a)))
            .collect();
        let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
        let mut line_w = 0.0;
        for (i, cw) in widths.iter().enumerate() {
            let needed = if line_w == 0.0 { *cw } else { line_w + gap + cw };
            if needed > avail && line_w > 0.0 {
                lines.push(Vec::new());
                line_w = *cw;
            } else {
                line_w = needed;
            }
            if let Some(last) = lines.last_mut() {
                last.push(i);
            }
        }
        let h = 34.0;
        let block_h = lines.len() as f32 * h + (lines.len() - 1) as f32 * gap + 16.0;
        let (block, _) = ui.allocate_exact_size(vec2(ui.available_width(), block_h), Sense::hover());
        for (li, items) in lines.iter().enumerate() {
            let mut x = block.left() + 18.0;
            let y = block.top() + li as f32 * (h + gap);
            for i in items {
                let (action, glyph) = options[*i];
                let rect = Rect::from_min_size(pos2(x, y), vec2(widths[*i], h));
                let enabled = !vc.busy
                    && (action != ActionId::RestoreDnsOriginal || has_dns_backup);
                if chip_at(ui, rect, glyph, s.action_title(action), enabled, pal).clicked() {
                    vc.commands.push(PendingCommand::RunAction(action));
                }
                x += widths[*i] + gap;
            }
        }
    });

    ui.add_space(16.0);
    let ids = TweakId::by_category(Category::Network);
    group(ui, pal, |ui| {
        let mut first = true;
        for id in ids.iter() {
            render_tweak_row(ui, first, *id, vc);
            first = false;
        }
        render_action_row(ui, first, ActionId::FlushDns, false, vc);
        render_action_row(ui, false, ActionId::ResetNetworkStack, false, vc);
    });
}

fn render_search_results(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.search_results_title(), pal);

    let tweaks: Vec<TweakId> = TweakId::all()
        .iter()
        .copied()
        .filter(|&id| {
            s.tweak_title(id).to_lowercase().contains(query)
                || s.tweak_desc(id).to_lowercase().contains(query)
        })
        .collect();

    let actions: Vec<ActionId> = [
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
        ActionId::RestoreDnsOriginal,
    ]
    .into_iter()
    .filter(|&a| {
        s.action_title(a).to_lowercase().contains(query)
            || s.action_desc(a).to_lowercase().contains(query)
    })
    .collect();

    let apps: Vec<InstalledApp> = vc
        .apps
        .iter()
        .filter(|a| {
            a.name.to_lowercase().contains(query) || a.publisher.to_lowercase().contains(query)
        })
        .cloned()
        .collect();

    if tweaks.is_empty() && actions.is_empty() && apps.is_empty() {
        ui.add_space(40.0);
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon::SEARCH,
            icon_font(24.0),
            pal.text_muted,
        );
        ui.add_space(10.0);
        centered_text(
            ui,
            if vc.apps_loaded {
                s.search_no_results()
            } else {
                s.apps_loading()
            },
            FontId::proportional(14.0),
            pal.text_secondary,
            w,
        );
        return;
    }

    let has_options = !tweaks.is_empty() || !actions.is_empty();
    if has_options {
        group(ui, pal, |ui| {
            let mut first = true;
            for id in tweaks {
                render_tweak_row(ui, first, id, vc);
                first = false;
            }
            for action in actions {
                render_action_row(ui, first, action, false, vc);
                first = false;
            }
        });
    }

    if !apps.is_empty() {
        if has_options {
            ui.add_space(18.0);
        }
        section_label(ui, s.category_name(Category::Apps), pal);
        group(ui, pal, |ui| {
            for (i, app) in apps.iter().enumerate() {
                render_app_row(ui, i == 0, app, vc);
            }
        });
    }
}

fn format_size(kb: u64) -> String {
    let mb = kb as f64 / 1024.0;
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{:.0} MB", mb)
    } else {
        format!("{} KB", kb)
    }
}

fn render_app_row(ui: &mut Ui, first: bool, app: &InstalledApp, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let mut desc = app.publisher.clone();
    if app.size_kb > 0 {
        if !desc.is_empty() {
            desc.push_str(" · ");
        }
        desc.push_str(&format_size(app.size_kb));
    }
    let mut tags: Vec<(&str, Color32)> = Vec::new();
    if app.bloat {
        tags.push((s.tag_bloat(), pal.warn));
    }
    if !app.can_uninstall() {
        tags.push((s.tag_protected(), pal.text_muted));
    }
    let controls_w = if app.can_uninstall() {
        button_width(ui, s.btn_uninstall())
    } else {
        0.0
    };
    let ppp = ui.pixels_per_point();
    let lead = match vc.app_icons.get(&app.id) {
        Some(Some(texture)) => RowLead::Texture(texture.id(), texture.size_vec2() / ppp),
        Some(None) => RowLead::Glyph(icon::PACKAGE),
        None => RowLead::Blank,
    };
    row_with_lead(
        ui,
        first,
        lead,
        RowSpec {
            title: &app.name,
            desc: &desc,
            tags: &tags,
            dim: false,
            controls_w,
        },
        pal,
        |ui| {
            if app.can_uninstall()
                && button(ui, s.btn_uninstall(), ButtonStyle::Secondary, !vc.busy, pal).clicked()
            {
                vc.commands
                    .push(PendingCommand::RequestUninstall(app.clone()));
            }
        },
    );
}

fn render_apps(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.category_name(Category::Apps), pal);

    let refresh_w = button_width(ui, s.btn_rescan());
    let count_label = s.apps_count(vc.apps.len());
    let (title, desc) = if vc.apps_loaded {
        (count_label.as_str(), s.apps_hint())
    } else {
        (s.apps_loading(), "")
    };
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title,
                desc,
                tags: &[],
                dim: false,
                controls_w: refresh_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_rescan(), ButtonStyle::Secondary, !vc.busy, pal).clicked() {
                    vc.commands.push(PendingCommand::ScanApps);
                }
            },
        );
    });

    if vc.apps.is_empty() {
        return;
    }
    ui.add_space(16.0);
    let apps = vc.apps;
    group(ui, pal, |ui| {
        for (i, app) in apps.iter().enumerate() {
            render_app_row(ui, i == 0, app, vc);
        }
    });
}

fn render_settings(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.settings_title(), pal);

    section_label(ui, s.appearance_heading(), pal);
    let modes = [ThemeMode::Auto, ThemeMode::Dark, ThemeMode::Light];
    let mode_labels: Vec<&str> = modes.iter().map(|m| s.theme_label(*m)).collect();
    let mode_sel = modes.iter().position(|m| *m == vc.theme_mode).unwrap_or(0);
    let seg_w: f32 = mode_labels
        .iter()
        .map(|l| {
            ui.painter()
                .layout_no_wrap((*l).to_owned(), FontId::proportional(13.0), Color32::WHITE)
                .size()
                .x
                + 28.0
        })
        .sum::<f32>()
        + 6.0;
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title: s.theme_heading(),
                desc: "",
                tags: &[],
                dim: false,
                controls_w: seg_w,
            },
            pal,
            |ui| {
                if let Some(idx) = segmented(ui, &mode_labels, mode_sel, pal) {
                    vc.ui_actions.push(UiAction::SetTheme(modes[idx]));
                }
            },
        );
        row(
            ui,
            false,
            RowSpec {
                title: s.language_heading(),
                desc: "",
                tags: &[],
                dim: false,
                controls_w: 190.0,
            },
            pal,
            |ui| {
                let mut chosen = vc.language;
                let combo = egui::ComboBox::from_id_salt("language_combo")
                    .width(170.0)
                    .height(320.0)
                    .selected_text(RichText::new(vc.language.native_name()).size(13.0))
                    .show_ui(ui, |ui| {
                        for lang in Language::all() {
                            ui.selectable_value(
                                &mut chosen,
                                *lang,
                                RichText::new(lang.native_name()).size(13.0),
                            );
                        }
                    });
                if combo.response.hovered()
                    || combo.response.has_focus()
                    || combo.response.clicked()
                {
                    vc.ui_actions.push(UiAction::PrepareCjkFont);
                }
                if chosen != vc.language {
                    vc.ui_actions.push(UiAction::SetLanguage(chosen));
                }
            },
        );
    });

    ui.add_space(18.0);
    section_label(ui, s.profile_heading(), pal);
    let profile_w = button_width(ui, s.btn_export()) + 8.0 + button_width(ui, s.btn_import());
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title: s.profile_row_title(),
                desc: s.profile_row_desc(),
                tags: &[],
                dim: false,
                controls_w: profile_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_import(), ButtonStyle::Secondary, !vc.busy, pal).clicked() {
                    vc.ui_actions.push(UiAction::ImportProfile);
                }
                if button(ui, s.btn_export(), ButtonStyle::Secondary, !vc.busy, pal).clicked() {
                    vc.ui_actions.push(UiAction::ExportProfile);
                }
            },
        );
    });

    ui.add_space(18.0);
    section_label(ui, s.backup_heading(), pal);
    let backups = vc.backup.count();
    let count_text = backups.to_string();
    let restore_w = button_width(ui, s.btn_revert_all());
    group(ui, pal, |ui| {
        let tags = [(count_text.as_str(), pal.text_secondary)];
        row(
            ui,
            true,
            RowSpec {
                title: s.status_backups(),
                desc: s.backup_row_desc(),
                tags: &tags,
                dim: false,
                controls_w: restore_w,
            },
            pal,
            |ui| {
                if button(
                    ui,
                    s.btn_revert_all(),
                    ButtonStyle::Secondary,
                    !vc.busy && backups > 0,
                    pal,
                )
                .clicked()
                {
                    vc.commands.push(PendingCommand::RestoreAllBackups);
                }
            },
        );
    });

    ui.add_space(18.0);
    section_label(ui, s.shortcuts_heading(), pal);
    let shortcuts = [
        ("Ctrl+F", s.shortcut_search()),
        ("Ctrl+R / F5", s.shortcut_rescan()),
        ("Ctrl+Z", s.shortcut_undo()),
        ("Ctrl+T", s.shortcut_theme()),
        ("Ctrl+1 ... 9", s.shortcut_tabs()),
        ("Ctrl+,", s.shortcut_settings()),
        ("Esc", s.shortcut_escape()),
    ];
    group(ui, pal, |ui| {
        for (i, (keys, label)) in shortcuts.iter().enumerate() {
            keycap_row(ui, i == 0, keys, label, pal);
        }
    });
}

fn render_tweak_row(ui: &mut Ui, first: bool, id: TweakId, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let is_on = vc.states.active.get(&id).copied().unwrap_or(false);
    let win11_locked = id.requires_win11() && !vc.sys.is_windows_11;
    let can_interact = !vc.busy && !win11_locked;
    let has_bk = vc.backup.has_backup(id.key());

    let mut tags: Vec<(&str, Color32)> = Vec::new();
    if id.risk() == RiskLevel::Advanced {
        tags.push((s.risk_label(RiskLevel::Advanced), pal.warn));
    }
    if win11_locked {
        tags.push((s.win11_only_note(), pal.text_muted));
    }
    let controls_w = 40.0 + if has_bk { 40.0 } else { 0.0 };

    row(
        ui,
        first,
        RowSpec {
            title: s.tweak_title(id),
            desc: s.tweak_desc(id),
            tags: &tags,
            dim: win11_locked,
            controls_w,
        },
        pal,
        |ui| {
            if toggle(ui, is_on, can_interact, pal).clicked() {
                let target = !is_on;
                if target && id.requires_confirmation() {
                    vc.commands.push(PendingCommand::RequestConfirmation(id));
                } else {
                    vc.commands.push(PendingCommand::ToggleTweak(id, target));
                }
            }
            if has_bk {
                if icon_button(ui, icon::UNDO, !vc.busy, pal)
                    .on_hover_text(s.btn_revert())
                    .clicked()
                {
                    vc.commands.push(PendingCommand::RevertSingleBackup(id));
                }
            }
        },
    );
}

fn render_action_row(
    ui: &mut Ui,
    first: bool,
    action: ActionId,
    primary: bool,
    vc: &mut ViewContext<'_>,
) {
    let s = vc.strings;
    let pal = vc.pal;
    let controls_w = button_width(ui, s.btn_run());
    row(
        ui,
        first,
        RowSpec {
            title: s.action_title(action),
            desc: s.action_desc(action),
            tags: &[],
            dim: false,
            controls_w,
        },
        pal,
        |ui| {
            let style = if primary {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            };
            let enabled = !vc.busy
                && (action != ActionId::RestoreDnsOriginal
                    || vc.backup.has_backup(crate::tweaks::network::DNS_BACKUP_KEY));
            if button(ui, s.btn_run(), style, enabled, pal).clicked() {
                vc.commands.push(PendingCommand::RunAction(action));
            }
        },
    );
}

pub fn render_toast(ctx: &egui::Context, toast: &ToastMessage, pal: &GlassPalette) {
    let (glyph, glyph_color) = if toast.is_error {
        (icon::WARNING, pal.danger)
    } else {
        (icon::CHECK, pal.success)
    };

    egui::Area::new(egui::Id::new("toast_overlay"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -28.0))
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            let max_text_w = (ctx.screen_rect().width() - 160.0).clamp(200.0, 520.0);
            let galley = ui.painter().layout(
                toast.text.clone(),
                FontId::proportional(13.0),
                pal.text,
                max_text_w,
            );
            let size = vec2(galley.size().x + 16.0 + 16.0 + 10.0 + 18.0, galley.size().y.max(18.0) + 22.0);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let radius = (rect.height() * 0.5).min(22.0) as u8;
            paint_floating_glass(ui.painter(), rect, radius, pal);
            ui.painter().text(
                pos2(rect.left() + 18.0 + 8.0, rect.center().y),
                Align2::CENTER_CENTER,
                glyph,
                icon_font(14.0),
                glyph_color,
            );
            ui.painter().galley(
                pos2(rect.left() + 18.0 + 16.0 + 10.0, rect.center().y - galley.size().y * 0.5),
                galley,
                pal.text,
            );
        });
}

pub fn tweak_confirm_text(tweak: TweakId, strings: &Strings) -> (&'static str, &'static str) {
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
    (title, body)
}

pub fn uninstall_confirm_body(app: &InstalledApp, strings: &Strings) -> String {
    let base = if matches!(app.remover, Remover::Edge { .. }) {
        strings.uninstall_edge_body()
    } else if app.is_store() {
        strings.uninstall_store_body()
    } else {
        strings.uninstall_desktop_body()
    };
    if app.caution {
        format!("{}\n\n{}", base, strings.uninstall_caution())
    } else {
        base.to_string()
    }
}

pub fn render_confirm_modal(
    ctx: &egui::Context,
    title: &str,
    body: &str,
    confirm_label: &str,
    strings: &Strings,
    pal: &GlassPalette,
) -> Option<bool> {
    let mut decision: Option<bool> = None;

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click());
            ui.painter()
                .rect_filled(screen, egui::CornerRadius::ZERO, pal.overlay);
            if resp.clicked() {
                decision = Some(false);
            }
        });

    egui::Area::new(egui::Id::new("confirm_modal_card"))
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let width = (screen.width() - 80.0).clamp(300.0, 460.0);
            let pad = 24.0;
            let inner_w = width - pad * 2.0;
            let painter = ui.painter().clone();
            let title_g = painter.layout(
                title.to_owned(),
                semibold(17.0),
                pal.text,
                inner_w - 30.0,
            );
            let body_g = painter.layout(
                body.to_owned(),
                FontId::proportional(13.5),
                pal.text_secondary,
                inner_w,
            );
            let height = pad + title_g.size().y.max(22.0) + 12.0 + body_g.size().y + 24.0 + 32.0 + pad;
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            paint_floating_glass(&painter, rect, 18, pal);

            let title_top = rect.top() + pad;
            painter.text(
                pos2(rect.left() + pad + 9.0, title_top + 11.0),
                Align2::CENTER_CENTER,
                icon::WARNING,
                icon_font(17.0),
                pal.warn,
            );
            let title_h = title_g.size().y;
            painter.galley(
                pos2(rect.left() + pad + 30.0, title_top + (22.0 - title_h).max(0.0) * 0.5),
                title_g,
                pal.text,
            );
            let body_top = title_top + title_h.max(22.0) + 12.0;
            painter.galley(pos2(rect.left() + pad, body_top), body_g, pal.text_secondary);

            let btn_rect = Rect::from_min_max(
                pos2(rect.left() + pad, rect.bottom() - pad - 32.0),
                pos2(rect.right() - pad, rect.bottom() - pad),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(btn_rect)
                    .layout(egui::Layout::right_to_left(Align::Center)),
            );
            child.spacing_mut().item_spacing.x = 8.0;
            if button(&mut child, confirm_label, ButtonStyle::Primary, true, pal).clicked() {
                decision = Some(true);
            }
            if button(&mut child, strings.btn_cancel(), ButtonStyle::Secondary, true, pal).clicked()
            {
                decision = Some(false);
            }
        });

    decision
}
