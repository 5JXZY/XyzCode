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
    /// 「曜石青柠 · Editorial Obsidian & Fresh Lime」— Crisp Modern Dark Theme (Zero Muddy Brown!)
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell: Color32::from_rgb(17, 18, 17),          // #111211 crisp neutral obsidian
            canvas: Color32::from_rgb(23, 25, 23),         // #171917 matte editorial slate-pine
            tab_strip: Color32::from_rgb(20, 22, 20),      // #141614 seamless top strip
            card: Color32::from_rgb(29, 31, 29),           // #1D1F1D crisp card surface
            card_elevated: Color32::from_rgb(36, 39, 36),  // #242724 subtle tactile surface
            card_selected: Color32::from_rgb(37, 44, 26),  // #252C1A fresh olive-tinted active selection
            input_bg: Color32::from_rgb(25, 27, 25),       // #191B19 clean input pill
            hover_bg: Color32::from_rgb(33, 36, 33),       // #212421 quiet hover

            border: Color32::from_rgb(44, 47, 44),         // #2C2F2C razor-fine hairline
            border_strong: Color32::from_rgb(64, 68, 63),  // #40443F interactive stroke
            divider: Color32::from_rgb(36, 39, 36),        // #242724 pane seam

            fg: Color32::from_rgb(244, 242, 236),          // #F4F2EC crisp ivory ink
            fg_muted: Color32::from_rgb(164, 166, 159),    // #A4A69F cool-warm neutral
            fg_subtle: Color32::from_rgb(114, 117, 110),   // #72756E quiet metadata

            primary_bg: Color32::from_rgb(240, 252, 106),  // #F0FC6A fresh editorial acid-lime pill!
            primary_fg: Color32::from_rgb(18, 19, 19),     // #121313 sharp jet-black text on lime
            primary_hover: Color32::from_rgb(246, 255, 138),

            accent: Color32::from_rgb(238, 252, 102),      // #EEFC66 electric citrus lime
            accent_surface: Color32::from_rgb(37, 45, 24),
            accent_border: Color32::from_rgb(92, 112, 46),
            accent_fg: Color32::from_rgb(232, 248, 106),

            success: Color32::from_rgb(118, 204, 110),     // #76CC6E fresh botanical mint
            success_surface: Color32::from_rgb(24, 38, 24),
            success_fg: Color32::from_rgb(154, 224, 146),

            warning: Color32::from_rgb(232, 186, 78),      // #E8BA4E crisp honey
            warning_surface: Color32::from_rgb(44, 38, 22),
            warning_fg: Color32::from_rgb(242, 206, 112),

            orange: Color32::from_rgb(236, 158, 84),
            orange_surface: Color32::from_rgb(44, 32, 22),
            orange_fg: Color32::from_rgb(244, 184, 122),

            danger: Color32::from_rgb(228, 102, 102),      // #E46666 clean coral red
            danger_surface: Color32::from_rgb(46, 24, 24),
            danger_fg: Color32::from_rgb(242, 146, 146),

            purple_surface: Color32::from_rgb(36, 30, 44),
            purple_fg: Color32::from_rgb(196, 174, 226),

            diff_add_bg: Color32::from_rgb(24, 38, 24),
            diff_add_fg: Color32::from_rgb(156, 224, 148),
            diff_del_bg: Color32::from_rgb(46, 24, 25),
            diff_del_fg: Color32::from_rgb(242, 154, 154),
            diff_hunk_bg: Color32::from_rgb(27, 29, 27),
            diff_hunk_fg: Color32::from_rgb(154, 158, 148),
        }
    }

    /// 「象牙青柠 · Fresh Editorial Ivory & Citrus Lime」— Default High-End Fresh Theme (Skillry-inspired)
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell: Color32::from_rgb(244, 241, 233),       // #F4F1E9 exact Skillry warm-ivory canvas!
            canvas: Color32::from_rgb(251, 250, 246),      // #FBFAF6 exact Skillry pure cream card!
            tab_strip: Color32::from_rgb(248, 246, 240),   // #F8F6F0 airy top bar
            card: Color32::from_rgb(255, 255, 255),        // #FFFFFF crisp elevated white tile
            card_elevated: Color32::from_rgb(246, 244, 236),
            card_selected: Color32::from_rgb(255, 255, 255), // Clean white floating active row on #F4F1E9
            input_bg: Color32::from_rgb(255, 255, 255),    // #FFFFFF crisp white pill input
            hover_bg: Color32::from_rgb(236, 233, 223),    // #ECE9DF subtle linen hover

            border: Color32::from_rgb(225, 222, 213),      // #E1DED5 (~12% charcoal hairline!)
            border_strong: Color32::from_rgb(204, 201, 192), // #CCC9C0 crisp interactive outline
            divider: Color32::from_rgb(232, 229, 220),     // #E8E5DC ultra-light seam

            fg: Color32::from_rgb(18, 19, 19),             // #121313 exact Skillry editorial jet ink!
            fg_muted: Color32::from_rgb(88, 90, 86),       // #585A56 crisp editorial slate
            fg_subtle: Color32::from_rgb(138, 140, 134),   // #8A8C86 quiet metadata

            primary_bg: Color32::from_rgb(18, 19, 19),     // #121313 jet-black full-pill CTA!
            primary_fg: Color32::from_rgb(255, 255, 255),  // #FFFFFF pure crisp white text
            primary_hover: Color32::from_rgb(42, 44, 42),  // #2A2C2A

            accent: Color32::from_rgb(244, 255, 113),      // #F4FF71 exact Skillry electric acid-lime!
            accent_surface: Color32::from_rgb(244, 255, 113),
            accent_border: Color32::from_rgb(206, 218, 88),
            accent_fg: Color32::from_rgb(36, 52, 18),      // #243412 deep botanical ink on lime

            success: Color32::from_rgb(64, 85, 30),        // #40551E exact Skillry deep olive green!
            success_surface: Color32::from_rgb(236, 244, 220),
            success_fg: Color32::from_rgb(48, 72, 22),

            warning: Color32::from_rgb(202, 142, 24),
            warning_surface: Color32::from_rgb(253, 246, 224),
            warning_fg: Color32::from_rgb(144, 96, 12),

            orange: Color32::from_rgb(64, 85, 30),         // Fresh botanical olive accent (replaces muddy orange!)
            orange_surface: Color32::from_rgb(244, 255, 113), // Signature lime micro-surface
            orange_fg: Color32::from_rgb(24, 34, 14),

            danger: Color32::from_rgb(212, 62, 62),
            danger_surface: Color32::from_rgb(253, 236, 236),
            danger_fg: Color32::from_rgb(168, 40, 40),

            purple_surface: Color32::from_rgb(239, 236, 248),
            purple_fg: Color32::from_rgb(86, 66, 138),

            diff_add_bg: Color32::from_rgb(237, 246, 224),
            diff_add_fg: Color32::from_rgb(44, 88, 28),
            diff_del_bg: Color32::from_rgb(252, 236, 236),
            diff_del_fg: Color32::from_rgb(172, 46, 46),
            diff_hunk_bg: Color32::from_rgb(244, 241, 233),
            diff_hunk_fg: Color32::from_rgb(108, 110, 104),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

