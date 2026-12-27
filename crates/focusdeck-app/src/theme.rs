//! FocusDeck Studio × Orca Design System — Exact Monochrome Carbon & Paper Tokens.
//!
//! Aligned 1:1 with stablyai/orca (`src/renderer/src/assets/main.css` & desktop shell):
//! - App-rail shell frame (`#1C1C1C` dark / `#F5F5F5` light) wraps a floating rounded workspace card (`#121212` / `#FFFFFF`)
//! - Zero unnecessary blue button clutter: high-contrast monochrome primary (`#E5E5E5` on `#141414` / `#171717` on `#FAFAFA`)
//! - Semantic colors reserved strictly for status dots, diff gutters, and micro-pills (green pass, amber working, orange question, red danger)

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
use std::fs;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,

    // Orca App-Rail Shell Hierarchy
    pub shell: Color32,          // Outer app-rail, sidebar, right inspector, bottom status
    pub canvas: Color32,         // Floating workspace matte canvas (#121212 / #FFFFFF)
    pub tab_strip: Color32,      // 36px pane tab strip (#171717 / #F8F8F8)
    pub card: Color32,           // Subtle inner card / composer (#1A1A1A / #FFFFFF)
    pub card_elevated: Color32,  // Active tab pill / user bubble / secondary button (#262626 / #F2F2F2)
    pub card_selected: Color32,  // Selected sidebar row (#2B2B2B / #E8E8E8)
    pub input_bg: Color32,       // Recessed search / input well (#222222 / #EFEFEF)
    pub hover_bg: Color32,       // Subtle row hover (#252525 / #EBEBEB)

    // Hairline Borders (Orca 7% white / #E5E5E5 light)
    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,

    // Typography Hierarchy (High-contrast neutral ink)
    pub fg: Color32,             // Primary ink (#EFEFEF / #0A0A0A)
    pub fg_muted: Color32,       // Secondary ink (#A3A3A3 / #5C5C5C)
    pub fg_subtle: Color32,      // Tertiary metadata & line numbers (#6E6E6E / #8C8C8C)

    // Orca Monochrome Primary CTA
    pub primary_bg: Color32,     // #E5E5E5 (dark) / #171717 (light)
    pub primary_fg: Color32,     // #141414 (dark) / #FAFAFA (light)
    pub primary_hover: Color32,

    // Restrained Semantic Accents (dots, diff, badges)
    pub accent: Color32,         // Subtle focus / unread / AI note (#60A5FA / #2563EB)
    pub accent_surface: Color32,
    #[allow(dead_code)]
    pub accent_border: Color32,
    pub accent_fg: Color32,

    pub success: Color32,        // #22C55E / #16A34A
    pub success_surface: Color32,
    pub success_fg: Color32,

    pub warning: Color32,        // #EAB308 / #D97706 (Orca working amber)
    pub warning_surface: Color32,
    pub warning_fg: Color32,

    pub orange: Color32,         // #F97316 (Orca agent-question / Needs you)
    pub orange_surface: Color32,
    pub orange_fg: Color32,

    pub danger: Color32,         // #EF4444 / #DC2626
    pub danger_surface: Color32,
    pub danger_fg: Color32,

    pub purple_surface: Color32,
    pub purple_fg: Color32,

    // Orca Exact Diff Gutters (olive-green add, deep crimson del)
    pub diff_add_bg: Color32,
    pub diff_add_fg: Color32,
    pub diff_del_bg: Color32,
    pub diff_del_fg: Color32,
    pub diff_hunk_bg: Color32,
    pub diff_hunk_fg: Color32,
}

impl Palette {
    /// 「胡桃木 · Matte Walnut & Terracotta Clay」— Restrained Human-Crafted Warm Dark Theme
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell: Color32::from_rgb(27, 23, 20),          // #1B1714 natural matte walnut shell
            canvas: Color32::from_rgb(21, 18, 16),         // #151210 warm matte charcoal-brown canvas
            tab_strip: Color32::from_rgb(25, 21, 18),      // #191512 quiet smoked oak
            card: Color32::from_rgb(31, 26, 22),           // #1F1A16 subtle warm timber card
            card_elevated: Color32::from_rgb(39, 33, 28),  // #27211C tactile surface
            card_selected: Color32::from_rgb(46, 38, 32),  // #2E2620 calm active selection
            input_bg: Color32::from_rgb(33, 28, 24),       // #211C18 recessed well
            hover_bg: Color32::from_rgb(37, 31, 26),       // #251F1A quiet hover

