use crate::tweaks::Category;
use crate::ui::theme::GlassPalette;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontId, Pos2, Rect, ResizeDirection,
    Response, Sense, Stroke, StrokeKind, Ui, ViewportCommand,
};

pub fn paint_brand_mark(painter: &egui::Painter, center: Pos2, radius: f32, pal: &GlassPalette) {
    let outer_stroke = Stroke::new(1.6, pal.accent);
    let inner_stroke = Stroke::new(1.3, pal.border_specular);
    painter.circle_filled(center, radius, pal.accent_soft);
    painter.circle_stroke(center, radius, outer_stroke);
    painter.circle_stroke(center, radius * 0.56, inner_stroke);

    let step = std::f32::consts::TAU / 6.0;
    for i in 0..6 {
        let angle = (i as f32) * step - std::f32::consts::FRAC_PI_2;
        let dot_pos = pos2(
            center.x + angle.cos() * (radius * 0.78),
            center.y + angle.sin() * (radius * 0.78),
        );
        painter.circle_filled(dot_pos, radius * 0.11, pal.text_primary);
    }
}

pub fn paint_category_icon(
    painter: &egui::Painter,
    center: Pos2,
    r: f32,
    cat: Category,
    color: Color32,
) {
    let stroke = Stroke::new(1.5, color);
    match cat {
        Category::Overview => {
            let pts = [
                pos2(center.x, center.y - r),
                pos2(center.x + r * 0.32, center.y - r * 0.32),
                pos2(center.x + r, center.y),
                pos2(center.x + r * 0.32, center.y + r * 0.32),
                pos2(center.x, center.y + r),
                pos2(center.x - r * 0.32, center.y + r * 0.32),
                pos2(center.x - r, center.y),
                pos2(center.x - r * 0.32, center.y - r * 0.32),
            ];
            for i in 0..pts.len() {
                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
            }
        }
        Category::AiCopilot => {
            painter.circle_stroke(center, r * 0.85, stroke);
            painter.circle_filled(center, r * 0.25, color);
            painter.line_segment(
                [
                    pos2(center.x - r * 0.45, center.y - r * 0.45),
                    pos2(center.x + r * 0.45, center.y + r * 0.45),
                ],
                stroke,
            );
        }
        Category::WindowsUpdate => {
            let rect = Rect::from_center_size(center, vec2(r * 1.5, r * 1.5));
            painter.rect_stroke(rect, CornerRadius::same(4), stroke, StrokeKind::Middle);
            painter.line_segment(
                [
                    pos2(center.x, center.y + r * 0.35),
                    pos2(center.x, center.y - r * 0.38),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x - r * 0.32, center.y - r * 0.08),
                    pos2(center.x, center.y - r * 0.38),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x + r * 0.32, center.y - r * 0.08),
                    pos2(center.x, center.y - r * 0.38),
                ],
                stroke,
            );
        }
        Category::Privacy => {
            let pts = [
                pos2(center.x, center.y - r * 0.95),
                pos2(center.x + r * 0.82, center.y - r * 0.45),
                pos2(center.x + r * 0.66, center.y + r * 0.45),
                pos2(center.x, center.y + r * 0.98),
                pos2(center.x - r * 0.66, center.y + r * 0.45),
                pos2(center.x - r * 0.82, center.y - r * 0.45),
            ];
            for i in 0..pts.len() {
                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
            }
        }
        Category::DebloatUi => {
            let w = r * 0.72;
            let gap = r * 0.14;
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let c = pos2(
                    center.x + dx * (w * 0.5 + gap),
                    center.y + dy * (w * 0.5 + gap),
                );
                let box_rect = Rect::from_center_size(c, vec2(w, w));
                painter.rect_stroke(box_rect, CornerRadius::same(2), stroke, StrokeKind::Middle);
            }
        }
        Category::Performance => {
            painter.line_segment(
                [
                    pos2(center.x + r * 0.15, center.y - r * 0.95),
                    pos2(center.x - r * 0.55, center.y + r * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x - r * 0.55, center.y + r * 0.08),
                    pos2(center.x + r * 0.12, center.y + r * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x + r * 0.12, center.y + r * 0.08),
                    pos2(center.x - r * 0.18, center.y + r * 0.95),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x - r * 0.18, center.y + r * 0.95),
                    pos2(center.x + r * 0.55, center.y - r * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x + r * 0.55, center.y - r * 0.08),
                    pos2(center.x - r * 0.10, center.y - r * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x - r * 0.10, center.y - r * 0.08),
                    pos2(center.x + r * 0.15, center.y - r * 0.95),
                ],
                stroke,
            );
        }
        Category::Maintenance => {
            let rect = Rect::from_center_size(center, vec2(r * 1.6, r * 1.15));
            painter.rect_stroke(rect, CornerRadius::same(3), stroke, StrokeKind::Middle);
            painter.line_segment(
                [
                    pos2(rect.left() + 2.0, center.y + r * 0.15),
                    pos2(rect.right() - 2.0, center.y + r * 0.15),
                ],
                stroke,
            );
            painter.circle_filled(pos2(rect.right() - r * 0.38, center.y + r * 0.36), 1.4, color);
        }
        Category::Network => {
            painter.circle_stroke(center, r * 0.88, stroke);
            painter.line_segment(
                [
                    pos2(center.x - r * 0.85, center.y),
                    pos2(center.x + r * 0.85, center.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(center.x, center.y - r * 0.85),
                    pos2(center.x, center.y + r * 0.85),
                ],
                stroke,
            );
        }
    }
}