pub fn apply_studio_theme(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(18);
    style.spacing.interact_size = egui::vec2(32.0, 28.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    style.text_styles = [
        (egui::TextStyle::Heading, egui::FontId::new(17.5, FontFamily::Proportional)),
        (egui::TextStyle::Body, egui::FontId::new(13.4, FontFamily::Proportional)),
        (egui::TextStyle::Button, egui::FontId::new(12.4, FontFamily::Proportional)),
        (egui::TextStyle::Small, egui::FontId::new(11.2, FontFamily::Proportional)),
        (egui::TextStyle::Monospace, egui::FontId::new(12.0, FontFamily::Monospace)),
    ]
    .into();

    let mut v = if p.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.shell;
    v.window_fill = p.canvas;
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.card_elevated;
    v.code_bg_color = p.card_elevated;
    v.override_text_color = Some(p.fg);
    v.selection.bg_fill = p.accent_surface;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);

    v.window_corner_radius = CornerRadius::same(18);
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(18, 19, 19, if p.is_dark { 72 } else { 22 }),
    };
    v.menu_corner_radius = CornerRadius::same(12);

    v.widgets.noninteractive.bg_fill = p.canvas;
    v.widgets.noninteractive.weak_bg_fill = p.shell;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    v.widgets.inactive.bg_fill = p.card;
    v.widgets.inactive.weak_bg_fill = p.card_elevated;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.inactive.corner_radius = CornerRadius::same(14);

    v.widgets.hovered.bg_fill = p.hover_bg;
    v.widgets.hovered.weak_bg_fill = p.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.hovered.corner_radius = CornerRadius::same(14);

    v.widgets.active.bg_fill = p.card_selected;
    v.widgets.active.weak_bg_fill = p.card_selected;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.active.corner_radius = CornerRadius::same(14);

    v.widgets.open.bg_fill = p.card;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.open.corner_radius = CornerRadius::same(12);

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