            border: Color32::from_rgb(48, 40, 34),         // #302822 delicate warm hairline
            border_strong: Color32::from_rgb(68, 56, 47),  // #44382F interactive outline
            divider: Color32::from_rgb(40, 33, 28),        // #28211C pane seam

            fg: Color32::from_rgb(238, 230, 220),          // #EEE6DC natural warm cream ink
            fg_muted: Color32::from_rgb(168, 154, 140),    // #A89A8C calm sandstone
            fg_subtle: Color32::from_rgb(118, 105, 94),    // #76695E quiet metadata

            primary_bg: Color32::from_rgb(204, 114, 72),   // #CC7248 natural matte terracotta clay (zero neon!)
            primary_fg: Color32::from_rgb(250, 245, 240),  // #FAF5F0 crisp warm ivory
            primary_hover: Color32::from_rgb(220, 130, 86),

            accent: Color32::from_rgb(204, 136, 88),       // #CC8858 muted copper
            accent_surface: Color32::from_rgb(43, 32, 24),
            accent_border: Color32::from_rgb(104, 72, 48),
            accent_fg: Color32::from_rgb(228, 174, 132),

            success: Color32::from_rgb(104, 168, 124),     // #68A87C muted sage
            success_surface: Color32::from_rgb(27, 38, 30),
            success_fg: Color32::from_rgb(142, 200, 158),

            warning: Color32::from_rgb(218, 168, 86),      // #DAA856 muted ochre
            warning_surface: Color32::from_rgb(46, 37, 22),
            warning_fg: Color32::from_rgb(232, 192, 118),

            orange: Color32::from_rgb(212, 118, 72),
            orange_surface: Color32::from_rgb(48, 31, 22),
            orange_fg: Color32::from_rgb(232, 162, 122),

            danger: Color32::from_rgb(204, 102, 88),       // #CC6658 muted clay red
            danger_surface: Color32::from_rgb(48, 27, 24),
            danger_fg: Color32::from_rgb(232, 150, 138),

            purple_surface: Color32::from_rgb(44, 33, 40),
            purple_fg: Color32::from_rgb(206, 162, 188),

            diff_add_bg: Color32::from_rgb(27, 38, 29),
            diff_add_fg: Color32::from_rgb(156, 212, 166),
            diff_del_bg: Color32::from_rgb(48, 27, 24),
            diff_del_fg: Color32::from_rgb(234, 158, 146),
            diff_hunk_bg: Color32::from_rgb(31, 26, 22),
            diff_hunk_fg: Color32::from_rgb(168, 146, 124),
        }
    }

    /// 「棉纸 · Warm Cotton Paper & Burnt Clay」— Restrained Human-Crafted Warm Light Theme
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell: Color32::from_rgb(241, 236, 228),       // #F1ECE4 natural cotton paper shell
            canvas: Color32::from_rgb(250, 247, 242),      // #FAF7F2 calm warm ivory paper
            tab_strip: Color32::from_rgb(245, 240, 232),   // #F5F0E8
            card: Color32::from_rgb(247, 243, 236),        // #F7F3EC
            card_elevated: Color32::from_rgb(238, 231, 221),
            card_selected: Color32::from_rgb(233, 224, 211),
            input_bg: Color32::from_rgb(243, 237, 228),
            hover_bg: Color32::from_rgb(237, 229, 218),

            border: Color32::from_rgb(224, 215, 203),
            border_strong: Color32::from_rgb(202, 189, 173),
            divider: Color32::from_rgb(232, 224, 213),

            fg: Color32::from_rgb(40, 33, 27),             // #28211B natural ink
            fg_muted: Color32::from_rgb(112, 98, 86),
            fg_subtle: Color32::from_rgb(152, 139, 126),

            primary_bg: Color32::from_rgb(184, 90, 48),    // #B85A30 matte burnt clay
            primary_fg: Color32::from_rgb(252, 249, 245),
            primary_hover: Color32::from_rgb(166, 78, 38),

            accent: Color32::from_rgb(184, 102, 52),
            accent_surface: Color32::from_rgb(247, 236, 224),
            accent_border: Color32::from_rgb(226, 190, 158),
            accent_fg: Color32::from_rgb(148, 76, 36),

            success: Color32::from_rgb(56, 128, 82),
            success_surface: Color32::from_rgb(236, 245, 238),
            success_fg: Color32::from_rgb(44, 104, 66),

            warning: Color32::from_rgb(176, 118, 28),
            warning_surface: Color32::from_rgb(250, 242, 224),
            warning_fg: Color32::from_rgb(138, 88, 16),

            orange: Color32::from_rgb(190, 92, 42),
            orange_surface: Color32::from_rgb(250, 237, 226),
            orange_fg: Color32::from_rgb(152, 68, 28),

            danger: Color32::from_rgb(176, 66, 54),
            danger_surface: Color32::from_rgb(250, 235, 232),
            danger_fg: Color32::from_rgb(146, 48, 38),

            purple_surface: Color32::from_rgb(244, 235, 240),
            purple_fg: Color32::from_rgb(126, 58, 92),

            diff_add_bg: Color32::from_rgb(236, 245, 234),
            diff_add_fg: Color32::from_rgb(42, 102, 62),
            diff_del_bg: Color32::from_rgb(250, 235, 231),
            diff_del_fg: Color32::from_rgb(156, 54, 42),
            diff_hunk_bg: Color32::from_rgb(243, 237, 228),
            diff_hunk_fg: Color32::from_rgb(120, 102, 86),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