pub fn paint_ambient_glass(painter: &egui::Painter, rect: Rect, radius: u8, pal: &GlassPalette) {
    painter.rect_filled(rect, CornerRadius::same(radius), pal.canvas_bg);

    let tr = pos2(rect.right() - 60.0, rect.top() + 50.0);
    let bl = pos2(rect.left() + 80.0, rect.bottom() - 60.0);
    painter.circle_filled(tr, 175.0, pal.ambient_top_right);
    painter.circle_filled(bl, 160.0, pal.ambient_bottom_left);

    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, pal.border_glass),
        StrokeKind::Inside,
    );

    let top_shine_left = pos2(rect.left() + (radius as f32), rect.top() + 1.0);
    let top_shine_right = pos2(rect.right() - (radius as f32), rect.top() + 1.0);
    if top_shine_right.x > top_shine_left.x {
        painter.line_segment(
            [top_shine_left, top_shine_right],
            Stroke::new(1.0, pal.border_specular),
        );
    }
}

pub fn glass_card<R>(
    ui: &mut Ui,
    pal: &GlassPalette,
    radius: u8,
    padding: egui::Margin,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let frame = egui::Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0, pal.border_glass))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(padding);

    let inner = frame.show(ui, add_contents);
    let rect = inner.response.rect;
    let shine_left = pos2(rect.left() + (radius as f32), rect.top() + 1.0);
    let shine_right = pos2(rect.right() - (radius as f32), rect.top() + 1.0);
    if shine_right.x > shine_left.x {
        ui.painter().line_segment(
            [shine_left, shine_right],
            Stroke::new(1.0, pal.border_specular.gamma_multiply(0.45)),
        );
    }
    inner
}

pub fn pill_toggle(ui: &mut Ui, on: bool, enabled: bool, pal: &GlassPalette) -> Response {
    let desired_size = vec2(44.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(
        desired_size,
        if enabled { Sense::click() } else { Sense::hover() },
    );

    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let how_on = ui.ctx().animate_bool(response.id, on);
    let radius = rect.height() * 0.5;
    let bg = if on {
        if response.hovered() && enabled {
            pal.accent_hover
        } else {
            pal.accent
        }
    } else if response.hovered() && enabled {
        pal.toggle_off_hover_bg
    } else {
        pal.toggle_off_bg
    };

    let bg_final = if enabled { bg } else { bg.gamma_multiply(0.45) };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(radius as u8), bg_final);
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius as u8),
        Stroke::new(1.0, if on { pal.accent_border } else { pal.border_glass }),
        StrokeKind::Inside,
    );

    let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let knob_center = pos2(knob_x, rect.center().y);
    painter.circle_filled(
        knob_center,
        radius - 3.2,
        if enabled {
            pal.toggle_knob
        } else {
            pal.toggle_knob.gamma_multiply(0.6)
        },
    );

    response
}

