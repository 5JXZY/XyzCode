//! FocusDeck Studio Design System — Apple Sequoia × Linear × Zed Visual Tokens.
//!
//! Design principles:
//! - Calm, dense, high-contrast operational craft (zero neon gradients, zero flat gray boxes)
//! - 4-level surface elevation hierarchy (canvas < sidebar < card < elevated/popover)
//! - Strict semantic color pairing (`*-surface` fill + `*-border` hairline + `*-fg` >= 4.5:1 contrast)
//! - Native system CJK font stack (Microsoft YaHei / PingFang / Noto Sans CJK + Cascadia/Consolas mono)

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
use std::fs;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    // 4-Tier Surface Hierarchy
    pub canvas: Color32,
    pub sidebar: Color32,
    pub topbar: Color32,
    pub card: Color32,
    pub card_elevated: Color32,
    pub card_selected: Color32,
    pub input_bg: Color32,
    pub hover_bg: Color32,

    // Hairline Borders
    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,

    // Typography Hierarchy
    pub fg: Color32,
    pub fg_muted: Color32,
    pub fg_subtle: Color32,

    // Semantic Accents (solid calibrated surface + border + >=4.5:1 fg)
    pub brand: Color32,
    pub brand_hover: Color32,
    pub brand_surface: Color32,
    pub brand_border: Color32,
    pub brand_fg: Color32,

    pub success: Color32,
    pub success_surface: Color32,
    pub success_fg: Color32,

    pub warning: Color32,
    pub warning_surface: Color32,
    pub warning_fg: Color32,

    pub danger: Color32,
    pub danger_surface: Color32,
    pub danger_fg: Color32,

    pub purple_surface: Color32,
    pub purple_fg: Color32,

    // Diff Gutters (calibrated Linear/Zed/GitHub tones)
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
            canvas: Color32::from_rgb(11, 13, 18),         // #0B0D12 deep obsidian canvas
            sidebar: Color32::from_rgb(15, 18, 24),        // #0F1218 rail surface
            topbar: Color32::from_rgb(14, 17, 23),         // #0E1117 chrome bar
            card: Color32::from_rgb(20, 24, 33),           // #141821 primary card
            card_elevated: Color32::from_rgb(27, 32, 44),  // #1B202C interactive surface
            card_selected: Color32::from_rgb(26, 36, 55),  // #1A2437 active selection
            input_bg: Color32::from_rgb(14, 17, 24),       // #0E1118 recessed well
            hover_bg: Color32::from_rgb(29, 35, 48),       // #1D2330 hover elevation

            border: Color32::from_rgb(34, 41, 56),         // #222938 crisp 1px hairline
            border_strong: Color32::from_rgb(52, 62, 84),  // #343E54 interactive border
            divider: Color32::from_rgb(28, 34, 46),        // #1C222E subtle pane divider

            fg: Color32::from_rgb(241, 245, 249),          // #F1F5F9 primary ink
            fg_muted: Color32::from_rgb(156, 168, 189),    // #9CA8BD secondary ink
            fg_subtle: Color32::from_rgb(107, 120, 145),   // #6B7891 tertiary metadata

            brand: Color32::from_rgb(59, 130, 246),        // #3B82F6 Apple/Linear blue
            brand_hover: Color32::from_rgb(79, 146, 255),  // #4F92FF specular highlight
            brand_surface: Color32::from_rgb(21, 33, 56),  // #152138 calm obsidian tint
            brand_border: Color32::from_rgb(47, 83, 146),  // #2F5392 refined accent stroke
            brand_fg: Color32::from_rgb(147, 197, 253),    // #93C5FD crisp readable accent

            success: Color32::from_rgb(34, 197, 94),       // #22C55E
            success_surface: Color32::from_rgb(19, 39, 30),// #13271E calm emerald tint
            success_fg: Color32::from_rgb(110, 231, 164),  // #6EE7A4

            warning: Color32::from_rgb(245, 158, 11),      // #F59E0B
            warning_surface: Color32::from_rgb(42, 33, 18),// #2A2112 calm amber tint
            warning_fg: Color32::from_rgb(252, 211, 77),   // #FCD34D

            danger: Color32::from_rgb(239, 68, 68),        // #EF4444
            danger_surface: Color32::from_rgb(44, 22, 27), // #2C161B calm crimson tint
            danger_fg: Color32::from_rgb(252, 165, 165),   // #FCA5A5

            purple_surface: Color32::from_rgb(33, 25, 54), // #211936 calm violet tint
            purple_fg: Color32::from_rgb(196, 181, 253),   // #C4B5FD

            diff_add_bg: Color32::from_rgb(17, 36, 27),    // #11241B Zed-grade subtle green
            diff_add_fg: Color32::from_rgb(134, 239, 172),
            diff_del_bg: Color32::from_rgb(42, 20, 24),    // #2A1418 Zed-grade subtle red
            diff_del_fg: Color32::from_rgb(252, 165, 165),
            diff_hunk_bg: Color32::from_rgb(20, 31, 51),   // #141F33 Zed-grade subtle hunk
            diff_hunk_fg: Color32::from_rgb(147, 197, 253),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            canvas: Color32::from_rgb(246, 247, 250),       // #F6F7FA Apple Sequoia alabaster
            sidebar: Color32::from_rgb(239, 241, 246),      // #EFF1F6 sidebar chrome
            topbar: Color32::from_rgb(250, 251, 253),       // #FAFBFD topbar chrome
            card: Color32::from_rgb(255, 255, 255),         // #FFFFFF pure elevated card
            card_elevated: Color32::from_rgb(244, 246, 250),// #F4F6FA subtle button surface
            card_selected: Color32::from_rgb(234, 242, 255),// #EAF2FF active nav tint
            input_bg: Color32::from_rgb(255, 255, 255),
            hover_bg: Color32::from_rgb(232, 236, 244),

            border: Color32::from_rgb(224, 229, 238),       // #E0E5EE crisp hairline
            border_strong: Color32::from_rgb(198, 206, 220),// #C6CEDC interactive stroke
            divider: Color32::from_rgb(228, 232, 240),

            fg: Color32::from_rgb(15, 23, 42),              // #0F172A
            fg_muted: Color32::from_rgb(71, 85, 105),       // #475569
            fg_subtle: Color32::from_rgb(112, 126, 148),    // #707E94

            brand: Color32::from_rgb(37, 99, 235),          // #2563EB
            brand_hover: Color32::from_rgb(59, 130, 246),
            brand_surface: Color32::from_rgb(238, 244, 255),// #EEF4FF soft sky tint
            brand_border: Color32::from_rgb(168, 199, 250), // #A8C7FA
            brand_fg: Color32::from_rgb(29, 78, 216),

            success: Color32::from_rgb(22, 163, 74),
            success_surface: Color32::from_rgb(236, 252, 243),
            success_fg: Color32::from_rgb(21, 128, 61),

            warning: Color32::from_rgb(217, 119, 6),
            warning_surface: Color32::from_rgb(254, 247, 232),
            warning_fg: Color32::from_rgb(180, 83, 9),

            danger: Color32::from_rgb(220, 38, 38),
            danger_surface: Color32::from_rgb(254, 240, 241),
            danger_fg: Color32::from_rgb(185, 28, 28),

            purple_surface: Color32::from_rgb(244, 239, 255),
            purple_fg: Color32::from_rgb(109, 40, 217),

            diff_add_bg: Color32::from_rgb(234, 251, 240),
            diff_add_fg: Color32::from_rgb(21, 101, 52),
            diff_del_bg: Color32::from_rgb(254, 238, 240),
            diff_del_fg: Color32::from_rgb(153, 27, 27),
            diff_hunk_bg: Color32::from_rgb(238, 245, 255),
            diff_hunk_fg: Color32::from_rgb(29, 78, 216),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

