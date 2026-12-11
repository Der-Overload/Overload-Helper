use crate::app::{DriverPage, PendingCommand, ToastMessage, UiAction};
use crate::backup::BackupStore;
use crate::config::{AppsSection, FactoryRemoval, ThemeMode};
use crate::i18n::{Language, Strings};
use crate::system::info::SystemInfo;
use crate::tweaks::apps::{InstalledApp, Remover};
use crate::tweaks::debloat::{factory_store_page, AppxRemovalRequest, AppxScope};
use crate::tweaks::drivers::{nvidia_installed_version, Device, DriverOffer, DriverSource, TaskKey, TaskState};
use crate::tweaks::runtimes::{ComponentId, ComponentState, ComponentStatus};
use crate::tweaks::startup::{StartupItem, StartupStatus};
use crate::tweaks::{ActionId, Category, PresetKind, RiskLevel, TweakId, TweakStates, TweakStatus};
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
use std::collections::{BTreeMap, HashMap, HashSet};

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
    pub apps_section: AppsSection,
    pub startup_items: Option<&'a Result<Vec<StartupItem>, String>>,
    pub factory_selection: &'a HashSet<String>,
    pub factory_all_users: bool,
    pub factory_deprovision: bool,
    pub factory_removals: &'a BTreeMap<String, FactoryRemoval>,
    pub app_icons: &'a HashMap<String, Option<TextureHandle>>,
    pub drivers: &'a DriverPage,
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
    let search_app_section = search_is_section_local(active_category, settings_open, vc.apps_section);
    if !query.is_empty() && !search_app_section {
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
        Category::Apps => render_apps(ui, &query, vc),
        Category::Drivers => render_drivers(ui, vc),
        Category::Defender => render_defender(ui, vc),
        cat => render_category_tweaks(ui, cat, vc),
    }
}

pub fn search_is_section_local(
    active_category: Category,
    settings_open: bool,
    apps_section: AppsSection,
) -> bool {
    !settings_open && active_category == Category::Apps && apps_section != AppsSection::Installed
}

fn fold_char(c: char) -> [char; 2] {
    let folded = match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'ç' => 'c',
        'ñ' => 'n',
        '\u{0451}' => '\u{0435}',
        'ß' => return ['s', 's'],
        '\u{0300}'..='\u{036F}' => return ['\0', '\0'],
        other => other,
    };
    [folded, '\0']
}

fn folded(text: &str) -> impl Iterator<Item = char> + Clone + '_ {
    text.chars()
        .flat_map(char::to_lowercase)
        .flat_map(fold_char)
        .filter(|c| *c != '\0')
}