pub fn glass_pill_chip(
    ui: &mut Ui,
    label: &str,
    dot_color: Color32,
    pal: &GlassPalette,
    enabled: bool,
) -> Response {
    let font = FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, pal.text_primary);
    let size = vec2(galley.size().x + 36.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled { Sense::click() } else { Sense::hover() },
    );

    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let fill = if response.hovered() && enabled {
        pal.pill_hover_bg
    } else {
        pal.pill_bg
    };
    let border = if response.hovered() && enabled {
        pal.accent_border
    } else {
        pal.border_glass
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(17), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(17),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );

    let dot_center = pos2(rect.left() + 15.0, rect.center().y);
    painter.circle_filled(dot_center, 4.0, dot_color);

    let text_pos = pos2(rect.left() + 26.0, rect.center().y - galley.size().y * 0.5);
    let text_color = if enabled { pal.text_primary } else { pal.text_muted };
    painter.galley(text_pos, galley, text_color);

    response
}

pub fn glass_button(
    ui: &mut Ui,
    label: &str,
    primary: bool,
    pal: &GlassPalette,
    enabled: bool,
) -> Response {
    let font = FontId::proportional(12.5);
    let fg = if !enabled {
        pal.text_muted
    } else if primary {
        if pal.is_dark {
            Color32::from_rgb(16, 18, 28)
        } else {
            Color32::WHITE
        }
    } else {
        pal.text_primary
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let size = vec2((galley.size().x + 22.0).max(70.0), 29.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled { Sense::click() } else { Sense::hover() },
    );

    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let fill = if !enabled {
        pal.pill_bg.gamma_multiply(0.5)
    } else if primary {
        if response.hovered() {
            pal.accent_hover
        } else {
            pal.accent
        }
    } else if response.hovered() {
        pal.pill_hover_bg
    } else {
        pal.pill_bg
    };

    let border = if primary {
        pal.accent_border
    } else if response.hovered() && enabled {
        pal.accent_border
    } else {
        pal.border_glass
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );

    let text_pos = pos2(
        rect.center().x - galley.size().x * 0.5,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(text_pos, galley, fg);

    response
}

pub fn badge_pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    let font = FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = vec2(galley.size().x + 14.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );
}

pub fn window_control_btn(ui: &mut Ui, kind: u8, pal: &GlassPalette) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 24.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let bg = if response.hovered() {
        if kind == 2 {
            pal.danger_hover_bg
        } else {
            pal.pill_hover_bg
        }
    } else {
        Color32::TRANSPARENT
    };

    let fg = if response.hovered() && kind == 2 {
        pal.danger_fg
    } else {
        pal.text_secondary
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), bg);

    let c = rect.center();
    let stroke = Stroke::new(1.3, fg);
    match kind {
        0 => {
            painter.line_segment([pos2(c.x - 5.0, c.y + 1.0), pos2(c.x + 5.0, c.y + 1.0)], stroke);
        }
        1 => {
            let box_r = Rect::from_center_size(c, vec2(9.0, 9.0));
            painter.rect_stroke(box_r, CornerRadius::same(2), stroke, StrokeKind::Middle);
        }
        _ => {
            painter.line_segment([pos2(c.x - 4.5, c.y - 4.5), pos2(c.x + 4.5, c.y + 4.5)], stroke);
            painter.line_segment([pos2(c.x + 4.5, c.y - 4.5), pos2(c.x - 4.5, c.y + 4.5)], stroke);
        }
    }

    response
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

pub fn paint_rail_button(
    ui: &mut Ui,
    cat: Category,
    active: bool,
    badge_count: usize,
    tooltip: &str,
    pal: &GlassPalette,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let painter = ui.painter();
    let center = rect.center();
    let radius = 18.0;

    if active {
        painter.circle_filled(center, radius, pal.accent_soft);
        painter.circle_stroke(center, radius, Stroke::new(1.2, pal.accent_border));
    } else if response.hovered() {
        painter.circle_filled(center, radius, pal.pill_hover_bg);
        painter.circle_stroke(center, radius, Stroke::new(1.0, pal.border_glass));
    }

    let icon_color = if active { pal.text_primary } else { pal.text_secondary };
    paint_category_icon(painter, center, 8.0, cat, icon_color);

    if badge_count > 0 && cat != Category::Overview {
        let b_center = pos2(rect.right() - 7.0, rect.top() + 8.0);
        painter.circle_filled(b_center, 7.5, pal.accent);
        painter.text(
            b_center,
            Align2::CENTER_CENTER,
            badge_count.to_string(),
            FontId::proportional(9.5),
            if pal.is_dark {
                Color32::from_rgb(16, 18, 28)
            } else {
                Color32::WHITE
            },
        );
    }

    response.on_hover_text(tooltip)
}
