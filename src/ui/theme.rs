use egui::{Color32, CornerRadius, Shadow, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub is_dark: bool,
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    pub surface: Color32,
    pub surface_border: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub card_border: Color32,
    pub rim_top: Color32,
    pub rim_bottom: Color32,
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
    pub overlay: Color32,
    pub popup: Color32,
    pub shadow: Color32,
}

fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}

fn black(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(0, 0, 0, a)
}

impl GlassPalette {
    pub fn build(is_dark: bool) -> Self {
        if is_dark {
            Self {
                is_dark: true,
                bg_top: Color32::from_rgb(18, 18, 21),
                bg_bottom: Color32::from_rgb(11, 11, 13),
                surface: white(7),
                surface_border: white(16),
                card: white(9),
                card_hover: white(15),
                card_border: white(13),
                rim_top: white(46),
                rim_bottom: white(5),
                divider: white(11),
                hover: white(10),
                selected: white(16),
                track: white(8),
                text: Color32::from_rgb(237, 237, 240),
                text_secondary: Color32::from_rgb(160, 160, 169),
                text_muted: Color32::from_rgb(112, 112, 121),
                accent: Color32::from_rgb(255, 35, 60),
                accent_hover: Color32::from_rgb(255, 74, 95),
                on_accent: Color32::WHITE,
                warn: Color32::from_rgb(238, 176, 74),
                success: Color32::from_rgb(76, 200, 134),
                danger: Color32::from_rgb(255, 96, 112),
                close_hover: Color32::from_rgb(196, 43, 28),
                toggle_off_border: Color32::from_rgb(148, 148, 156),
                toggle_off_knob: Color32::from_rgb(206, 206, 211),
                overlay: black(150),
                popup: Color32::from_rgb(29, 29, 33),
                shadow: black(120),
            }
        } else {
            Self {
                is_dark: false,
                bg_top: Color32::from_rgb(246, 246, 248),
                bg_bottom: Color32::from_rgb(236, 236, 240),
                surface: white(150),
                surface_border: black(16),
                card: white(200),
                card_hover: white(250),
                card_border: black(13),
                rim_top: white(255),
                rim_bottom: black(10),
                divider: black(14),
                hover: black(10),
                selected: black(15),
                track: black(8),
                text: Color32::from_rgb(22, 22, 26),
                text_secondary: Color32::from_rgb(86, 86, 96),
                text_muted: Color32::from_rgb(136, 136, 146),
                accent: Color32::from_rgb(226, 20, 48),
                accent_hover: Color32::from_rgb(204, 14, 40),
                on_accent: Color32::WHITE,
                warn: Color32::from_rgb(170, 104, 8),
                success: Color32::from_rgb(18, 138, 78),
                danger: Color32::from_rgb(200, 30, 50),
                close_hover: Color32::from_rgb(196, 43, 28),
                toggle_off_border: Color32::from_rgb(112, 112, 120),
                toggle_off_knob: Color32::from_rgb(92, 92, 100),
                overlay: black(90),
                popup: Color32::from_rgb(252, 252, 253),
                shadow: black(46),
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
        visuals.panel_fill = self.bg_bottom;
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
        visuals.hyperlink_color = self.text;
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
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_inner_margin = 4.0;
        style.spacing.scroll.bar_outer_margin = 2.0;
        style.interaction.tooltip_delay = 0.35;
        ctx.set_style(style);
    }
}
