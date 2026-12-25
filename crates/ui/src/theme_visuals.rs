use egui::{Color32, CornerRadius, Stroke, Visuals};
use zerta_core::{CoreError, CursorStyle, LayoutPreset, Rgb, Rgba, Theme};

/// Pre-parsed, GPU-ready `egui::Color32` color tokens for an active ZERTA [`Theme`].
#[derive(Debug, Clone)]
pub struct ResolvedVisualTheme {
    pub name: String,
    pub layout_preset: LayoutPreset,
    pub cursor_style: CursorStyle,
    pub font_main_name: String,
    pub font_light_name: String,
    pub font_mono_name: String,
    pub accent_rgb: Rgb,
    pub accent: Color32,
    pub black: Color32,
    pub light_black: Color32,
    pub grey: Color32,
    pub red: Color32,
    pub yellow: Color32,
    pub term_fg: Color32,
    pub term_bg: Color32,
    pub term_cursor: Color32,
    pub term_cursor_accent: Color32,
    pub term_selection: Color32,
    pub ansi_16: [Color32; 16],
    pub globe_base: Color32,
    pub globe_marker: Color32,
    pub globe_pin: Color32,
    pub globe_satellite: Color32,
}

impl ResolvedVisualTheme {
    /// Resolves and validates a [`Theme`] into GPU-ready [`Color32`] tokens.
    pub fn from_theme(theme: &Theme) -> Result<Self, CoreError> {
        theme.validate()?;
        let accent_rgb = theme.colors.accent();
        let accent = rgb_to_c32(accent_rgb);
        let black = rgba_to_c32(Rgba::parse(&theme.colors.black)?);
        let light_black_rgba = Rgba::parse(&theme.colors.light_black)?;
        let light_black = rgba_to_c32(light_black_rgba);
        let grey = rgba_to_c32(Rgba::parse(&theme.colors.grey)?);
        let red = match &theme.colors.red {
            Some(s) => rgba_to_c32(Rgba::parse(s)?),
            None => Color32::from_rgb(224, 82, 82),
        };
        let yellow = match &theme.colors.yellow {
            Some(s) => rgba_to_c32(Rgba::parse(s)?),
            None => Color32::from_rgb(230, 184, 106),
        };

        let term_fg = rgba_to_c32(Rgba::parse(&theme.terminal.foreground)?);
        let term_bg = rgba_to_c32(Rgba::parse(&theme.terminal.background)?);
        let term_cursor = rgba_to_c32(Rgba::parse(&theme.terminal.cursor)?);
        let term_cursor_accent = match &theme.terminal.cursor_accent {
            Some(s) => rgba_to_c32(Rgba::parse(s)?),
            None => term_cursor,
        };
        let term_selection = match &theme.terminal.selection {
            Some(s) => rgba_to_c32(Rgba::parse(s)?),
            None => Color32::from_rgba_unmultiplied(accent_rgb.r, accent_rgb.g, accent_rgb.b, 77),
        };

        let palette = theme.resolve_ansi_palette()?;
        let mut ansi_16 = [Color32::BLACK; 16];
        for (i, c) in palette.colors.iter().enumerate() {
            ansi_16[i] = rgb_to_c32(*c);
        }

        let globe_base = rgba_to_c32(Rgba::parse(&theme.globe.base)?);
        let globe_marker = rgba_to_c32(Rgba::parse(&theme.globe.marker)?);
        let globe_pin = rgba_to_c32(Rgba::parse(&theme.globe.pin)?);
        let globe_satellite = rgba_to_c32(Rgba::parse(&theme.globe.satellite)?);

        Ok(Self {
            name: theme.name.clone(),
            layout_preset: theme.layout_preset,
            cursor_style: theme.terminal.cursor_style,
            font_main_name: theme.typography.font_main.clone(),
            font_light_name: theme.typography.font_main_light.clone(),
            font_mono_name: theme.terminal.font_family.clone(),
            accent_rgb,
            accent,
            black,
            light_black,
            grey,
            red,
            yellow,
            term_fg,
            term_bg,
            term_cursor,
            term_cursor_accent,
            term_selection,
            ansi_16,
            globe_base,
            globe_marker,
            globe_pin,
            globe_satellite,
        })
    }

    /// Returns the primary theme accent color at fractional opacity `alpha` (`0.0..=1.0`).
    #[must_use]
    pub fn accent_alpha(&self, alpha: f32) -> Color32 {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_unmultiplied(self.accent_rgb.r, self.accent_rgb.g, self.accent_rgb.b, a)
    }

    /// Crisp primary text color for UI labels and values (uses high-contrast ivory/foreground
    /// instead of monochromatic accent wash).
    #[must_use]
    pub const fn text_primary(&self) -> Color32 {
        self.term_fg
    }

