use crate::ui::theme::GlassPalette;
use egui::emath::GuiRounding;
use egui::epaint::{tessellator::path::rounded_rectangle, CornerRadiusF32, PathShape, PathStroke};
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Layout,
    Mesh, Pos2, Rect, ResizeDirection, Response, Sense, Shadow, Shape, Stroke, StrokeKind,
    TextureId, Ui, UiBuilder, Vec2, ViewportCommand,
};

pub const FONT_SEMIBOLD: &str = "semibold";
pub const FONT_ICONS: &str = "icons";
pub const LEAD_ICON_SIZE: f32 = 28.0;
const INFO_ICON_SIZE: f32 = 14.0;

pub mod icon {
    pub const MINIMIZE: &str = "\u{E921}";
    pub const MAXIMIZE: &str = "\u{E922}";
    pub const RESTORE: &str = "\u{E923}";
    pub const CLOSE: &str = "\u{E8BB}";
    pub const HOME: &str = "\u{E80F}";
    pub const SEARCH: &str = "\u{E721}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const SHIELD: &str = "\u{EA18}";
    pub const DEFENDER: &str = "\u{E83D}";
    pub const SYNC: &str = "\u{E895}";
    pub const SPEED: &str = "\u{EC4A}";
    pub const BROOM: &str = "\u{EA99}";
    pub const GLOBE: &str = "\u{E774}";
    pub const APPS: &str = "\u{E71D}";
    pub const ROBOT: &str = "\u{E99A}";
    pub const UNDO: &str = "\u{E7A7}";
    pub const REFRESH: &str = "\u{E72C}";
    pub const CHECK: &str = "\u{E73E}";
    pub const WARNING: &str = "\u{E7BA}";
    pub const CLOUD: &str = "\u{E753}";
    pub const PAUSE: &str = "\u{E769}";
    pub const HISTORY: &str = "\u{E81C}";
    pub const FOLDER: &str = "\u{E8B7}";
    pub const PACKAGE: &str = "\u{E7B8}";
    pub const DEVICES: &str = "\u{E772}";
    pub const CODE: &str = "\u{E943}";
    pub const MONITOR: &str = "\u{E7F4}";
    pub const COMPONENT: &str = "\u{E950}";
    pub const GAME: &str = "\u{E7FC}";
    pub const HEADPHONES: &str = "\u{E7F6}";
    pub const LIGHTNING: &str = "\u{E945}";
    pub const INFO: &str = "\u{E946}";
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_SEMIBOLD.into()))
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_ICONS.into()))
}

fn hand_cursor(ui: &Ui, resp: &Response) {
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
}

fn focus_ring(ui: &Ui, resp: &Response, rect: Rect, radius: u8, pal: &GlassPalette) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(1.5_f32, pal.text_secondary),
            StrokeKind::Inside,
        );
    }
}

