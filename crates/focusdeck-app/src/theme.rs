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

    // Typography Hierarchy
    pub fg: Color32,
    pub fg_muted: Color32,
    pub fg_subtle: Color32,

    // Semantic Accents (surface + border + high-contrast fg)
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

    #[allow(dead_code)]
    pub danger: Color32,
    pub danger_surface: Color32,
    pub danger_fg: Color32,

    pub purple_surface: Color32,
    pub purple_fg: Color32,

    // Diff Gutters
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
            canvas: Color32::from_rgb(10, 12, 16),         // #0A0C10
            sidebar: Color32::from_rgb(14, 17, 23),        // #0E1117
            topbar: Color32::from_rgb(13, 16, 22),         // #0D1016
            card: Color32::from_rgb(20, 24, 33),           // #141821
            card_elevated: Color32::from_rgb(26, 31, 44),  // #1A1F2C
            card_selected: Color32::from_rgb(28, 37, 56),  // #1C2538
            input_bg: Color32::from_rgb(15, 19, 27),       // #0F131B
            hover_bg: Color32::from_rgb(28, 34, 47),       // #1C222F

            border: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
            border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 38),

            fg: Color32::from_rgb(241, 245, 249),          // #F1F5F9
            fg_muted: Color32::from_rgb(163, 174, 194),    // #A3AEC2
            fg_subtle: Color32::from_rgb(112, 125, 149),   // #707D95

            brand: Color32::from_rgb(59, 130, 246),        // #3B82F6
            brand_hover: Color32::from_rgb(37, 99, 235),
            brand_surface: Color32::from_rgba_unmultiplied(59, 130, 246, 36),
            brand_border: Color32::from_rgba_unmultiplied(96, 165, 250, 75),
            brand_fg: Color32::from_rgb(147, 197, 253),

            success: Color32::from_rgb(34, 197, 94),
            success_surface: Color32::from_rgba_unmultiplied(34, 197, 94, 32),
            success_fg: Color32::from_rgb(134, 239, 172),

            warning: Color32::from_rgb(245, 158, 11),
            warning_surface: Color32::from_rgba_unmultiplied(245, 158, 11, 34),
            warning_fg: Color32::from_rgb(252, 211, 77),

            danger: Color32::from_rgb(239, 68, 68),
            danger_surface: Color32::from_rgba_unmultiplied(239, 68, 68, 34),
            danger_fg: Color32::from_rgb(252, 165, 165),

            purple_surface: Color32::from_rgba_unmultiplied(139, 92, 246, 34),
            purple_fg: Color32::from_rgb(196, 181, 253),

            diff_add_bg: Color32::from_rgba_unmultiplied(34, 197, 94, 28),
            diff_add_fg: Color32::from_rgb(134, 239, 172),
            diff_del_bg: Color32::from_rgba_unmultiplied(239, 68, 68, 30),
            diff_del_fg: Color32::from_rgb(252, 165, 165),
            diff_hunk_bg: Color32::from_rgba_unmultiplied(59, 130, 246, 22),
            diff_hunk_fg: Color32::from_rgb(147, 197, 253),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            canvas: Color32::from_rgb(246, 247, 249),       // #F6F7F9
            sidebar: Color32::from_rgb(239, 241, 245),      // #EFF1F5
            topbar: Color32::from_rgb(250, 251, 252),       // #FAFBFC
            card: Color32::from_rgb(255, 255, 255),         // #FFFFFF
            card_elevated: Color32::from_rgb(248, 250, 252),
            card_selected: Color32::from_rgb(235, 242, 255),
            input_bg: Color32::from_rgb(255, 255, 255),
            hover_bg: Color32::from_rgb(232, 236, 243),

            border: Color32::from_rgba_unmultiplied(15, 23, 42, 22),
            border_strong: Color32::from_rgba_unmultiplied(15, 23, 42, 42),

            fg: Color32::from_rgb(15, 23, 42),              // #0F172A
            fg_muted: Color32::from_rgb(71, 85, 105),       // #475569
            fg_subtle: Color32::from_rgb(100, 116, 139),    // #64748B

            brand: Color32::from_rgb(37, 99, 235),
            brand_hover: Color32::from_rgb(29, 78, 216),
            brand_surface: Color32::from_rgba_unmultiplied(37, 99, 235, 24),
            brand_border: Color32::from_rgba_unmultiplied(37, 99, 235, 65),
            brand_fg: Color32::from_rgb(29, 78, 216),

            success: Color32::from_rgb(22, 163, 74),
            success_surface: Color32::from_rgba_unmultiplied(22, 163, 74, 24),
            success_fg: Color32::from_rgb(21, 128, 61),

            warning: Color32::from_rgb(217, 119, 6),
            warning_surface: Color32::from_rgba_unmultiplied(217, 119, 6, 26),
            warning_fg: Color32::from_rgb(180, 83, 9),

            danger: Color32::from_rgb(220, 38, 38),
            danger_surface: Color32::from_rgba_unmultiplied(220, 38, 38, 24),
            danger_fg: Color32::from_rgb(185, 28, 28),

            purple_surface: Color32::from_rgba_unmultiplied(124, 58, 237, 24),
            purple_fg: Color32::from_rgb(109, 40, 217),

            diff_add_bg: Color32::from_rgba_unmultiplied(22, 163, 74, 22),
            diff_add_fg: Color32::from_rgb(22, 101, 52),
            diff_del_bg: Color32::from_rgba_unmultiplied(220, 38, 38, 22),
            diff_del_fg: Color32::from_rgb(153, 27, 27),
            diff_hunk_bg: Color32::from_rgba_unmultiplied(37, 99, 235, 18),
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
