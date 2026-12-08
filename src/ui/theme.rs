use egui::{Color32, CornerRadius, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub is_dark: bool,
    pub shell_bg: Color32,
    pub rail_bg: Color32,
    pub sidebar_bg: Color32,
    pub canvas_bg: Color32,
    pub card_bg: Color32,
    pub pill_bg: Color32,
    pub pill_hover_bg: Color32,
    pub border_outer: Color32,
    pub border_glass: Color32,
    pub border_specular: Color32,
    pub ambient_top_right: Color32,
    pub ambient_bottom_left: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_border: Color32,
    pub safe_fg: Color32,
    pub safe_bg: Color32,
    pub warn_fg: Color32,
    pub warn_bg: Color32,
    pub danger_fg: Color32,
    pub danger_bg: Color32,
    pub danger_hover_bg: Color32,
    pub toggle_off_bg: Color32,
    pub toggle_off_hover_bg: Color32,
    pub toggle_knob: Color32,
    pub input_bg: Color32,
}

impl GlassPalette {
    pub fn build(is_dark: bool, dwm_active: bool) -> Self {
        if is_dark {
            let shell_alpha = if dwm_active { 172 } else { 255 };
            let canvas_alpha = if dwm_active { 188 } else { 255 };
            let card_alpha = if dwm_active { 145 } else { 235 };
            Self {
                is_dark: true,
                shell_bg: Color32::from_rgba_unmultiplied(15, 14, 24, shell_alpha),
                rail_bg: Color32::from_rgba_unmultiplied(12, 11, 20, shell_alpha.saturating_add(16)),
                sidebar_bg: Color32::from_rgba_unmultiplied(17, 16, 28, shell_alpha.saturating_add(8)),
                canvas_bg: Color32::from_rgba_unmultiplied(20, 19, 32, canvas_alpha),
                card_bg: Color32::from_rgba_unmultiplied(28, 27, 44, card_alpha),
                pill_bg: Color32::from_rgba_unmultiplied(28, 27, 46, 175),
                pill_hover_bg: Color32::from_rgba_unmultiplied(44, 42, 70, 220),
                border_outer: Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                border_glass: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                border_specular: Color32::from_rgba_unmultiplied(255, 255, 255, 68),
                ambient_top_right: Color32::from_rgba_unmultiplied(146, 84, 196, 34),
                ambient_bottom_left: Color32::from_rgba_unmultiplied(72, 128, 224, 26),
                text_primary: Color32::from_rgb(242, 244, 252),
                text_secondary: Color32::from_rgb(176, 180, 202),
                text_muted: Color32::from_rgb(122, 126, 152),
                accent: Color32::from_rgb(124, 158, 255),
                accent_hover: Color32::from_rgb(148, 176, 255),
                accent_soft: Color32::from_rgba_unmultiplied(124, 158, 255, 42),
                accent_border: Color32::from_rgba_unmultiplied(148, 178, 255, 110),
                safe_fg: Color32::from_rgb(106, 214, 166),
                safe_bg: Color32::from_rgba_unmultiplied(72, 188, 138, 36),
                warn_fg: Color32::from_rgb(246, 196, 102),
                warn_bg: Color32::from_rgba_unmultiplied(238, 176, 72, 38),
                danger_fg: Color32::from_rgb(246, 124, 138),
                danger_bg: Color32::from_rgba_unmultiplied(230, 88, 106, 40),
                danger_hover_bg: Color32::from_rgba_unmultiplied(230, 88, 106, 82),
                toggle_off_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                toggle_off_hover_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 52),
                toggle_knob: Color32::from_rgb(248, 250, 255),
                input_bg: Color32::from_rgba_unmultiplied(12, 12, 22, 175),
            }
        } else {
            let shell_alpha = if dwm_active { 186 } else { 255 };
            let canvas_alpha = if dwm_active { 210 } else { 255 };
            let card_alpha = if dwm_active { 196 } else { 255 };
            Self {
                is_dark: false,
                shell_bg: Color32::from_rgba_unmultiplied(238, 241, 248, shell_alpha),
                rail_bg: Color32::from_rgba_unmultiplied(230, 234, 244, shell_alpha.saturating_add(10)),
                sidebar_bg: Color32::from_rgba_unmultiplied(235, 239, 248, shell_alpha.saturating_add(6)),
                canvas_bg: Color32::from_rgba_unmultiplied(248, 249, 253, canvas_alpha),
                card_bg: Color32::from_rgba_unmultiplied(255, 255, 255, card_alpha),
                pill_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 198),
                pill_hover_bg: Color32::from_rgba_unmultiplied(240, 244, 255, 244),
                border_outer: Color32::from_rgba_unmultiplied(18, 24, 42, 32),
                border_glass: Color32::from_rgba_unmultiplied(18, 24, 42, 24),
                border_specular: Color32::from_rgba_unmultiplied(255, 255, 255, 220),
                ambient_top_right: Color32::from_rgba_unmultiplied(166, 134, 236, 26),
                ambient_bottom_left: Color32::from_rgba_unmultiplied(112, 168, 246, 24),
                text_primary: Color32::from_rgb(24, 28, 42),
                text_secondary: Color32::from_rgb(82, 88, 112),
                text_muted: Color32::from_rgb(128, 134, 156),
                accent: Color32::from_rgb(66, 106, 226),
                accent_hover: Color32::from_rgb(48, 88, 210),
                accent_soft: Color32::from_rgba_unmultiplied(66, 106, 226, 28),
                accent_border: Color32::from_rgba_unmultiplied(66, 106, 226, 95),
                safe_fg: Color32::from_rgb(24, 138, 92),
                safe_bg: Color32::from_rgba_unmultiplied(24, 158, 104, 28),
                warn_fg: Color32::from_rgb(176, 112, 16),
                warn_bg: Color32::from_rgba_unmultiplied(214, 146, 28, 30),
                danger_fg: Color32::from_rgb(198, 46, 66),
                danger_bg: Color32::from_rgba_unmultiplied(214, 58, 76, 28),
                danger_hover_bg: Color32::from_rgba_unmultiplied(214, 58, 76, 60),
                toggle_off_bg: Color32::from_rgba_unmultiplied(24, 30, 48, 42),
                toggle_off_hover_bg: Color32::from_rgba_unmultiplied(24, 30, 48, 64),
                toggle_knob: Color32::from_rgb(255, 255, 255),
                input_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 220),
            }
        }
    }

    pub fn apply_to_egui(&self, ctx: &egui::Context) {
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.window_fill = Color32::TRANSPARENT;
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.noninteractive.bg_fill = self.card_bg;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
        visuals.widgets.inactive.bg_fill = self.pill_bg;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border_glass);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
        visuals.widgets.hovered.bg_fill = self.pill_hover_bg;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent_border);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
        visuals.widgets.active.bg_fill = self.accent_soft;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.active.corner_radius = CornerRadius::same(10);
        visuals.extreme_bg_color = self.input_bg;

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        ctx.set_style(style);
    }
}