fn folded_contains(text: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let mut hay = folded(text);
    loop {
        let mut candidate = hay.clone();
        if needle.chars().all(|n| candidate.next() == Some(n)) {
            return true;
        }
        if hay.next().is_none() {
            return false;
        }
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
    let tweak_chips = [
        (TweakId::RemoveCopilot, icon::ROBOT),
        (TweakId::RemoveOneDrive, icon::CLOUD),
        (TweakId::UpdatesSafePause, icon::PAUSE),
    ];

    let mut chips: Vec<(&str, &str, u8, bool)> = Vec::new();
    for (code, (id, glyph)) in tweak_chips.iter().enumerate() {
        let status = vc.states.status(*id);
        if status.applied() {
            chips.push((icon::CHECK, s.tweak_title(*id), code as u8, false));
        } else {
            chips.push((*glyph, s.tweak_title(*id), code as u8, enabled && status.available()));
        }
    }
    chips.extend([
        (icon::BROOM, s.action_title(ActionId::CleanTempFiles), 3, enabled),
        (icon::HISTORY, s.action_title(ActionId::CreateRestorePoint), 4, enabled),
        (icon::FOLDER, s.action_title(ActionId::RestartExplorer), 5, enabled),
    ]);
    if vc.backup.count() > 0 {
        chips.push((icon::UNDO, s.btn_revert_all(), 6, enabled));
    }

    let avail = ui.available_width();
    let gap = 8.0;
    let h = 34.0;
    let mut rows: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
    let mut line_w = 0.0;
    for (idx, (_, label, _, _)) in chips.iter().enumerate() {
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
            let (glyph, label, code, chip_enabled) = chips[*idx];
            let rect = Rect::from_min_size(pos2(x, y), vec2(*cw, h));
            if chip_at(ui, rect, glyph, label, chip_enabled, pal).clicked() {
                clicked = Some(code);
            }
            x += cw + gap;
        }
    }

    let Some(code) = clicked else {
        return;
    };
    if let Some((id, _)) = tweak_chips.get(code as usize) {
        if id.requires_confirmation() {
            vc.commands.push(PendingCommand::RequestConfirmation(*id));
        } else {
            vc.commands.push(PendingCommand::ToggleTweak(*id, true));
        }
        return;
    }
    match code {
        3 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::CleanTempFiles)),
        4 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::CreateRestorePoint)),
        5 => vc
            .commands
            .push(PendingCommand::RunAction(ActionId::RestartExplorer)),
        _ => vc.commands.push(PendingCommand::RequestRestoreAll),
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
    let count = vc.states.bloat_apps.iter().filter(|app| !app.protected).count();
    let found = s.bloat_found_label(count);
    let run_w = button_width(ui, s.btn_show());
    group(ui, pal, |ui| {
        let tags = [(found.as_str(), pal.text_muted)];
        let tags = if count > 0 { tags.as_slice() } else { &[] };
        row(
            ui,
            true,
            RowSpec {
                title: s.apps_factory_tab(),
                desc: s.factory_hint(),
                tags,
                info: &s.action_info(ActionId::RemoveBloatwareAppx),
                dim: false,
                controls_w: run_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_show(), ButtonStyle::Secondary, !vc.busy, pal)
                    .clicked()
                {
                    vc.commands
                        .push(PendingCommand::ConfirmBloatRemoval);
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
                info: &s.dns_info(),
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

fn render_defender(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.category_name(Category::Defender), pal);
    if vc.sys.tamper_protection_on {
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(12),
            pal.warn.gamma_multiply(0.12),
        );
        ui.painter().text(
            pos2(rect.left() + 24.0, rect.center().y),
            Align2::CENTER_CENTER,
            icon::WARNING,
            icon_font(14.0),
            pal.warn,
        );
        ui.painter().text(
            pos2(rect.left() + 42.0, rect.center().y),
            Align2::LEFT_CENTER,
            s.defender_tamper_warning(),
            FontId::proportional(13.0),
            pal.warn,
        );
        ui.add_space(18.0);
    }
    let defender_ids = [
        TweakId::DisableDefenderRealtime,
        TweakId::DisableDefenderServices,
        TweakId::DisableDefenderTasks,
    ];
    group(ui, pal, |ui| {
        let mut first = true;
        for id in defender_ids.iter() {
            render_tweak_row(ui, first, *id, vc);
            first = false;
        }
    });

    ui.add_space(16.0);
    section_label(ui, s.smartscreen_heading(), pal);
    group(ui, pal, |ui| {
        render_tweak_row(ui, true, TweakId::DisableSmartScreen, vc);
    });
}

fn render_search_results(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.search_results_title(), pal);
    let needle: String = folded(query).collect();
    let found = |texts: &[&str]| texts.iter().any(|text| folded_contains(text, &needle));

    let tweaks: Vec<TweakId> = TweakId::all()
        .iter()
        .copied()
        .filter(|&id| found(&[s.tweak_title(id), s.tweak_desc(id)]))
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
    .filter(|&a| found(&[s.action_title(a), s.action_desc(a)]))
    .collect();

    let components: Vec<ComponentId> = if crate::tweaks::runtimes::supported() {
        ComponentId::ALL
            .into_iter()
            .filter(|&id| found(&[s.component_name(id), s.component_desc(id)]))
            .collect()
    } else {
        Vec::new()
    };

    let show_theme = found(&[
        s.appearance_heading(),
        s.theme_heading(),
        s.theme_label(ThemeMode::Auto),
        s.theme_label(ThemeMode::Dark),
        s.theme_label(ThemeMode::Light),
    ]);
    let show_language = found(&[s.language_heading()])
        || Language::all().iter().any(|lang| found(&[lang.native_name()]));
    let show_profile = found(&[
        s.profile_heading(),
        s.profile_row_title(),
        s.profile_row_desc(),
        s.btn_import(),
        s.btn_export(),
    ]);
    let show_backups = found(&[
        s.backup_heading(),
        s.status_backups(),
        s.backup_row_desc(),
        s.btn_revert_all(),
    ]);
    let has_settings = show_theme || show_language || show_profile || show_backups;

    let all_apps = vc.apps;
    let apps: Vec<&InstalledApp> = all_apps
        .iter()
        .filter(|a| found(&[a.name.as_str(), a.publisher.as_str()]))
        .collect();

    if tweaks.is_empty()
        && actions.is_empty()
        && components.is_empty()
        && !has_settings
        && apps.is_empty()
    {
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
    let mut has_sections = has_options;

    if !components.is_empty() {
        if has_sections {
            ui.add_space(18.0);
        }
        has_sections = true;
        section_label(ui, s.components_heading(), pal);
        let page = vc.drivers;
        group(ui, pal, |ui| {
            for (i, id) in components.iter().enumerate() {
                match page.components.iter().find(|status| status.id == *id) {
                    Some(status) => render_component_row(ui, i == 0, status, vc),
                    None => {
                        let show_w = button_width(ui, s.btn_show());
                        row(
                            ui,
                            i == 0,
                            RowSpec {
                                title: s.component_name(*id),
                                desc: s.component_desc(*id),
                                tags: &[],
                                info: &s.component_info(*id),
                                dim: false,
                                controls_w: show_w,
                            },
                            pal,
                            |ui| {
                                if button(ui, s.btn_show(), ButtonStyle::Secondary, true, pal).clicked() {
                                    vc.ui_actions.push(UiAction::OpenCategory(Category::Drivers));
                                }
                            },
                        );
                    }
                }
            }
        });
    }

    if has_settings {
        if has_sections {
            ui.add_space(18.0);
        }
        has_sections = true;
        section_label(ui, s.settings_title(), pal);
        group(ui, pal, |ui| {
            let mut first = true;
            if show_theme {
                render_theme_row(ui, first, vc);
                first = false;
            }
            if show_language {
                render_language_row(ui, first, vc);
                first = false;
            }
            if show_profile {
                render_profile_row(ui, first, vc);
                first = false;
            }
            if show_backups {
                render_backup_row(ui, first, vc);
            }
        });
    }

    if !apps.is_empty() {
        if has_sections {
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
            info: &[],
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

fn render_apps(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.category_name(Category::Apps), pal);

    let sections = [AppsSection::Installed, AppsSection::Startup, AppsSection::Factory];
    let labels = [s.apps_installed_tab(), s.apps_startup_tab(), s.apps_factory_tab()];
    let selected = sections.iter().position(|&tab| tab == vc.apps_section).unwrap_or(0);
    if let Some(index) = segmented(ui, &labels, selected, pal) {
        vc.ui_actions.push(UiAction::SelectAppsSection(sections[index]));
    }
    ui.add_space(16.0);
    match vc.apps_section {
        AppsSection::Installed => render_installed_apps(ui, vc),
        AppsSection::Startup => render_startup_apps(ui, query, vc),
        AppsSection::Factory => render_factory_apps(ui, query, vc),
    }
}

fn render_installed_apps(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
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
                info: &[],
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

fn render_startup_apps(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let (title, desc) = match vc.startup_items {
        Some(Ok(items)) if items.is_empty() => (s.startup_empty(), s.startup_hint().to_string()),
        Some(Ok(_)) => (s.apps_startup_tab(), s.startup_hint().to_string()),
        Some(Err(error)) => (s.startup_scan_failed(), short_error(error)),
        None => (s.apps_loading(), String::new()),
    };
    group(ui, pal, |ui| {
        row(ui, true, RowSpec {
            title, desc: &desc, tags: &[], info: &[], dim: false,
            controls_w: button_width(ui, s.btn_rescan()),
        }, pal, |ui| {
            if button(ui, s.btn_rescan(), ButtonStyle::Secondary, !vc.busy, pal).clicked() {
                vc.commands.push(PendingCommand::ScanStartup);
            }
        });
    });
    let Some(Ok(items)) = vc.startup_items else { return };
    let needle: String = folded(query).collect();
    let items = items.iter().filter(|item| {
        query.is_empty() || folded_contains(&item.name, &needle) || folded_contains(&item.command, &needle)
    });
    ui.add_space(16.0);
    group(ui, pal, |ui| {
        for (index, item) in items.enumerate() {
            let origin = s.startup_location(item.location.is_machine_wide(), item.location.is_folder());
            let desc = format!("{origin} · {}", item.command);
            let tag = if item.has_backup_conflict {
                Some((s.startup_conflict(), pal.warn))
            } else if item.status == StartupStatus::DisabledByWindows {
                Some((s.startup_windows_disabled(), pal.text_muted))
            } else {
                None
            };
            let lead = vc.app_icons.get(&item.id).and_then(Option::as_ref)
                .map_or(RowLead::Glyph(icon::SPEED), |texture| {
                    RowLead::Texture(texture.id(), texture.size_vec2() / ui.pixels_per_point())
                });
            ui.push_id(&item.id, |ui| {
                row_with_lead(ui, index == 0, lead, RowSpec {
                    title: &item.name,
                    desc: &desc,
                    tags: tag.as_slice(),
                    info: &[],
                    dim: false,
                    controls_w: 44.0,
                }, pal, |ui| {
                    let can_toggle = !vc.busy && item.status.can_toggle();
                    if toggle(ui, item.status.is_enabled(), can_toggle, pal).clicked() {
                        vc.commands.push(PendingCommand::ToggleStartup(item.clone()));
                    }
                });
            });
        }
    });
}

fn render_factory_apps(ui: &mut Ui, query: &str, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let eligible = |app: &&crate::tweaks::debloat::AppxPackageState| {
        !app.protected
            && ((app.installed && (vc.factory_all_users || app.installed_for_current_user))
                || (app.provisioned && vc.factory_deprovision))
    };
    let selection: Vec<_> = vc.states.bloat_apps.iter()
        .filter(eligible)
        .filter(|app| vc.factory_selection.contains(&app.package_id))
        .map(|app| app.package_id.clone())
        .collect();
    let label = s.factory_remove_selected(selection.len());
    let desc = if let Some(error) = &vc.states.bloat_scan_error {
        short_error(error)
    } else {
        s.factory_hint().to_string()
    };
    group(ui, pal, |ui| {
        row(ui, true, RowSpec {
            title: s.apps_factory_tab(), desc: &desc, tags: &[],
            info: &s.action_info(ActionId::RemoveBloatwareAppx), dim: false,
            controls_w: button_width(ui, &label),
        }, pal, |ui| {
            if button(ui, &label, ButtonStyle::Primary, !vc.busy && !selection.is_empty(), pal).clicked() {
                vc.commands.push(PendingCommand::ReviewAppxRemoval(AppxRemovalRequest {
                    package_ids: selection,
                    scope: if vc.factory_all_users { AppxScope::AllUsers } else { AppxScope::CurrentUser },
                    deprovision: vc.factory_deprovision,
                }));
            }
        });
        for (label, info, value, action) in [
            (s.bloat_scope_all(), s.factory_all_users_info(), vc.factory_all_users, UiAction::SetFactoryAllUsers(!vc.factory_all_users)),
            (s.bloat_scope_future(), s.factory_new_profiles_info(), vc.factory_deprovision, UiAction::SetFactoryDeprovision(!vc.factory_deprovision)),
        ] {
            row(ui, false, RowSpec {
                title: label, desc: "", tags: &[], info: &info, dim: false, controls_w: 44.0,
            }, pal, |ui| {
                if toggle(ui, value, !vc.busy, pal).clicked() {
                    vc.ui_actions.push(action);
                }
            });
        }
    });

    let needle: String = folded(query).collect();
    let matches = |texts: &[&str]| query.is_empty() || texts.iter().any(|text| folded_contains(text, &needle));
    let packages: Vec<_> = vc.states.bloat_apps.iter().filter(|app| {
        matches(&[&app.display_name, &app.package_id])
    }).collect();
    if !packages.is_empty() {
        ui.add_space(16.0);
        group(ui, pal, |ui| {
            for (index, app) in packages.iter().copied().enumerate() {
                let mut tags = Vec::with_capacity(4);
                if app.installed && !app.installed_for_current_user {
                    tags.push((s.factory_other_accounts(), pal.text_muted));
                }
                if app.provisioned {
                    tags.push((s.factory_provisioned(), pal.text_muted));
                }
                if app.protected {
                    tags.push((s.tag_protected(), pal.text_muted));
                }
                if vc.factory_removals.get(&app.package_id).is_some_and(|entry|
                    (entry.uninstalled_from_all_users && app.installed) || (entry.deprovisioned && app.provisioned)
                ) {
                    tags.push((s.factory_returned(), pal.warn));
                }
                let selectable = eligible(&app);
                ui.push_id(&app.package_id, |ui| {
                    row_with_lead(ui, index == 0, RowLead::Glyph(icon::PACKAGE), RowSpec {
                        title: &app.display_name,
                        desc: &app.package_id,
                        tags: &tags,
                        info: &[],
                        dim: false,
                        controls_w: 44.0,
                    }, pal, |ui| {
                        let checked = selectable && vc.factory_selection.contains(&app.package_id);
                        if toggle(ui, checked, selectable && !vc.busy, pal).clicked() {
                            vc.ui_actions.push(UiAction::SelectFactoryApp(app.package_id.clone()));
                        }
                    });
                });
            }
        });
    }
    let oem_apps: Vec<_> = vc.apps.iter().filter(|app| {
        app.is_factory_utility() && matches(&[&app.name, &app.publisher])
    }).collect();
    if !oem_apps.is_empty() {
        ui.add_space(16.0);
        section_label(ui, s.factory_manufacturer_apps(), pal);
        group(ui, pal, |ui| {
            for (index, app) in oem_apps.into_iter().enumerate() {
                render_app_row(ui, index == 0, app, vc);
            }
        });
    }
    let history: Vec<_> = vc.factory_removals.iter().filter(|(id, app)| {
        matches(&[id, &app.name])
    }).collect();
    if !history.is_empty() {
        ui.add_space(16.0);
        section_label(ui, s.factory_history(), pal);
        group(ui, pal, |ui| {
            for (index, (id, app)) in history.into_iter().enumerate() {
                let url = factory_store_page(id);
                let label = s.factory_open_store();
                row_with_lead(ui, index == 0, RowLead::Glyph(icon::HISTORY), RowSpec {
                    title: &app.name, desc: id, tags: &[], info: &[], dim: false,
                    controls_w: url.map_or(0.0, |_| button_width(ui, label)),
                }, pal, |ui| {
                    if let Some(url) = url {
                        if button(ui, label, ButtonStyle::Secondary, true, pal).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                });
            }
        });
    }
}

fn text_width(ui: &Ui, text: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(13.0), Color32::WHITE)
        .size()
        .x
}

fn short_error(err: &str) -> String {
    let line = err.lines().next().unwrap_or("").trim();
    if line.chars().count() > 140 {
        let cut: String = line.chars().take(140).collect();
        format!("{}...", cut.trim_end())
    } else {
        line.to_string()
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        String::new()
    } else {
        format_size((bytes / 1024).max(1))
    }
}

fn task_status(state: &TaskState, s: &Strings, pal: &GlassPalette) -> Option<(String, Color32)> {
    match state {
        TaskState::Queued => Some((s.task_queued().to_string(), pal.text_muted)),
        TaskState::Preparing => Some((s.task_preparing().to_string(), pal.text_secondary)),
        TaskState::Downloading(percent) => Some((s.task_downloading(*percent), pal.text_secondary)),
        TaskState::Installing => Some((s.task_installing().to_string(), pal.text_secondary)),
        TaskState::Done { reboot: false } => Some((s.task_done().to_string(), pal.success)),
        TaskState::Done { reboot: true } => Some((s.task_done_reboot().to_string(), pal.warn)),
        TaskState::Kept | TaskState::Failed(_) => None,
    }
}

fn task_controls_w(ui: &Ui, task: Option<&TaskState>, button_label: &str, s: &Strings, pal: &GlassPalette) -> f32 {
    match task.and_then(|t| task_status(t, s, pal)) {
        Some((text, _)) => text_width(ui, &text) + 4.0,
        None => button_width(ui, button_label),
    }
}

fn task_controls(
    ui: &mut Ui,
    task: Option<&TaskState>,
    button_label: &str,
    enabled: bool,
    s: &Strings,
    pal: &GlassPalette,
) -> bool {
    if let Some((text, color)) = task.and_then(|t| task_status(t, s, pal)) {
        ui.label(RichText::new(text).size(13.0).color(color));
        return false;
    }
    button(ui, button_label, ButtonStyle::Secondary, enabled, pal).clicked()
}

fn append_task_note(desc: &mut String, task: Option<&TaskState>, s: &Strings) {
    match task {
        Some(TaskState::Kept) => {
            desc.push('\n');
            desc.push_str(s.task_kept());
        }
        Some(TaskState::Failed(failure)) => {
            desc.push('\n');
            desc.push_str(&format!("{}: {}", s.task_failed(), s.failure(failure)));
        }
        _ => {}
    }
}

fn installed_text(device: &Device, offer: Option<&DriverOffer>, s: &Strings) -> String {
    if device.needs_driver() || device.version.is_empty() {
        return s.label_no_driver().to_string();
    }
    let version = match offer {
        Some(o) if o.source == DriverSource::Nvidia => {
            nvidia_installed_version(&device.version).unwrap_or_else(|| device.version.clone())
        }
        _ => device.version.clone(),
    };
    match &device.date {
        Some(date) => format!("{}, {}", version, s.date(date)),
        None => version,
    }
}

fn driver_row_lead(ui: &Ui, page: &DriverPage, instance_id: &str) -> RowLead<'static> {
    match page.icons.get(instance_id) {
        Some(texture) => RowLead::Texture(texture.id(), texture.size_vec2() / ui.pixels_per_point()),
        None => RowLead::Glyph(icon::DEVICES),
    }
}

fn render_offer_row(ui: &mut Ui, first: bool, device: &Device, offer: &DriverOffer, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let task = vc.drivers.task(&TaskKey::Device(device.instance_id.clone()));
    let mut available = offer.version.clone();
    if let Some(date) = &offer.date {
        available = if available.is_empty() {
            s.date(date)
        } else {
            format!("{}, {}", available, s.date(date))
        };
    }
    let mut desc = format!(
        "{} {} · {} {}",
        s.label_installed(),
        installed_text(device, Some(offer), s),
        s.label_available(),
        available
    );
    let size = format_bytes(offer.size_bytes);
    if !size.is_empty() {
        desc.push_str(" · ");
        desc.push_str(&size);
    }
    append_task_note(&mut desc, task, s);
    let mut tags: Vec<(&str, Color32)> = vec![(s.driver_source(offer.source), pal.text_muted)];
    if device.needs_driver() {
        tags.push((s.tag_problem(), pal.danger));
    }
    if device.is_sensitive(vc.drivers.laptop) {
        tags.push((s.tag_caution(), pal.warn));
    }
    let label = if matches!(task, Some(TaskState::Failed(_))) {
        s.btn_try_again()
    } else {
        s.btn_update()
    };
    let controls_w = task_controls_w(ui, task, label, s, pal);
    let enabled = !vc.drivers.installing && !vc.drivers.searching && !matches!(task, Some(TaskState::Kept));
    row_with_lead(
        ui,
        first,
        driver_row_lead(ui, vc.drivers, &device.instance_id),
        RowSpec {
            title: device.display_name(),
            desc: &desc,
            tags: &tags,
            info: &[],
            dim: false,
            controls_w,
        },
        pal,
        |ui| {
            if task_controls(ui, task, label, enabled, s, pal) {
                vc.ui_actions.push(UiAction::DriverInstall(device.instance_id.clone()));
            }
        },
    );
}

fn render_component_row(ui: &mut Ui, first: bool, status: &ComponentStatus, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let task = vc.drivers.task(&TaskKey::Component(status.id));
    let mut desc = s.component_desc(status.id).to_string();
    let mut versions = Vec::new();
    if !status.installed.is_empty() {
        versions.push(format!("{} {}", s.label_installed(), status.installed));
    }
    if !status.latest.is_empty() && status.latest != status.installed && status.state != ComponentState::Ready {
        versions.push(format!("{} {}", s.label_available(), status.latest));
    }
    if !versions.is_empty() {
        desc.push('\n');
        desc.push_str(&versions.join(" · "));
    }
    append_task_note(&mut desc, task, s);
    let state_text = s.component_state(&status.state);
    let state_color = match status.state {
        ComponentState::Ready => pal.success,
        ComponentState::Missing => pal.text_muted,
        ComponentState::Outdated | ComponentState::Unverified | ComponentState::Partial { .. } => pal.warn,
    };
    let tags = [(state_text.as_str(), state_color)];
    let label = match (task, &status.state) {
        (Some(TaskState::Failed(_)), _) => s.btn_try_again(),
        (_, ComponentState::Outdated) => s.btn_update(),
        _ => s.btn_install(),
    };
    let actionable = status.needs_action() || task.map(|t| t.is_running() || matches!(t, TaskState::Done { .. })).unwrap_or(false);
    let controls_w = if actionable {
        task_controls_w(ui, task, label, s, pal)
    } else {
        0.0
    };
    let enabled = !vc.drivers.installing && !vc.drivers.searching;
    let glyph = match status.id {
        ComponentId::VcModern | ComponentId::VcLegacy => icon::CODE,
        ComponentId::DirectX => icon::MONITOR,
        ComponentId::DotNet => icon::COMPONENT,
        ComponentId::Xna => icon::GAME,
        ComponentId::OpenAl => icon::HEADPHONES,
        ComponentId::PhysX => icon::LIGHTNING,
    };
    let lead = match vc.drivers.component_icons.get(&status.id) {
        Some(texture) => RowLead::Texture(texture.id(), texture.size_vec2() / ui.pixels_per_point()),
        None => RowLead::Glyph(glyph),
    };
    row_with_lead(
        ui,
        first,
        lead,
        RowSpec {
            title: s.component_name(status.id),
            desc: &desc,
            tags: &tags,
            info: &s.component_info(status.id),
            dim: false,
            controls_w,
        },
        pal,
        |ui| {
            if actionable && task_controls(ui, task, label, enabled, s, pal) {
                vc.ui_actions.push(UiAction::ComponentInstall(status.id));
            }
        },
    );
}

fn render_drivers(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let page = vc.drivers;
    page_title(ui, s.category_name(Category::Drivers), pal);

    if page.wu_blocked {
        let app_can_unblock = vc.backup.has_backup(TweakId::UpdatesFullBlock.key());
        let unblock_w = if app_can_unblock { button_width(ui, s.btn_unblock()) } else { 0.0 };
        group(ui, pal, |ui| {
            let tags = [(s.tag_caution(), pal.warn)];
            row(
                ui,
                true,
                RowSpec {
                    title: s.drivers_wu_blocked_title(),
                    desc: s.drivers_wu_blocked_desc(),
                    tags: &tags,
                    info: &[],
                    dim: false,
                    controls_w: unblock_w,
                },
                pal,
                |ui| {
                    if app_can_unblock
                        && button(ui, s.btn_unblock(), ButtonStyle::Secondary, !vc.busy, pal).clicked()
                    {
                        vc.commands
                            .push(PendingCommand::ToggleTweak(TweakId::UpdatesFullBlock, false));
                    }
                },
            );
        });
        ui.add_space(16.0);
    }

    let pending = page.pending_count();
    let can_update_all = !page.installing && !page.searching && !page.update_all_jobs().is_empty();
    let summary_title = if page.installing {
        s.drivers_installing().to_string()
    } else if page.searching {
        s.drivers_searching().to_string()
    } else if pending > 0 {
        s.drivers_updates_count(pending)
    } else if page.search_cancelled || !page.failed_sources.is_empty() {
        s.drivers_search_incomplete().to_string()
    } else {
        s.drivers_all_current().to_string()
    };
    let mut summary_desc = if page.searching && page.progress.1 > 0 {
        s.drivers_progress(page.progress.0, page.progress.1)
    } else if page.devices.is_empty() {
        String::new()
    } else {
        s.drivers_devices_checked(page.devices.len())
    };
    if page.searching && pending > 0 {
        summary_desc = format!("{} · {}", s.drivers_updates_count(pending), summary_desc);
    }
    if page.search_cancelled && pending > 0 {
        summary_desc.push('\n');
        summary_desc.push_str(s.drivers_search_incomplete());
    }
    if !page.searching && !page.installing && !can_update_all && pending > 0 {
        summary_desc.push('\n');
        summary_desc.push_str(s.drivers_batch_sensitive());
    }
    for (source, failure) in &page.failed_sources {
        summary_desc.push('\n');
        summary_desc.push_str(&format!("{}: {}", s.driver_source(*source), s.failure(failure)));
    }
    if page.reboot_needed {
        summary_desc.push('\n');
        summary_desc.push_str(s.drivers_reboot_hint());
    }
    let update_w = button_width(ui, s.btn_update_all());
    let search_label = if page.searching { s.btn_cancel() } else { s.btn_search_again() };
    let again_w = button_width(ui, search_label);
    let busy_spin = page.searching || page.installing;
    let summary_w = update_w + 8.0 + again_w + if busy_spin { 24.0 } else { 0.0 };
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title: &summary_title,
                desc: &summary_desc,
                tags: &[],
                info: &s.driver_update_info(),
                dim: false,
                controls_w: summary_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_update_all(), ButtonStyle::Primary, can_update_all, pal).clicked() {
                    vc.ui_actions.push(UiAction::DriverUpdateAll);
                }
                if button(ui, search_label, ButtonStyle::Secondary, !page.installing, pal).clicked() {
                    vc.ui_actions.push(if page.searching { UiAction::DriverCancelSearch } else { UiAction::DriverRescan });
                }
                if busy_spin {
                    ui.add(egui::Spinner::new().size(14.0).color(pal.text_secondary));
                }
            },
        );
    });

    let with_offers: Vec<(&Device, &DriverOffer)> = page
        .devices
        .iter()
        .filter_map(|d| page.offers.get(&d.instance_id).map(|o| (d, o)))
        .collect();
    if !with_offers.is_empty() {
        ui.add_space(18.0);
        section_label(ui, s.drivers_updates_heading(), pal);
        group(ui, pal, |ui| {
            for (i, (device, offer)) in with_offers.iter().enumerate() {
                render_offer_row(ui, i == 0, device, offer, vc);
            }
        });
    }

    let missing: Vec<&Device> = page
        .devices
        .iter()
        .filter(|d| d.needs_driver() && !page.offers.contains_key(&d.instance_id))
        .collect();
    if !missing.is_empty() {
        ui.add_space(18.0);
        section_label(ui, s.drivers_missing_heading(), pal);
        let desc = if page.searching {
            s.drivers_missing_searching()
        } else {
            s.drivers_missing_none()
        };
        group(ui, pal, |ui| {
            for (i, device) in missing.iter().enumerate() {
                let tags = [(s.tag_problem(), pal.danger)];
                row_with_lead(
                    ui,
                    i == 0,
                    driver_row_lead(ui, page, &device.instance_id),
                    RowSpec {
                        title: device.display_name(),
                        desc,
                        tags: &tags,
                        info: &[],
                        dim: false,
                        controls_w: 0.0,
                    },
                    pal,
                    |_| {},
                );
            }
        });
    }

    if !page.history.is_empty() {
        ui.add_space(18.0);
        section_label(ui, s.drivers_history_heading(), pal);
        let rollback_label = s.btn_rollback();
        group(ui, pal, |ui| {
            for (i, entry) in page.history.iter().rev().enumerate() {
                let present = page.device(&entry.instance_id).is_some();
                let task = page.task(&TaskKey::Rollback(entry.instance_id.clone()));
                let before = match &entry.old_date {
                    Some(date) => format!("{}, {}", entry.old_version, s.date(date)),
                    None if entry.old_version.is_empty() => s.label_no_driver().to_string(),
                    None => entry.old_version.clone(),
                };
                let mut desc = format!(
                    "{} {} · {} {}",
                    s.label_before(),
                    before,
                    s.label_now(),
                    entry.new_version
                );
                append_task_note(&mut desc, task, s);
                let controls_w = if entry.old_version.is_empty() { 0.0 } else { task_controls_w(ui, task, rollback_label, s, pal) };
                row_with_lead(
                    ui,
                    i == 0,
                    driver_row_lead(ui, page, &entry.instance_id),
                    RowSpec {
                        title: &entry.name,
                        desc: &desc,
                        tags: &[],
                        info: &[],
                        dim: !present,
                        controls_w,
                    },
                    pal,
                    |ui| {
                        let enabled = present && !page.installing && !page.searching;
                        if !entry.old_version.is_empty() && task_controls(ui, task, rollback_label, enabled, s, pal) {
                            vc.ui_actions.push(UiAction::DriverRollback(entry.instance_id.clone()));
                        }
                    },
                );
            }
        });
    }

    let current: Vec<&Device> = page
        .devices
        .iter()
        .filter(|d| !d.needs_driver() && !page.offers.contains_key(&d.instance_id))
        .collect();
    if !current.is_empty() {
        ui.add_space(18.0);
        let count_text = current.len().to_string();
        let toggle_label = if page.show_current { s.btn_hide() } else { s.btn_show() };
        let toggle_w = button_width(ui, toggle_label);
        group(ui, pal, |ui| {
            let tags = [(count_text.as_str(), pal.text_secondary)];
            row(
                ui,
                true,
                RowSpec {
                    title: s.drivers_current_heading(),
                    desc: "",
                    tags: &tags,
                    info: &[],
                    dim: false,
                    controls_w: toggle_w,
                },
                pal,
                |ui| {
                    if button(ui, toggle_label, ButtonStyle::Secondary, true, pal).clicked() {
                        vc.ui_actions.push(UiAction::ToggleCurrentDrivers);
                    }
                },
            );
            if page.show_current {
                for device in &current {
                    let mut desc = installed_text(device, None, s);
                    if !device.provider.is_empty() {
                        desc = format!("{} · {}", device.provider, desc);
                    }
                    row_with_lead(
                        ui,
                        false,
                        driver_row_lead(ui, page, &device.instance_id),
                        RowSpec {
                            title: device.display_name(),
                            desc: &desc,
                            tags: &[],
                            info: &[],
                            dim: false,
                            controls_w: 0.0,
                        },
                        pal,
                        |_| {},
                    );
                }
            }
        });
    }

    if crate::tweaks::runtimes::supported() {
        ui.add_space(18.0);
        section_label(ui, s.components_heading(), pal);
        group(ui, pal, |ui| {
            if !page.components_loaded && page.components.is_empty() {
                row(
                    ui,
                    true,
                    RowSpec {
                        title: s.components_checking(),
                        desc: "",
                        tags: &[],
                        info: &[],
                        dim: false,
                        controls_w: 0.0,
                    },
                    pal,
                    |_| {},
                );
            } else {
                for (i, status) in page.components.iter().enumerate() {
                    render_component_row(ui, i == 0, status, vc);
                }
            }
        });
    }

    ui.add_space(18.0);
    let open_w = button_width(ui, s.btn_open_folder());
    group(ui, pal, |ui| {
        row(
            ui,
            true,
            RowSpec {
                title: s.backups_title(),
                desc: s.backups_desc(),
                tags: &[],
                info: &[],
                dim: false,
                controls_w: open_w,
            },
            pal,
            |ui| {
                if button(ui, s.btn_open_folder(), ButtonStyle::Secondary, true, pal).clicked() {
                    vc.ui_actions.push(UiAction::OpenDriverBackups);
                }
            },
        );
    });
}