    /// Secondary/muted UI text color at fractional opacity `alpha`.
    #[must_use]
    pub fn text_muted(&self, alpha: f32) -> Color32 {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_unmultiplied(self.term_fg.r(), self.term_fg.g(), self.term_fg.b(), a)
    }

    /// Deep matte panel background slightly lifted above the canvas obsidian (`light_black`).
    #[must_use]
    pub fn panel_surface(&self) -> Color32 {
        lerp_color(self.light_black, self.grey, 0.24)
    }

    /// Elevated surface tint for top bar, active tabs, pills, and floating modals.
    #[must_use]
    pub fn panel_elevated(&self) -> Color32 {
        lerp_color(self.light_black, self.grey, 0.42)
    }

    /// Subtle architectural hairline border for resting panels.
    #[must_use]
    pub fn border_subtle(&self) -> Color32 {
        let mixed = lerp_color(self.grey, self.accent, 0.22);
        Color32::from_rgba_unmultiplied(mixed.r(), mixed.g(), mixed.b(), 155)
    }

    /// Healthy / offline-safe semantic green from the active theme's ANSI palette.
    #[must_use]
    pub const fn status_ok(&self) -> Color32 {
        self.ansi_16[2]
    }

    /// Applies this VERDAMT Obsidian dark theme to `egui::Context` global visuals.
    pub fn apply_to_egui(&self, ctx: &egui::Context) {
        let mut visuals = Visuals::dark();

        let surface = self.panel_surface();
        let elevated = self.panel_elevated();
        let text = self.text_primary();
        let border = self.border_subtle();

        visuals.override_text_color = Some(text);
        visuals.panel_fill = self.light_black;
        visuals.window_fill = surface;
        visuals.extreme_bg_color = self.black;
        visuals.faint_bg_color = self.accent_alpha(0.07);
        visuals.window_corner_radius = CornerRadius::same(4);
        visuals.window_stroke = Stroke::new(1.0, self.accent_alpha(0.55));
        visuals.selection.bg_fill = self.accent_alpha(0.32);
        visuals.selection.stroke = Stroke::new(1.0, self.accent);

        visuals.widgets.noninteractive.bg_fill = surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(3);

        visuals.widgets.inactive.bg_fill = elevated;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.2, text);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(3);

        visuals.widgets.hovered.bg_fill = self.accent_alpha(0.22);
        visuals.widgets.hovered.weak_bg_fill = self.accent_alpha(0.16);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, text);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(3);

        visuals.widgets.active.bg_fill = self.accent;
        visuals.widgets.active.weak_bg_fill = self.accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.2, self.light_black);
        visuals.widgets.active.corner_radius = CornerRadius::same(3);

        ctx.set_visuals(visuals);

        ctx.global_style_mut(|style| {
            style.spacing.scroll.bar_width = 6.0;
            style.spacing.scroll.floating = true;
            style.spacing.scroll.bar_inner_margin = 2.0;
            style.spacing.scroll.bar_outer_margin = 1.0;
            style.spacing.scroll.handle_min_length = 24.0;
        });
    }
}

#[must_use]
const fn rgb_to_c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

#[must_use]
fn rgba_to_c32(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

#[must_use]
fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use zerta_configuration::{list_builtin_themes, load_builtin_theme};

    fn relative_luminance(c: Color32) -> f64 {
        let linear = |channel: u8| -> f64 {
            let s = f64::from(channel) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    fn contrast_ratio(a: Color32, b: Color32) -> f64 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn resolves_all_5_curated_builtin_themes_to_visual_tokens() {
        let names = list_builtin_themes();
        assert_eq!(names.len(), 5);
        for name in names {
            let theme = load_builtin_theme(name).unwrap();
            let resolved = ResolvedVisualTheme::from_theme(&theme).unwrap();
            assert_eq!(resolved.name, *name);
            assert_ne!(resolved.panel_surface(), resolved.accent);
            // All 5 curated VERDAMT themes are dark obsidian surfaces with WCAG AAA terminal contrast
            let bg_luma = 0.299 * f32::from(resolved.light_black.r())
                + 0.587 * f32::from(resolved.light_black.g())
                + 0.114 * f32::from(resolved.light_black.b());
            assert!(
                bg_luma < 64.0,
                "theme {name} background luminance too high: {bg_luma}"
            );
            let cr = contrast_ratio(resolved.term_fg, resolved.term_bg);
            assert!(
                cr >= 7.0,
                "theme {name} terminal contrast below WCAG AAA (7.0): {cr:.2}"
            );
        }
    }
}
