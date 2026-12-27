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
    /// 「焙火黑胡桃 · Roasted Espresso & Terracotta Amber」— Signature Warm Dark Studio Theme
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell: Color32::from_rgb(24, 20, 17),          // #181411 deep roasted espresso walnut
            canvas: Color32::from_rgb(18, 15, 13),         // #120F0D warm obsidian cocoa canvas
            tab_strip: Color32::from_rgb(27, 22, 18),      // #1B1612 warm smoked oak tab strip
            card: Color32::from_rgb(31, 25, 21),           // #1F1915 warm roasted timber card
            card_elevated: Color32::from_rgb(41, 33, 27),  // #29211B tactile bronze-tinted surface
            card_selected: Color32::from_rgb(49, 38, 29),  // #31261D warm amber-tinted active row
            input_bg: Color32::from_rgb(35, 28, 23),       // #231C17 recessed espresso well
            hover_bg: Color32::from_rgb(39, 31, 25),       // #271F19 warm tactile hover

            border: Color32::from_rgb(52, 41, 33),         // #342921 warm antique bronze hairline
            border_strong: Color32::from_rgb(76, 60, 47),  // #4C3C2F copper-bronze outline
            divider: Color32::from_rgb(41, 33, 27),        // #29211B subtle warm seam

            fg: Color32::from_rgb(245, 237, 228),          // #F5EDE4 warm ivory cream ink (zero harsh glare)
            fg_muted: Color32::from_rgb(182, 165, 149),    // #B6A595 warm sandstone secondary ink
            fg_subtle: Color32::from_rgb(129, 113, 99),    // #817163 warm taupe metadata & line nums

            primary_bg: Color32::from_rgb(232, 133, 74),   // #E8854A signature sunlit terracotta-amber CTA
            primary_fg: Color32::from_rgb(22, 16, 12),     // #16100C crisp deep espresso ink
            primary_hover: Color32::from_rgb(245, 154, 96),

            accent: Color32::from_rgb(229, 152, 94),       // #E5985E warm honey-copper accent
            accent_surface: Color32::from_rgb(47, 32, 21), // #2F2015 deep amber glow pill
            accent_border: Color32::from_rgb(122, 77, 45),
            accent_fg: Color32::from_rgb(246, 184, 130),   // #F6B882 luminous honey text

            success: Color32::from_rgb(101, 185, 130),     // #65B982 botanical warm sage green
            success_surface: Color32::from_rgb(25, 40, 29),
            success_fg: Color32::from_rgb(142, 219, 166),

            warning: Color32::from_rgb(242, 180, 84),      // #F2B454 warm harvest gold
            warning_surface: Color32::from_rgb(51, 38, 19),
            warning_fg: Color32::from_rgb(252, 206, 120),

            orange: Color32::from_rgb(235, 123, 62),       // #EB7B3E warm terracotta beacon
            orange_surface: Color32::from_rgb(54, 30, 18),
            orange_fg: Color32::from_rgb(252, 174, 124),

            danger: Color32::from_rgb(224, 107, 88),       // #E06B58 warm vermilion crimson
            danger_surface: Color32::from_rgb(54, 26, 22),
            danger_fg: Color32::from_rgb(247, 158, 144),

            purple_surface: Color32::from_rgb(48, 31, 42), // #301F2A warm rose-plum AI note tint
            purple_fg: Color32::from_rgb(226, 165, 202),

            diff_add_bg: Color32::from_rgb(27, 40, 30),    // #1B281E warm olive-sage diff
            diff_add_fg: Color32::from_rgb(165, 226, 174),
            diff_del_bg: Color32::from_rgb(52, 26, 22),    // #341A16 warm terracotta diff
            diff_del_fg: Color32::from_rgb(247, 166, 152),
            diff_hunk_bg: Color32::from_rgb(33, 27, 22),   // #211B16 warm oak hunk bar
            diff_hunk_fg: Color32::from_rgb(191, 158, 126),
        }
    }

    /// 「温润羊皮纸 · Warm Parchment & Burnt Sienna」— Signature Warm Light Studio Theme
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell: Color32::from_rgb(239, 232, 223),       // #EFE8DF tactile warm linen parchment
            canvas: Color32::from_rgb(251, 248, 243),      // #FBF8F3 warm ivory art paper (zero stark glare)
            tab_strip: Color32::from_rgb(244, 237, 227),   // #F4EDE3 warm oat paper tab strip
            card: Color32::from_rgb(246, 240, 232),        // #F6F0E8 warm alabaster card
            card_elevated: Color32::from_rgb(237, 228, 216),
            card_selected: Color32::from_rgb(232, 219, 203), // #E8DBCB warm sand active row
            input_bg: Color32::from_rgb(241, 234, 224),    // #F1EAE0 recessed parchment well
            hover_bg: Color32::from_rgb(236, 227, 214),

            border: Color32::from_rgb(221, 210, 196),      // #DDD2C4 warm sandstone hairline
            border_strong: Color32::from_rgb(198, 181, 161),
            divider: Color32::from_rgb(229, 219, 206),

            fg: Color32::from_rgb(38, 30, 24),             // #261E18 deep roasted espresso ink
            fg_muted: Color32::from_rgb(110, 94, 80),      // #6E5E50 warm umber secondary ink
            fg_subtle: Color32::from_rgb(154, 138, 123),   // #9A8A7B warm stone metadata

            primary_bg: Color32::from_rgb(201, 98, 44),    // #C9622C burnt terracotta sienna CTA
            primary_fg: Color32::from_rgb(251, 248, 243),  // #FBF8F3 warm cream ink
            primary_hover: Color32::from_rgb(180, 84, 34),

            accent: Color32::from_rgb(196, 108, 48),       // #C46C30 warm copper accent
            accent_surface: Color32::from_rgb(250, 235, 220),
            accent_border: Color32::from_rgb(230, 185, 146),
            accent_fg: Color32::from_rgb(158, 76, 28),

            success: Color32::from_rgb(47, 133, 79),       // #2F854F botanical forest sage
            success_surface: Color32::from_rgb(234, 245, 235),
            success_fg: Color32::from_rgb(38, 107, 63),

            warning: Color32::from_rgb(189, 122, 18),      // #BD7A12 warm ochre gold
            warning_surface: Color32::from_rgb(252, 242, 221),
            warning_fg: Color32::from_rgb(146, 89, 10),

            orange: Color32::from_rgb(209, 96, 36),
            orange_surface: Color32::from_rgb(252, 236, 224),
            orange_fg: Color32::from_rgb(168, 69, 20),

            danger: Color32::from_rgb(186, 62, 48),        // #BA3E30 warm brick vermilion
            danger_surface: Color32::from_rgb(252, 234, 230),
            danger_fg: Color32::from_rgb(154, 46, 34),

            purple_surface: Color32::from_rgb(246, 234, 240), // warm rose-plum paper pill
            purple_fg: Color32::from_rgb(138, 56, 98),

            diff_add_bg: Color32::from_rgb(234, 244, 232),
            diff_add_fg: Color32::from_rgb(38, 104, 60),
            diff_del_bg: Color32::from_rgb(251, 234, 229),
            diff_del_fg: Color32::from_rgb(166, 52, 38),
            diff_hunk_bg: Color32::from_rgb(242, 235, 225),
            diff_hunk_fg: Color32::from_rgb(122, 100, 82),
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