pub fn apply_studio_theme(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.style()).clone();

    // Crisp 8pt-aligned spacing & tactile hit areas
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.interact_size = egui::vec2(36.0, 28.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    // Clean Apple Sequoia typography scale
    style.text_styles = [
        (egui::TextStyle::Heading, egui::FontId::new(18.0, FontFamily::Proportional)),
        (egui::TextStyle::Body, egui::FontId::new(13.5, FontFamily::Proportional)),
        (egui::TextStyle::Button, egui::FontId::new(13.0, FontFamily::Proportional)),
        (egui::TextStyle::Small, egui::FontId::new(11.5, FontFamily::Proportional)),
        (egui::TextStyle::Monospace, egui::FontId::new(12.2, FontFamily::Monospace)),
    ]
    .into();

    let mut v = if p.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.canvas;
    v.window_fill = p.card;
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.card_elevated;
    v.code_bg_color = p.input_bg;
    v.override_text_color = Some(p.fg);
    v.selection.bg_fill = p.brand_surface;
    v.selection.stroke = Stroke::new(1.0_f32, p.brand);

    v.window_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.menu_corner_radius = CornerRadius::same(8);

    v.widgets.noninteractive.bg_fill = p.card;
    v.widgets.noninteractive.weak_bg_fill = p.card_elevated;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = p.card_elevated;
    v.widgets.inactive.weak_bg_fill = p.card_elevated;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = p.hover_bg;
    v.widgets.hovered.weak_bg_fill = p.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = p.card_selected;
    v.widgets.active.weak_bg_fill = p.card_selected;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.brand);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.fg);
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v.widgets.open.bg_fill = p.card_elevated;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.brand);
    v.widgets.open.corner_radius = CornerRadius::same(8);

    style.visuals = v;
    let theme = if p.is_dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme);
    ctx.set_style_of(theme, style.clone());
    ctx.set_style(style);
}

/// Loads native system CJK + crisp monospace fonts so every Chinese/English character renders razor-sharp.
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

    // Fallback symbol font so arrows, bullets & checkmarks never render as missing glyphs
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

/// Decodes embedded FocusDeck Studio 180x180 PNG into an `egui::IconData` for the OS taskbar & window chrome.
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

/// Loads the embedded logo as an `egui::TextureHandle` so it renders crisply in the sidebar brand header.
pub fn load_brand_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../icon-180.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
    Some(ctx.load_texture("focusdeck_brand_logo", color_img, egui::TextureOptions::LINEAR))
}