pub fn paint_background(painter: &egui::Painter, rect: Rect, pal: &GlassPalette) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), pal.bg_top);
    mesh.colored_vertex(rect.right_top(), pal.bg_top);
    mesh.colored_vertex(rect.right_bottom(), pal.bg_bottom);
    mesh.colored_vertex(rect.left_bottom(), pal.bg_bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub fn paint_rim(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    top: Color32,
    mid: Color32,
    bottom: Color32,
) {
    let inset = rect.shrink(0.5);
    if inset.width() <= 2.0 || inset.height() <= 2.0 {
        return;
    }
    let mut points = Vec::new();
    rounded_rectangle(
        &mut points,
        inset,
        CornerRadiusF32::same((radius - 0.5).max(0.0)),
    );
    let stroke = PathStroke::new_uv(1.0_f32, move |bounds: Rect, p: Pos2| {
        let t = ((p.y - bounds.top()) / bounds.height().max(1.0)).clamp(0.0, 1.0);
        if t < 0.35 {
            top.lerp_to_gamma(mid, t / 0.35)
        } else {
            mid.lerp_to_gamma(bottom, (t - 0.35) / 0.65)
        }
    });
    painter.add(Shape::Path(PathShape::closed_line(points, stroke)));
}

pub fn paint_glass(
    painter: &egui::Painter,
    rect: Rect,
    radius: u8,
    fill: Color32,
    border: Color32,
    pal: &GlassPalette,
) {
    painter.rect_filled(rect, CornerRadius::same(radius), fill);
    paint_rim(painter, rect, radius as f32, pal.rim_top, border, pal.rim_bottom);
}

pub fn paint_floating_glass(painter: &egui::Painter, rect: Rect, radius: u8, pal: &GlassPalette) {
    let shadow = Shadow {
        offset: [0, 8],
        blur: 26,
        spread: 0,
        color: pal.shadow,
    };
    painter.add(shadow.as_shape(rect, CornerRadius::same(radius)));
    paint_glass(painter, rect, radius, pal.popup, pal.card_border, pal);
}

pub fn toggle(ui: &mut Ui, on: bool, enabled: bool, pal: &GlassPalette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(40.0, 20.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled {
        hand_cursor(ui, &resp);
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.12);
    let hovered = enabled && resp.hovered();
    let painter = ui.painter();
    let cr = CornerRadius::same(10);

    let off_fill = if hovered { pal.hover } else { pal.track };
    let on_fill = if hovered { pal.accent_hover } else { pal.accent };
    let mut fill = off_fill.lerp_to_gamma(on_fill, t);
    let mut border = pal.toggle_off_border.lerp_to_gamma(on_fill, t);
    let mut knob = pal.toggle_off_knob.lerp_to_gamma(pal.on_accent, t);
    if !enabled {
        fill = fill.gamma_multiply(0.4);
        border = border.gamma_multiply(0.4);
        knob = knob.gamma_multiply(0.4);
    }

    painter.rect_filled(rect, cr, fill);
    painter.rect_stroke(rect, cr, Stroke::new(1.0_f32, border), StrokeKind::Inside);

    let knob_r = if hovered { 6.0 } else { 5.0 } + t;
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    painter.circle_filled(pos2(x, rect.center().y), knob_r, knob);
    focus_ring(ui, &resp, rect.expand(3.0), 13, pal);
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
}

pub fn button_width(ui: &Ui, label: &str) -> f32 {
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    (g.size().x + 32.0).max(84.0)
}

pub fn button(
    ui: &mut Ui,
    label: &str,
    style: ButtonStyle,
    enabled: bool,
    pal: &GlassPalette,
) -> Response {
    let width = button_width(ui, label);
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, 32.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled {
        hand_cursor(ui, &resp);
    }
    let hovered = enabled && resp.hovered();
    let painter = ui.painter();
    let fg = match (style, enabled) {
        (_, false) => pal.text_muted,
        (ButtonStyle::Primary, true) => pal.on_accent,
        (ButtonStyle::Secondary, true) => pal.text,
    };
    match style {
        ButtonStyle::Primary => {
            let fill = if !enabled {
                pal.accent.gamma_multiply(0.35)
            } else if hovered {
                pal.accent_hover
            } else {
                pal.accent
            };
            painter.rect_filled(rect, CornerRadius::same(16), fill);
            paint_rim(
                painter,
                rect,
                16.0,
                Color32::from_rgba_premultiplied(60, 60, 60, 60),
                Color32::TRANSPARENT,
                Color32::TRANSPARENT,
            );
        }
        ButtonStyle::Secondary => {
            let fill = if hovered { pal.card_hover } else { pal.card };
            paint_glass(painter, rect, 16, fill, pal.card_border, pal);
        }
    }
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );
    focus_ring(ui, &resp, rect.expand(3.0), 19, pal);
    resp
}

pub fn icon_button(ui: &mut Ui, glyph: &str, enabled: bool, pal: &GlassPalette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(32.0, 32.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled {
        hand_cursor(ui, &resp);
    }
    let painter = ui.painter();
    if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(8), pal.hover);
    }
    let color = if !enabled {
        pal.text_muted.gamma_multiply(0.6)
    } else if resp.hovered() {
        pal.text
    } else {
        pal.text_secondary
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, glyph, icon_font(14.0), color);
    focus_ring(ui, &resp, rect, 8, pal);
    resp
}