fn render_settings(ui: &mut Ui, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    page_title(ui, s.settings_title(), pal);

    section_label(ui, s.appearance_heading(), pal);
    group(ui, pal, |ui| {
        render_theme_row(ui, true, vc);
        render_language_row(ui, false, vc);
    });

    ui.add_space(18.0);
    section_label(ui, s.profile_heading(), pal);
    group(ui, pal, |ui| render_profile_row(ui, true, vc));

    ui.add_space(18.0);
    section_label(ui, s.backup_heading(), pal);
    group(ui, pal, |ui| render_backup_row(ui, true, vc));

    ui.add_space(18.0);
    section_label(ui, s.shortcuts_heading(), pal);
    let shortcuts = [
        ("Ctrl+F", s.shortcut_search()),
        ("Ctrl+R / F5", s.shortcut_rescan()),
        ("Ctrl+Z", s.shortcut_undo()),
        ("Ctrl+T", s.shortcut_theme()),
        ("Ctrl+1-9 / Ctrl+0 / Ctrl+-", s.shortcut_tabs()),
        ("Ctrl+,", s.shortcut_settings()),
        ("Esc", s.shortcut_escape()),
    ];
    group(ui, pal, |ui| {
        for (i, (keys, label)) in shortcuts.iter().enumerate() {
            keycap_row(ui, i == 0, keys, label, pal);
        }
    });
}

