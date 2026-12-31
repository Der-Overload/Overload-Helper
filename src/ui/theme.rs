use egui::{Color32, CornerRadius, Shadow, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub canvas: Color32,
    pub rail: Color32,
    pub surface_border: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub card_border: Color32,
    pub divider: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub track: Color32,
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub warn: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub close_hover: Color32,
    pub toggle_off_border: Color32,
    pub toggle_off_knob: Color32,
    pub popup: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
}

impl Palette {
    pub fn build(is_dark: bool) -> Self {
        if is_dark {
            Self {
                is_dark,
                canvas: Color32::from_rgb(21, 23, 27),
                rail: Color32::from_rgb(16, 18, 22),
                surface_border: Color32::from_rgb(42, 45, 52),
                card: Color32::from_rgb(28, 31, 37),
                card_hover: Color32::from_rgb(36, 40, 50),
                card_border: Color32::from_rgb(48, 52, 61),
                divider: Color32::from_rgb(42, 46, 54),
                hover: Color32::from_rgb(38, 43, 53),
                selected: Color32::from_rgb(34, 48, 69),
                track: Color32::from_rgb(41, 46, 56),
                text: Color32::from_rgb(240, 242, 247),
                text_secondary: Color32::from_rgb(184, 192, 206),
                text_muted: Color32::from_rgb(149, 159, 177),
                accent: Color32::from_rgb(145, 189, 255),
                accent_hover: Color32::from_rgb(173, 208, 255),
                on_accent: Color32::from_rgb(13, 33, 62),
                warn: Color32::from_rgb(242, 195, 132),
                success: Color32::from_rgb(135, 212, 181),
                danger: Color32::from_rgb(255, 150, 156),
                close_hover: Color32::from_rgb(189, 50, 70),
                toggle_off_border: Color32::from_rgb(96, 107, 124),
                toggle_off_knob: Color32::from_rgb(179, 191, 208),
                popup: Color32::from_rgb(32, 36, 44),
                overlay: Color32::from_black_alpha(166),
                shadow: Color32::from_black_alpha(94),
            }
        } else {
            Self {
                is_dark,
                canvas: Color32::from_rgb(244, 246, 250),
                rail: Color32::from_rgb(251, 252, 254),
                surface_border: Color32::from_rgb(223, 228, 236),
                card: Color32::from_rgb(255, 255, 255),
                card_hover: Color32::from_rgb(240, 245, 252),
                card_border: Color32::from_rgb(220, 226, 235),
                divider: Color32::from_rgb(229, 233, 240),
                hover: Color32::from_rgb(234, 240, 248),
                selected: Color32::from_rgb(220, 234, 255),
                track: Color32::from_rgb(237, 241, 248),
                text: Color32::from_rgb(20, 31, 50),
                text_secondary: Color32::from_rgb(67, 81, 102),
                text_muted: Color32::from_rgb(88, 105, 127),
                accent: Color32::from_rgb(34, 94, 188),
                accent_hover: Color32::from_rgb(23, 77, 158),
                on_accent: Color32::from_rgb(255, 255, 255),
                warn: Color32::from_rgb(135, 81, 0),
                success: Color32::from_rgb(17, 104, 73),
                danger: Color32::from_rgb(177, 42, 62),
                close_hover: Color32::from_rgb(189, 50, 70),
                toggle_off_border: Color32::from_rgb(151, 163, 180),
                toggle_off_knob: Color32::from_rgb(98, 114, 133),
                popup: Color32::from_rgb(255, 255, 255),
                overlay: Color32::from_black_alpha(80),
                shadow: Color32::from_black_alpha(36),
            }
        }
    }

    pub fn apply_to_egui(&self, ctx: &egui::Context) {
        ctx.set_theme(if self.is_dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.override_text_color = Some(self.text);
        visuals.panel_fill = self.canvas;
        visuals.window_fill = self.popup;
        visuals.window_stroke = Stroke::new(1.0_f32, self.card_border);
        visuals.window_corner_radius = CornerRadius::same(12);
        visuals.menu_corner_radius = CornerRadius::same(10);
        visuals.window_shadow = Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: self.shadow,
        };
        visuals.popup_shadow = Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: self.shadow,
        };
        visuals.extreme_bg_color = self.popup;
        visuals.faint_bg_color = self.card;
        visuals.selection.bg_fill = self.accent.gamma_multiply(0.35);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.text);
        visuals.text_cursor.stroke = Stroke::new(1.5_f32, self.text);
        visuals.hyperlink_color = self.accent;
        visuals.warn_fg_color = self.warn;
        visuals.error_fg_color = self.danger;

        visuals.widgets.noninteractive.bg_fill = self.card;
        visuals.widgets.noninteractive.weak_bg_fill = self.card;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.divider);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_secondary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

        for (w, fill) in [
            (&mut visuals.widgets.inactive, self.card),
            (&mut visuals.widgets.hovered, self.card_hover),
            (&mut visuals.widgets.active, self.selected),
            (&mut visuals.widgets.open, self.card_hover),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0_f32, self.card_border);
            w.fg_stroke = Stroke::new(1.0_f32, self.text);
            w.corner_radius = CornerRadius::same(8);
            w.expansion = 0.0;
        }

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.animation_time = 0.15;
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_inner_margin = 4.0;
        style.spacing.scroll.bar_outer_margin = 2.0;
        style.interaction.tooltip_delay = 0.28;
        ctx.set_style(style);
    }
}