pub fn caption_button(
    ui: &mut Ui,
    glyph: &str,
    size: Vec2,
    is_close: bool,
    pal: &GlassPalette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    if hovered {
        let fill = if is_close {
            if pressed {
                pal.close_hover.gamma_multiply(0.85)
            } else {
                pal.close_hover
            }
        } else if pressed {
            pal.selected
        } else {
            pal.hover
        };
        painter.rect_filled(rect, CornerRadius::ZERO, fill);
    }
    let color = if hovered && is_close {
        Color32::WHITE
    } else if hovered {
        pal.text
    } else {
        pal.text_secondary
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, glyph, icon_font(10.0), color);
    resp
}

pub fn chip_width(ui: &Ui, label: &str) -> f32 {
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    g.size().x + 14.0 + 16.0 + 8.0 + 16.0
}

pub fn chip_at(
    ui: &mut Ui,
    rect: Rect,
    glyph: &str,
    label: &str,
    enabled: bool,
    pal: &GlassPalette,
) -> Response {
    let resp = ui.interact(
        rect,
        ui.id().with(("chip", label)),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled {
        hand_cursor(ui, &resp);
    }
    let hovered = enabled && resp.hovered();
    let painter = ui.painter();
    let fill = if hovered { pal.card_hover } else { pal.card };
    paint_glass(painter, rect, (rect.height() * 0.5) as u8, fill, pal.card_border, pal);
    let fg = if enabled { pal.text } else { pal.text_muted };
    let glyph_color = if enabled { pal.text_secondary } else { pal.text_muted };
    painter.text(
        pos2(rect.left() + 16.0 + 7.0, rect.center().y),
        Align2::CENTER_CENTER,
        glyph,
        icon_font(14.0),
        if hovered { pal.text } else { glyph_color },
    );
    painter.text(
        pos2(rect.left() + 16.0 + 14.0 + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );
    let radius = (rect.height() * 0.5) as u8;
    focus_ring(ui, &resp, rect.expand(3.0), radius.saturating_add(3), pal);
    resp
}

pub fn nav_item(
    ui: &mut Ui,
    glyph: &str,
    label: Option<&str>,
    count: usize,
    selected: bool,
    pal: &GlassPalette,
) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 38.0), Sense::click());
    hand_cursor(ui, &resp);
    let painter = ui.painter();
    let cr = CornerRadius::same(10);
    if selected {
        painter.rect_filled(rect, cr, pal.selected);
        let ind = Rect::from_center_size(pos2(rect.left() + 4.5, rect.center().y), vec2(3.0, 16.0));
        painter.rect_filled(ind, CornerRadius::same(2), pal.accent);
    } else if resp.hovered() {
        painter.rect_filled(rect, cr, pal.hover);
    }
    let fg = if selected || resp.hovered() {
        pal.text
    } else {
        pal.text_secondary
    };
    match label {
        Some(text) => {
            painter.text(
                pos2(rect.left() + 24.0, rect.center().y),
                Align2::CENTER_CENTER,
                glyph,
                icon_font(16.0),
                fg,
            );
            let count_w = if count > 0 { 26.0 } else { 0.0 };
            let max_w = (rect.width() - 46.0 - 10.0 - count_w).max(20.0);
            let galley = painter.layout(
                text.to_owned(),
                FontId::proportional(13.5),
                fg,
                f32::INFINITY,
            );
            let clipped = painter.with_clip_rect(Rect::from_min_size(
                pos2(rect.left() + 46.0, rect.top()),
                vec2(max_w, rect.height()),
            ));
            clipped.galley(
                pos2(rect.left() + 46.0, rect.center().y - galley.size().y * 0.5),
                galley,
                fg,
            );
            if count > 0 {
                painter.text(
                    pos2(rect.right() - 12.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    count.to_string(),
                    FontId::proportional(12.0),
                    pal.text_muted,
                );
            }
        }
        None => {
            painter.text(rect.center(), Align2::CENTER_CENTER, glyph, icon_font(16.0), fg);
            if count > 0 {
                painter.circle_filled(pos2(rect.right() - 10.0, rect.top() + 10.0), 3.0, pal.accent);
            }
        }
    }
    focus_ring(ui, &resp, rect, 10, pal);
    resp
}