pub fn apply_studio_theme(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(7.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.spacing.interact_size = egui::vec2(32.0, 26.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    style.text_styles = [
        (egui::TextStyle::Heading, egui::FontId::new(16.5, FontFamily::Proportional)),
        (egui::TextStyle::Body, egui::FontId::new(13.2, FontFamily::Proportional)),
        (egui::TextStyle::Button, egui::FontId::new(12.5, FontFamily::Proportional)),
        (egui::TextStyle::Small, egui::FontId::new(11.2, FontFamily::Proportional)),
        (egui::TextStyle::Monospace, egui::FontId::new(12.0, FontFamily::Monospace)),
    ]
    .into();

    let mut v = if p.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.shell;
    v.window_fill = p.card;
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.card_elevated;
    v.code_bg_color = p.card_elevated;
    v.override_text_color = Some(p.fg);
    v.selection.bg_fill = p.accent_surface;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);

    v.window_corner_radius = CornerRadius::same(10);
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.menu_corner_radius = CornerRadius::same(8);

    v.widgets.noninteractive.bg_fill = p.card;
    v.widgets.noninteractive.weak_bg_fill = p.card_elevated;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(7);

    v.widgets.inactive.bg_fill = p.card_elevated;
    v.widgets.inactive.weak_bg_fill = p.card_elevated;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.inactive.corner_radius = CornerRadius::same(7);

    v.widgets.hovered.bg_fill = p.hover_bg;
    v.widgets.hovered.weak_bg_fill = p.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.hovered.corner_radius = CornerRadius::same(7);

    v.widgets.active.bg_fill = p.card_selected;
    v.widgets.active.weak_bg_fill = p.card_selected;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.active.corner_radius = CornerRadius::same(7);

    v.widgets.open.bg_fill = p.card_elevated;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.open.corner_radius = CornerRadius::same(7);

    style.visuals = v;
    let theme = if p.is_dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme);
    ctx.set_style_of(theme, style.clone());
    ctx.set_style(style);
}

/// Loads native system CJK + crisp monospace + symbol fallback fonts.
pub fn install_studio_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let cjk_candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyhbd.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    for path in cjk_candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert("studio_cjk".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "studio_cjk".into());
            fonts.families.entry(FontFamily::Monospace).or_default().push("studio_cjk".into());
            break;
        }
    }

    let mono_candidates = [
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        "/System/Library/Fonts/SFNSMono.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert("studio_mono".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "studio_mono".into());
            break;
        }
    }

    let sym_candidates = [
        "C:\\Windows\\Fonts\\seguisym.ttf",
        "C:\\Windows\\Fonts\\seguiemj.ttf",
    ];
    for path in sym_candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert("studio_sym".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().push("studio_sym".into());
            fonts.families.entry(FontFamily::Monospace).or_default().push("studio_sym".into());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

pub fn load_embedded_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../icon-180.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

pub fn load_brand_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../icon-180.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
    Some(ctx.load_texture("focusdeck_brand_logo", color_img, egui::TextureOptions::LINEAR))
}
