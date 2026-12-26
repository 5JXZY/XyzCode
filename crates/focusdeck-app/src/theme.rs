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
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell: Color32::from_rgb(28, 28, 28),          // #1C1C1C Orca outer chrome
            canvas: Color32::from_rgb(17, 17, 17),         // #111111 Orca floating workspace card
            tab_strip: Color32::from_rgb(22, 22, 22),      // #161616 36px tab bar
            card: Color32::from_rgb(26, 26, 26),           // #1A1A1A composer & worker cards
            card_elevated: Color32::from_rgb(38, 38, 38),  // #262626 active tab / user bubble / btn
            card_selected: Color32::from_rgb(44, 44, 44),  // #2C2C2C sidebar active row
            input_bg: Color32::from_rgb(33, 33, 33),       // #212121 search bar & inputs
            hover_bg: Color32::from_rgb(36, 36, 36),       // #242424 hover tint

            border: Color32::from_rgb(43, 43, 43),         // #2B2B2B subtle 1px hairline
            border_strong: Color32::from_rgb(62, 62, 62),  // #3E3E3E interactive outline
            divider: Color32::from_rgb(38, 38, 38),        // #262626 pane seam

            fg: Color32::from_rgb(238, 238, 238),          // #EEEEEE primary text
            fg_muted: Color32::from_rgb(163, 163, 163),    // #A3A3A3 secondary text
            fg_subtle: Color32::from_rgb(112, 112, 112),   // #707070 muted metadata & line nums

            primary_bg: Color32::from_rgb(230, 230, 230),  // #E6E6E6 Orca inverted monochrome CTA
            primary_fg: Color32::from_rgb(20, 20, 20),     // #141414
            primary_hover: Color32::from_rgb(248, 248, 248),

            accent: Color32::from_rgb(96, 165, 250),       // #60A5FA subtle blue unread dot
            accent_surface: Color32::from_rgb(27, 36, 52),
            accent_border: Color32::from_rgb(56, 86, 134),
            accent_fg: Color32::from_rgb(147, 197, 253),

            success: Color32::from_rgb(34, 197, 94),       // #22C55E
            success_surface: Color32::from_rgb(22, 39, 27),
            success_fg: Color32::from_rgb(110, 231, 152),

            warning: Color32::from_rgb(234, 179, 8),       // #EAB308 Orca working yellow
            warning_surface: Color32::from_rgb(43, 35, 17),
            warning_fg: Color32::from_rgb(250, 204, 21),

            orange: Color32::from_rgb(249, 115, 22),       // #F97316 Orca Needs-You orange
            orange_surface: Color32::from_rgb(46, 28, 18),
            orange_fg: Color32::from_rgb(253, 186, 116),

            danger: Color32::from_rgb(239, 68, 68),
            danger_surface: Color32::from_rgb(48, 22, 24),
            danger_fg: Color32::from_rgb(252, 165, 165),

            purple_surface: Color32::from_rgb(37, 29, 54), // Orca AI-notes violet pill
            purple_fg: Color32::from_rgb(196, 181, 253),

            diff_add_bg: Color32::from_rgb(31, 46, 30),    // #1F2E1E Orca muted olive-green
            diff_add_fg: Color32::from_rgb(154, 230, 160),
            diff_del_bg: Color32::from_rgb(59, 25, 27),    // #3B191B Orca muted crimson
            diff_del_fg: Color32::from_rgb(248, 162, 162),
            diff_hunk_bg: Color32::from_rgb(28, 30, 34),   // #1C1E22 calm neutral hunk bar
            diff_hunk_fg: Color32::from_rgb(142, 156, 178),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell: Color32::from_rgb(243, 243, 243),       // #F3F3F3 Orca light shell frame
            canvas: Color32::from_rgb(255, 255, 255),      // #FFFFFF pure white floating card
            tab_strip: Color32::from_rgb(249, 249, 249),   // #F9F9F9
            card: Color32::from_rgb(255, 255, 255),
            card_elevated: Color32::from_rgb(240, 240, 240),
            card_selected: Color32::from_rgb(231, 231, 231),
            input_bg: Color32::from_rgb(237, 237, 237),
            hover_bg: Color32::from_rgb(234, 234, 234),

            border: Color32::from_rgb(227, 227, 227),      // #E3E3E3
            border_strong: Color32::from_rgb(204, 204, 204),
            divider: Color32::from_rgb(232, 232, 232),

            fg: Color32::from_rgb(18, 18, 18),             // #121212
            fg_muted: Color32::from_rgb(102, 102, 102),    // #666666
            fg_subtle: Color32::from_rgb(140, 140, 140),   // #8C8C8C

            primary_bg: Color32::from_rgb(23, 23, 23),     // #171717 Orca dark monochrome CTA
            primary_fg: Color32::from_rgb(250, 250, 250),  // #FAFAFA
            primary_hover: Color32::from_rgb(48, 48, 48),

            accent: Color32::from_rgb(37, 99, 235),
            accent_surface: Color32::from_rgb(238, 244, 255),
            accent_border: Color32::from_rgb(180, 206, 252),
            accent_fg: Color32::from_rgb(29, 78, 216),

            success: Color32::from_rgb(22, 163, 74),
            success_surface: Color32::from_rgb(236, 252, 242),
            success_fg: Color32::from_rgb(21, 128, 61),

            warning: Color32::from_rgb(202, 138, 4),
            warning_surface: Color32::from_rgb(254, 249, 229),
            warning_fg: Color32::from_rgb(161, 98, 7),

            orange: Color32::from_rgb(234, 88, 12),
            orange_surface: Color32::from_rgb(255, 243, 235),
            orange_fg: Color32::from_rgb(194, 65, 12),

            danger: Color32::from_rgb(220, 38, 38),
            danger_surface: Color32::from_rgb(254, 240, 241),
            danger_fg: Color32::from_rgb(185, 28, 28),

            purple_surface: Color32::from_rgb(245, 240, 255),
            purple_fg: Color32::from_rgb(109, 40, 217),

            diff_add_bg: Color32::from_rgb(233, 250, 237),
            diff_add_fg: Color32::from_rgb(21, 101, 52),
            diff_del_bg: Color32::from_rgb(254, 236, 238),
            diff_del_fg: Color32::from_rgb(153, 27, 27),
            diff_hunk_bg: Color32::from_rgb(244, 245, 247),
            diff_hunk_fg: Color32::from_rgb(92, 102, 118),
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