pub fn tag_width(painter: &egui::Painter, text: &str) -> f32 {
    painter
        .layout_no_wrap(text.to_owned(), FontId::proportional(11.0), Color32::WHITE)
        .size()
        .x
        + 14.0
}

pub fn paint_tag(painter: &egui::Painter, left_center: Pos2, text: &str, color: Color32) -> f32 {
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), color);
    let w = galley.size().x + 14.0;
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - 9.0), vec2(w, 18.0));
    painter.rect_filled(rect, CornerRadius::same(9), color.gamma_multiply(0.14));
    painter.galley(
        pos2(rect.left() + 7.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    w
}

pub fn section_label(ui: &mut Ui, text: &str, pal: &GlassPalette) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).font(semibold(13.0)).color(pal.text_secondary));
    ui.add_space(6.0);
}

pub fn page_title(ui: &mut Ui, text: &str, pal: &GlassPalette) {
    ui.label(egui::RichText::new(text).font(semibold(26.0)).color(pal.text));
    ui.add_space(18.0);
}

pub fn group<R>(ui: &mut Ui, pal: &GlassPalette, add: impl FnOnce(&mut Ui) -> R) -> R {
    let inner = egui::Frame::new()
        .fill(pal.card)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::ZERO)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_width(ui.available_width());
            add(ui)
        });
    let rect = inner.response.rect;
    paint_rim(ui.painter(), rect, 14.0, pal.rim_top, pal.card_border, pal.rim_bottom);
    inner.inner
}

pub struct RowSpec<'a> {
    pub title: &'a str,
    pub desc: &'a str,
    pub tags: &'a [(&'a str, Color32)],
    pub info: &'a [(&'a str, &'a str)],
    pub dim: bool,
    pub controls_w: f32,
}

pub enum RowLead<'a> {
    Texture(TextureId, Vec2),
    Glyph(&'a str),
    Blank,
}

pub fn row<R>(
    ui: &mut Ui,
    first: bool,
    spec: RowSpec<'_>,
    pal: &GlassPalette,
    controls: impl FnOnce(&mut Ui) -> R,
) -> R {
    row_body(ui, first, None, spec, pal, controls)
}

pub fn row_with_lead<R>(
    ui: &mut Ui,
    first: bool,
    lead: RowLead<'_>,
    spec: RowSpec<'_>,
    pal: &GlassPalette,
    controls: impl FnOnce(&mut Ui) -> R,
) -> R {
    row_body(ui, first, Some(lead), spec, pal, controls)
}