fn render_theme_row(ui: &mut Ui, first: bool, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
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
    row(
        ui,
        first,
        RowSpec {
            title: s.theme_heading(),
            desc: "",
            tags: &[],
            info: &s.theme_info(),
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
}

fn render_language_row(ui: &mut Ui, first: bool, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    row(
        ui,
        first,
        RowSpec {
            title: s.language_heading(),
            desc: "",
            tags: &[],
            info: &s.language_info(),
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
}

fn render_profile_row(ui: &mut Ui, first: bool, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let profile_w = button_width(ui, s.btn_export()) + 8.0 + button_width(ui, s.btn_import());
    row(
        ui,
        first,
        RowSpec {
            title: s.profile_row_title(),
            desc: s.profile_row_desc(),
            tags: &[],
            info: &s.profile_info(),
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
}

fn render_backup_row(ui: &mut Ui, first: bool, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let backups = vc.backup.count();
    let count_text = backups.to_string();
    let restore_w = button_width(ui, s.btn_revert_all());
    let tags = [(count_text.as_str(), pal.text_secondary)];
    row(
        ui,
        first,
        RowSpec {
            title: s.status_backups(),
            desc: s.backup_row_desc(),
            tags: &tags,
            info: &s.backups_info(),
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
                vc.commands.push(PendingCommand::RequestRestoreAll);
            }
        },
    );
}

fn render_tweak_row(ui: &mut Ui, first: bool, id: TweakId, vc: &mut ViewContext<'_>) {
    let s = vc.strings;
    let pal = vc.pal;
    let is_on = vc.states.active.get(&id).copied().unwrap_or(false);
    let status = vc.states.status(id);
    let hibernation_off = id == TweakId::DisableFastStartup
        && vc.states.status(TweakId::DisableHibernation) == TweakStatus::On;
    let can_interact =
        !vc.busy && status.available() && status != TweakStatus::Absent && !hibernation_off;
    let has_bk = vc.backup.has_backup(id.key());

    let mut tags: Vec<(&str, Color32)> = Vec::new();
    if id.risk() == RiskLevel::Advanced {
        tags.push((s.risk_label(RiskLevel::Advanced), pal.warn));
    }
    match status {
        TweakStatus::On | TweakStatus::Off => {}
        TweakStatus::Absent | TweakStatus::Unavailable => {
            tags.push((s.tweak_status_label(status), pal.text_muted));
        }
        _ => tags.push((s.tweak_status_label(status), pal.warn)),
    }
    if id == TweakId::DisableTelemetry && status == TweakStatus::On && !vc.sys.enterprise_policy_edition() {
        tags.push((s.tag_edition_limited(), pal.text_muted));
    }
    if hibernation_off {
        tags.push((s.tag_hibernation_off(), pal.text_muted));
    }
    let controls_w = 40.0 + if has_bk { 40.0 } else { 0.0 };

    row(
        ui,
        first,
        RowSpec {
            title: s.tweak_title(id),
            desc: s.tweak_desc(id),
            tags: &tags,
            info: &s.tweak_info(id),
            dim: !status.available(),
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
            info: &s.action_info(action),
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
                if action.requires_confirmation() {
                    vc.commands.push(PendingCommand::RequestAction(action));
                } else {
                    vc.commands.push(PendingCommand::RunAction(action));
                }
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
        TweakId::DisableDefenderServices => strings.defender_services_warning_title(),
        _ => strings.tweak_title(tweak),
    };
    let body = match tweak {
        TweakId::UpdatesFullBlock => strings.full_block_warning_body(),
        TweakId::RemoveOneDrive => strings.onedrive_warning_body(),
        TweakId::RemoveCopilot => strings.copilot_remove_warning(),
        TweakId::DisableRecall => strings.recall_remove_warning(),
        TweakId::DisableDefenderServices => strings.defender_services_warning_body(),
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
    let backdrop_id = egui::Id::new("modal_backdrop");
    let modal_layer = egui::LayerId::new(egui::Order::Middle, backdrop_id);
    ctx.memory_mut(|mem| {
        if mem.top_modal_layer() != Some(modal_layer) {
            if let Some(focused) = mem.focused() {
                mem.surrender_focus(focused);
            }
        }
        mem.set_modal_layer(modal_layer);
    });
    egui::Area::new(backdrop_id)
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::CLICK);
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
            let chrome_height = pad * 2.0 + title_g.size().y.max(22.0) + 12.0 + 24.0 + 32.0;
            let body_height = body_g.size().y.min((screen.height() - chrome_height - 24.0).max(40.0));
            let height = chrome_height + body_height;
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
            let body_pos = pos2(rect.left() + pad, body_top);
            if body_g.size().y > body_height {
                let body_rect = Rect::from_min_size(body_pos, vec2(inner_w, body_height));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
                child.set_clip_rect(body_rect);
                egui::ScrollArea::vertical().max_height(body_height).show(&mut child, |ui| {
                    ui.add(egui::Label::new(RichText::new(body).size(13.5).color(pal.text_secondary)).wrap());
                });
            } else {
                painter.galley(body_pos, body_g, pal.text_secondary);
            }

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