fn row_body<R>(
    ui: &mut Ui,
    first: bool,
    lead: Option<RowLead<'_>>,
    spec: RowSpec<'_>,
    pal: &GlassPalette,
    controls: impl FnOnce(&mut Ui) -> R,
) -> R {
    let pad_x = 18.0;
    let pad_y = 14.0;
    let gap = 16.0;
    let lead_w = if lead.is_some() { LEAD_ICON_SIZE + 14.0 } else { 0.0 };
    let w = ui.available_width();
    let text_w = (w - pad_x * 2.0 - lead_w - spec.controls_w - gap).max(80.0);
    let title_color = if spec.dim { pal.text_muted } else { pal.text };

    let painter = ui.painter().clone();
    let tags_w: f32 = spec
        .tags
        .iter()
        .map(|(t, _)| tag_width(&painter, t) + 6.0)
        .sum();
    let info_w = if spec.info.is_empty() { 0.0 } else { INFO_ICON_SIZE + 6.0 };
    let title_g = painter.layout(
        spec.title.to_owned(),
        FontId::proportional(14.0),
        title_color,
        (text_w - tags_w - info_w - 2.0).max(60.0),
    );
    let desc_g = if spec.desc.is_empty() {
        None
    } else {
        Some(painter.layout(
            spec.desc.to_owned(),
            FontId::proportional(12.5),
            pal.text_secondary,
            text_w,
        ))
    };
    let title_h = title_g.size().y;
    let text_h = title_h + desc_g.as_ref().map(|g| 3.0 + g.size().y).unwrap_or(0.0);
    let h = (text_h + pad_y * 2.0).max(62.0);

    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    if !first {
        painter.hline(
            (rect.left() + pad_x)..=(rect.right() - pad_x),
            rect.top(),
            Stroke::new(1.0_f32, pal.divider),
        );
    }

    if let Some(lead) = lead {
        let center = pos2(rect.left() + pad_x + LEAD_ICON_SIZE * 0.5, rect.center().y);
        match lead {
            RowLead::Texture(id, size) => {
                let min = (center - size * 0.5).round_to_pixels(ui.pixels_per_point());
                painter.image(
                    id,
                    Rect::from_min_size(min, size),
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            RowLead::Glyph(glyph) => {
                painter.text(center, Align2::CENTER_CENTER, glyph, icon_font(20.0), pal.text_muted);
            }
            RowLead::Blank => {}
        }
    }

    let text_left = rect.left() + pad_x + lead_w;
    let text_top = rect.center().y - text_h * 0.5;
    let title_pos = pos2(text_left, text_top);
    let (last_right, last_cy) = title_g
        .rows
        .last()
        .map(|r| (r.rect.right(), r.rect.center().y))
        .unwrap_or((0.0, title_h * 0.5));
    painter.galley(title_pos, title_g, title_color);

    let mut tx = title_pos.x + last_right + 8.0;
    if !spec.info.is_empty() {
        let center = pos2(
            title_pos.x + last_right + 6.0 + INFO_ICON_SIZE * 0.5,
            title_pos.y + last_cy,
        );
        let hit = Rect::from_center_size(center, Vec2::splat(INFO_ICON_SIZE + 6.0));
        let resp = ui.interact(hit, ui.id().with(("row_info", spec.info[0].1)), Sense::hover());
        let color = if resp.hovered() { pal.text } else { pal.text_muted };
        painter.text(center, Align2::CENTER_CENTER, icon::INFO, icon_font(INFO_ICON_SIZE), color);
        resp.on_hover_ui(|ui| info_tooltip(ui, spec.info, pal));
        tx += INFO_ICON_SIZE + 6.0;
    }
    for (text, color) in spec.tags {
        let tw = paint_tag(&painter, pos2(tx, title_pos.y + last_cy), text, *color);
        tx += tw + 6.0;
    }

    if let Some(g) = desc_g {
        painter.galley(
            pos2(text_left, text_top + title_h + 3.0),
            g,
            pal.text_secondary,
        );
    }

    let controls_rect = Rect::from_min_max(
        pos2(rect.right() - pad_x - spec.controls_w, rect.top()),
        pos2(rect.right() - pad_x, rect.bottom()),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(controls_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 8.0;
    controls(&mut child)
}

fn info_tooltip(ui: &mut Ui, sections: &[(&str, &str)], pal: &GlassPalette) {
    ui.set_max_width(320.0);
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for (index, (label, text)) in sections.iter().enumerate() {
                if index > 0 {
                    ui.add_space(7.0);
                }
                ui.label(egui::RichText::new(*label).font(semibold(12.5)).color(pal.text));
                ui.label(egui::RichText::new(*text).size(12.5).color(pal.text_secondary));
            }
        });
}

pub fn segmented(
    ui: &mut Ui,
    options: &[&str],
    selected: usize,
    pal: &GlassPalette,
) -> Option<usize> {
    let painter = ui.painter().clone();
    let widths: Vec<f32> = options
        .iter()
        .map(|o| {
            painter
                .layout_no_wrap((*o).to_owned(), FontId::proportional(13.0), Color32::WHITE)
                .size()
                .x
                + 28.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 34.0), Sense::hover());
    painter.rect_filled(rect, CornerRadius::same(17), pal.track);
    painter.rect_stroke(
        rect,
        CornerRadius::same(17),
        Stroke::new(1.0_f32, pal.card_border),
        StrokeKind::Inside,
    );

    let mut clicked = None;
    let mut x = rect.left() + 3.0;
    for (idx, (label, w)) in options.iter().zip(widths.iter()).enumerate() {
        let seg = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(*w, rect.height() - 6.0));
        let resp = ui.interact(seg, ui.id().with(("seg", idx, *label)), Sense::click());
        hand_cursor(ui, &resp);
        let is_sel = idx == selected;
        if is_sel {
            paint_glass(&painter, seg, 14, pal.card_hover, pal.card_border, pal);
        } else if resp.hovered() {
            painter.rect_filled(seg, CornerRadius::same(14), pal.hover);
        }
        painter.text(
            seg.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(13.0),
            if is_sel || resp.hovered() {
                pal.text
            } else {
                pal.text_secondary
            },
        );
        focus_ring(ui, &resp, seg, 14, pal);
        if resp.clicked() && !is_sel {
            clicked = Some(idx);
        }
        x += *w;
    }
    clicked
}

pub fn keycap_row(ui: &mut Ui, first: bool, keys: &str, label: &str, pal: &GlassPalette) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
    let painter = ui.painter();
    if !first {
        painter.hline(
            (rect.left() + 18.0)..=(rect.right() - 18.0),
            rect.top(),
            Stroke::new(1.0_f32, pal.divider),
        );
    }
    painter.text(
        pos2(rect.left() + 18.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        pal.text,
    );
    let galley = painter.layout_no_wrap(keys.to_owned(), FontId::monospace(12.0), pal.text_secondary);
    let cap = Rect::from_min_size(
        pos2(
            rect.right() - 18.0 - galley.size().x - 16.0,
            rect.center().y - 12.0,
        ),
        vec2(galley.size().x + 16.0, 24.0),
    );
    painter.rect_filled(cap, CornerRadius::same(6), pal.track);
    painter.rect_stroke(
        cap,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, pal.card_border),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(cap.left() + 8.0, cap.center().y - galley.size().y * 0.5),
        galley,
        pal.text_secondary,
    );
}

pub fn handle_window_resize_borders(ctx: &egui::Context, screen_rect: Rect, modal_open: bool) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized || modal_open || ctx.dragged_id().is_some() {
        return;
    }

    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };

    let border = 5.0;
    let corner = 8.0;

    let zones: [(Rect, ResizeDirection, CursorIcon); 8] = [
        (
            Rect::from_min_max(
                screen_rect.min,
                pos2(screen_rect.left() + corner, screen_rect.top() + corner),
            ),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.right() - corner, screen_rect.top()),
                pos2(screen_rect.right(), screen_rect.top() + corner),
            ),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.left(), screen_rect.bottom() - corner),
                pos2(screen_rect.left() + corner, screen_rect.bottom()),
            ),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.right() - corner, screen_rect.bottom() - corner),
                screen_rect.max,
            ),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.left() + corner, screen_rect.top()),
                pos2(screen_rect.right() - corner, screen_rect.top() + border),
            ),
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.left() + corner, screen_rect.bottom() - border),
                pos2(screen_rect.right() - corner, screen_rect.bottom()),
            ),
            ResizeDirection::South,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.left(), screen_rect.top() + corner),
                pos2(screen_rect.left() + border, screen_rect.bottom() - corner),
            ),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                pos2(screen_rect.right() - border, screen_rect.top() + corner),
                pos2(screen_rect.right(), screen_rect.bottom() - corner),
            ),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
    ];

    for (rect, dir, icon) in zones {
        if rect.contains(pos) {
            ctx.set_cursor_icon(icon);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
            break;
        }
    }
}
