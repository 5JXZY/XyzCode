//! XyzCode Design System — Exact Monochrome Carbon & Paper Tokens.
//!
//! XyzCode native monochrome & seafoam palette tokens:
//! - App-rail shell frame (`#1C1C1C` dark / `#F5F5F5` light) wraps a floating rounded workspace card (`#121212` / `#FFFFFF`)
//! - Zero unnecessary blue button clutter: high-contrast monochrome primary (`#E5E5E5` on `#141414` / `#171717` on `#FAFAFA`)
//! - Semantic colors reserved strictly for status dots, diff gutters, and micro-pills (green pass, amber working, orange question, red danger)

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
use std::fs;
use std::sync::Arc;

/// 5 Curated Editorial Color Palettes (Light & Dark, zero muddy hues, instant 1-frame live switching).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreset {
    #[default]
    PorcelainMint,
    GlacierNight,
    NordicMist,
    ObsidianAmber,
    MeadowBreeze,
}

impl ThemePreset {
    pub fn all() -> &'static [Self] {
        &[
            Self::PorcelainMint,
            Self::GlacierNight,
            Self::NordicMist,
            Self::ObsidianAmber,
            Self::MeadowBreeze,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            Self::PorcelainMint => "porcelain_mint",
            Self::GlacierNight => "glacier_night",
            Self::NordicMist => "nordic_mist",
            Self::ObsidianAmber => "obsidian_amber",
            Self::MeadowBreeze => "meadow_breeze",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim() {
            "porcelain_mint" => Some(Self::PorcelainMint),
            "glacier_night" => Some(Self::GlacierNight),
            "nordic_mist" => Some(Self::NordicMist),
            "obsidian_amber" => Some(Self::ObsidianAmber),
            "meadow_breeze" => Some(Self::MeadowBreeze),
            _ => None,
        }
    }

    pub fn is_dark(&self) -> bool {
        matches!(self, Self::GlacierNight | Self::ObsidianAmber)
    }

    pub fn name(&self, lang: crate::i18n::UiLanguage) -> &'static str {
        use crate::i18n::UiLanguage as L;
        match (self, lang) {
            (Self::PorcelainMint, L::En) => "Porcelain Mint",
            (Self::PorcelainMint, L::Ja) => "ポーセリンミント",
            (Self::PorcelainMint, L::Ko) => "포슬린 민트",
            (Self::PorcelainMint, _) => "晴空瓷白",

            (Self::GlacierNight, L::En) => "Glacier Night",
            (Self::GlacierNight, L::Ja) => "グレイシャーナイト",
            (Self::GlacierNight, L::Ko) => "글래시어 나이트",
            (Self::GlacierNight, _) => "星夜冰川",

            (Self::NordicMist, L::En) => "Nordic Cobalt",
            (Self::NordicMist, L::Ja) => "ノルディックブルー",
            (Self::NordicMist, L::Ko) => "노르딕 코발트",
            (Self::NordicMist, _) => "北欧晴岚",

            (Self::ObsidianAmber, L::En) => "Obsidian Amber",
            (Self::ObsidianAmber, L::Ja) => "オブシディアン琥珀",
            (Self::ObsidianAmber, L::Ko) => "옵시디언 앰버",
            (Self::ObsidianAmber, _) => "黑曜暖金",

            (Self::MeadowBreeze, L::En) => "Meadow Breeze",
            (Self::MeadowBreeze, L::Ja) => "メドウグリーン",
            (Self::MeadowBreeze, L::Ko) => "메도우 브리즈",
            (Self::MeadowBreeze, _) => "新西兰青岚",
        }
    }

    /// Two preview swatch colors `(surface_bg, accent)` for the setup picker & switcher.
    pub fn swatch(&self) -> (Color32, Color32) {
        match self {
            Self::PorcelainMint => (Color32::from_rgb(244, 247, 250), Color32::from_rgb(13, 148, 136)),
            Self::GlacierNight => (Color32::from_rgb(17, 22, 29), Color32::from_rgb(20, 184, 166)),
            Self::NordicMist => (Color32::from_rgb(245, 248, 255), Color32::from_rgb(37, 99, 235)),
            Self::ObsidianAmber => (Color32::from_rgb(16, 17, 20), Color32::from_rgb(245, 158, 11)),
            Self::MeadowBreeze => (Color32::from_rgb(242, 248, 244), Color32::from_rgb(5, 150, 105)),
        }
    }

    pub fn palette(&self) -> Palette {
        match self {
            Self::PorcelainMint => Palette::light(),
            Self::GlacierNight => Palette::dark(),
            Self::NordicMist => Palette::nordic_mist(),
            Self::ObsidianAmber => Palette::obsidian_amber(),
            Self::MeadowBreeze => Palette::meadow_breeze(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,

    // XyzCode App-Rail Shell Hierarchy
    pub shell: Color32,          // Outer app-rail, sidebar, right inspector, bottom status
    pub canvas: Color32,         // Floating workspace matte canvas (#121212 / #FFFFFF)
    pub tab_strip: Color32,      // 36px pane tab strip (#171717 / #F8F8F8)
    pub card: Color32,           // Subtle inner card / composer (#1A1A1A / #FFFFFF)
    pub card_elevated: Color32,  // Active tab pill / user bubble / secondary button (#262626 / #F2F2F2)
    pub card_selected: Color32,  // Selected sidebar row (#2B2B2B / #E8E8E8)
    pub input_bg: Color32,       // Recessed search / input well (#222222 / #EFEFEF)
    pub hover_bg: Color32,       // Subtle row hover (#252525 / #EBEBEB)

    // Hairline Borders (7% white / #E5E5E5 light)
    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,

    // Typography Hierarchy (High-contrast neutral ink)
    pub fg: Color32,             // Primary ink (#EFEFEF / #0A0A0A)
    pub fg_muted: Color32,       // Secondary ink (#A3A3A3 / #5C5C5C)
    pub fg_subtle: Color32,      // Tertiary metadata & line numbers (#6E6E6E / #8C8C8C)

    // XyzCode Monochrome Primary CTA
    pub primary_bg: Color32,     // #E5E5E5 (dark) / #171717 (light)
    pub primary_fg: Color32,     // #141414 (dark) / #FAFAFA (light)
    pub primary_hover: Color32,

    // Restrained Semantic Accents (dots, diff, badges)
    pub accent: Color32,         // Subtle focus / unread / AI note (#60A5FA / #2563EB)
    pub accent_surface: Color32,
    pub accent_border: Color32,
    pub accent_fg: Color32,

    pub success: Color32,        // #22C55E / #16A34A
    pub success_surface: Color32,
    pub success_fg: Color32,

    pub warning: Color32,        // #EAB308 / #D97706 (working amber)
    pub warning_surface: Color32,
    pub warning_fg: Color32,

    pub orange: Color32,         // #F97316 (agent-question / Needs you)
    pub orange_surface: Color32,
    pub orange_fg: Color32,

    pub danger: Color32,         // #EF4444 / #DC2626
    pub danger_surface: Color32,
    pub danger_fg: Color32,

    pub purple_surface: Color32,
    pub purple_fg: Color32,

    // XyzCode Exact Diff Gutters (olive-green add, deep crimson del)
    pub diff_add_bg: Color32,
    pub diff_add_fg: Color32,
    pub diff_del_bg: Color32,
    pub diff_del_fg: Color32,
    pub diff_hunk_bg: Color32,
    pub diff_hunk_fg: Color32,
}

impl Palette {
    /// 「星夜冰川 · Midnight Slate & Seafoam Mint」— Crisp Modern Dark Theme (Zero Earthy Mud!)
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell: Color32::from_rgb(11, 15, 21),          // #0B0F15 deep crisp midnight slate
            canvas: Color32::from_rgb(17, 23, 32),         // #111720 clean obsidian-slate canvas
            tab_strip: Color32::from_rgb(14, 19, 27),      // #0E131B seamless header
            card: Color32::from_rgb(22, 30, 41),           // #161E29 crisp dark slate card
            card_elevated: Color32::from_rgb(29, 39, 52),  // #1D2734 elevated slate surface
            card_selected: Color32::from_rgb(22, 46, 50),  // #162E32 fresh seafoam-tinted active
            input_bg: Color32::from_rgb(16, 22, 31),       // #10161F crisp recessed input
            hover_bg: Color32::from_rgb(28, 38, 50),       // #1C2632 clean slate hover

            border: Color32::from_rgb(38, 50, 68),         // #263244 crisp cool hairline
            border_strong: Color32::from_rgb(56, 73, 96),  // #384960 refined tactile outline
            divider: Color32::from_rgb(31, 42, 56),        // #1F2A38 pane seam

            fg: Color32::from_rgb(241, 245, 249),          // #F1F5F9 pure glacier white ink
            fg_muted: Color32::from_rgb(152, 168, 190),    // #98A8BE legible cool slate secondary
            fg_subtle: Color32::from_rgb(106, 122, 144),   // #6A7A90 quiet metadata

            primary_bg: Color32::from_rgb(20, 184, 166),   // #14B8A6 fresh luminous seafoam-teal CTA
            primary_fg: Color32::from_rgb(6, 20, 19),      // #061413 sharp dark ink on teal
            primary_hover: Color32::from_rgb(45, 212, 191),

            accent: Color32::from_rgb(45, 212, 191),       // #2DD4BF clear mint-teal
            accent_surface: Color32::from_rgb(18, 43, 46),
            accent_border: Color32::from_rgb(30, 78, 82),
            accent_fg: Color32::from_rgb(94, 234, 212),

            success: Color32::from_rgb(52, 211, 153),      // #34D399 fresh emerald
            success_surface: Color32::from_rgb(16, 42, 34),
            success_fg: Color32::from_rgb(110, 231, 183),

            warning: Color32::from_rgb(251, 191, 36),
            warning_surface: Color32::from_rgb(46, 36, 16),
            warning_fg: Color32::from_rgb(252, 211, 77),

            orange: Color32::from_rgb(56, 189, 248),       // #38BDF8 sky azure
            orange_surface: Color32::from_rgb(16, 39, 54),
            orange_fg: Color32::from_rgb(125, 211, 252),

            danger: Color32::from_rgb(244, 63, 94),
            danger_surface: Color32::from_rgb(52, 20, 28),
            danger_fg: Color32::from_rgb(253, 164, 175),

            purple_surface: Color32::from_rgb(30, 28, 52),
            purple_fg: Color32::from_rgb(165, 180, 252),

            diff_add_bg: Color32::from_rgb(15, 40, 32),
            diff_add_fg: Color32::from_rgb(110, 231, 183),
            diff_del_bg: Color32::from_rgb(48, 20, 28),
            diff_del_fg: Color32::from_rgb(253, 164, 175),
            diff_hunk_bg: Color32::from_rgb(22, 30, 40),
            diff_hunk_fg: Color32::from_rgb(148, 163, 184),
        }
    }

    /// 「晴空瓷白 · Glacier Porcelain & Seafoam Mint」— Ultra-Fresh Modern Light Theme (ZERO Beige/Mud!)
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell: Color32::from_rgb(244, 247, 250),       // #F4F7FA crisp cool glacier porcelain!
            canvas: Color32::from_rgb(255, 255, 255),      // #FFFFFF pure ceramic white canvas!
            tab_strip: Color32::from_rgb(249, 251, 253),   // #F9FBFD airy frost-white top bar
            card: Color32::from_rgb(255, 255, 255),        // #FFFFFF pure crisp white cards
            card_elevated: Color32::from_rgb(241, 245, 249), // #F1F5F9 Slate-100 segmented track
            card_selected: Color32::from_rgb(255, 255, 255), // Crisp white elevated active row
            input_bg: Color32::from_rgb(255, 255, 255),    // #FFFFFF crisp input well
            hover_bg: Color32::from_rgb(236, 242, 248),    // #ECF2F8 breezy mist hover

            border: Color32::from_rgb(228, 234, 242),      // #E4EAF2 ultra-fine cool hairline
            border_strong: Color32::from_rgb(207, 217, 230), // #CFD9E6 crisp tactile stroke
            divider: Color32::from_rgb(234, 239, 246),     // #EAEFF6 clean light seam

            fg: Color32::from_rgb(15, 23, 42),             // #0F172A razor-crisp Slate-900 ink!
            fg_muted: Color32::from_rgb(71, 85, 105),      // #475569 Slate-600
            fg_subtle: Color32::from_rgb(136, 150, 170),   // #8896AA cool quiet metadata

            primary_bg: Color32::from_rgb(15, 23, 42),     // #0F172A deep midnight-slate button
            primary_fg: Color32::from_rgb(255, 255, 255),  // #FFFFFF pure crisp white text
            primary_hover: Color32::from_rgb(30, 41, 59),  // #1E293B

            accent: Color32::from_rgb(13, 148, 136),       // #0D9488 signature fresh Seafoam-Teal!
            accent_surface: Color32::from_rgb(230, 247, 245), // #E6F7F5 breezy coastal mint tint
            accent_border: Color32::from_rgb(167, 227, 218),
            accent_fg: Color32::from_rgb(15, 110, 101),    // #0F6E65 deep botanical teal

            success: Color32::from_rgb(5, 150, 105),       // #059669 crisp spring emerald
            success_surface: Color32::from_rgb(236, 253, 245),
            success_fg: Color32::from_rgb(4, 120, 87),

            warning: Color32::from_rgb(217, 119, 6),
            warning_surface: Color32::from_rgb(254, 243, 199),
            warning_fg: Color32::from_rgb(180, 83, 9),

            orange: Color32::from_rgb(2, 132, 199),        // #0284C7 clear sky blue (ZERO earthy orange!)
            orange_surface: Color32::from_rgb(224, 242, 254),
            orange_fg: Color32::from_rgb(3, 105, 161),

            danger: Color32::from_rgb(225, 29, 72),
            danger_surface: Color32::from_rgb(255, 241, 242),
            danger_fg: Color32::from_rgb(190, 18, 60),

            purple_surface: Color32::from_rgb(238, 242, 255),
            purple_fg: Color32::from_rgb(67, 56, 202),

            diff_add_bg: Color32::from_rgb(236, 253, 245),
            diff_add_fg: Color32::from_rgb(4, 120, 87),
            diff_del_bg: Color32::from_rgb(255, 241, 242),
            diff_del_fg: Color32::from_rgb(190, 18, 60),
            diff_hunk_bg: Color32::from_rgb(244, 247, 250),
            diff_hunk_fg: Color32::from_rgb(100, 116, 139),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    /// 「北欧晴岚 · Nordic Cobalt」— Swiss Alabaster Light with Refined Cobalt Accent.
    pub fn nordic_mist() -> Self {
        let mut p = Self::light();
        p.shell = Color32::from_rgb(242, 245, 251);        // #F2F5FB Swiss alabaster blue-mist
        p.tab_strip = Color32::from_rgb(248, 250, 254);
        p.card_elevated = Color32::from_rgb(238, 242, 250);
        p.card_selected = Color32::from_rgb(255, 255, 255); // Crisp elevated porcelain active row
        p.hover_bg = Color32::from_rgb(232, 239, 252);
        p.border = Color32::from_rgb(225, 232, 244);
        p.border_strong = Color32::from_rgb(200, 212, 232);
        p.divider = Color32::from_rgb(232, 238, 248);
        p.accent = Color32::from_rgb(37, 99, 235);          // #2563EB crisp Nordic cobalt
        p.accent_surface = Color32::from_rgb(238, 244, 255);
        p.accent_border = Color32::from_rgb(191, 214, 254);
        p.accent_fg = Color32::from_rgb(29, 78, 216);
        p
    }

    /// 「黑曜暖金 · Obsidian Amber」— Warm Leica-Stone Carbon Dark with Champagne Amber Accent.
    pub fn obsidian_amber() -> Self {
        let mut p = Self::dark();
        p.shell = Color32::from_rgb(14, 13, 12);           // #0E0D0C warm obsidian stone
        p.canvas = Color32::from_rgb(21, 20, 19);          // #151413 velvety warm carbon canvas
        p.tab_strip = Color32::from_rgb(17, 16, 15);
        p.card = Color32::from_rgb(28, 26, 24);            // #1C1A18 tactile dark stone card
        p.card_elevated = Color32::from_rgb(36, 33, 30);
        p.card_selected = Color32::from_rgb(46, 37, 22);   // Warm champagne-tinted active row
        p.input_bg = Color32::from_rgb(22, 20, 19);
        p.hover_bg = Color32::from_rgb(35, 32, 29);
        p.border = Color32::from_rgb(48, 44, 40);          // Warm hairline (zero cold blue cast!)
        p.border_strong = Color32::from_rgb(68, 62, 55);
        p.divider = Color32::from_rgb(40, 36, 32);
        p.fg = Color32::from_rgb(246, 243, 238);           // #F6F3EE warm ivory ink
        p.fg_muted = Color32::from_rgb(168, 161, 152);
        p.fg_subtle = Color32::from_rgb(120, 113, 105);
        p.primary_bg = Color32::from_rgb(245, 158, 11);    // #F59E0B champagne amber CTA
        p.primary_fg = Color32::from_rgb(22, 15, 4);
        p.primary_hover = Color32::from_rgb(251, 191, 36);
        p.accent = Color32::from_rgb(245, 158, 11);
        p.accent_surface = Color32::from_rgb(44, 34, 17);
        p.accent_border = Color32::from_rgb(112, 82, 28);
        p.accent_fg = Color32::from_rgb(252, 211, 77);
        p
    }

    /// 「新西兰青岚 · Meadow Breeze」— Fresh Dewy Sage Mist Light with Deep Pine Emerald.
    pub fn meadow_breeze() -> Self {
        let mut p = Self::light();
        p.shell = Color32::from_rgb(240, 246, 242);        // #F0F6F2 dewy alpine sage mist
        p.tab_strip = Color32::from_rgb(247, 251, 248);
        p.card_elevated = Color32::from_rgb(235, 244, 239);
        p.card_selected = Color32::from_rgb(255, 255, 255); // Crisp elevated porcelain active row
        p.hover_bg = Color32::from_rgb(229, 242, 234);
        p.border = Color32::from_rgb(222, 235, 227);
        p.border_strong = Color32::from_rgb(196, 218, 205);
        p.divider = Color32::from_rgb(230, 240, 234);
        p.accent = Color32::from_rgb(5, 150, 105);         // #059669 deep pine emerald
        p.accent_surface = Color32::from_rgb(234, 251, 243);
        p.accent_border = Color32::from_rgb(167, 243, 208);
        p.accent_fg = Color32::from_rgb(4, 120, 87);
        p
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

    v.window_corner_radius = CornerRadius::same(16);
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 90 } else { 22 }),
    };
    v.menu_corner_radius = CornerRadius::same(12);

    v.widgets.noninteractive.bg_fill = p.canvas;
    v.widgets.noninteractive.weak_bg_fill = p.canvas;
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
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    ];
    for path in cjk_candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert("studio_cjk".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "studio_cjk".into());
            fonts.families.entry(FontFamily::Monospace).or_default().push("studio_cjk".into());
            break;
        }
    }

    // Dedicated Hangul / Japanese Kana fallback so 5-language UI (한국어 / 日本語) never shows tofu □□□
    let kr_candidates = [
        "C:\\Windows\\Fonts\\malgun.ttf",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansKR-Regular.otf",
        "/usr/share/fonts/truetype/unfonts-core/UnDotum.ttf",
    ];
    for path in kr_candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert("studio_kr".into(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().push("studio_kr".into());
            fonts.families.entry(FontFamily::Monospace).or_default().push("studio_kr".into());
            break;
        }
    }

    let mono_candidates = [
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        "/System/Library/Fonts/SFNSMono.ttf",
        "/System/Library/Fonts/Menlo.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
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
        "/System/Library/Fonts/Apple Symbols.ttf",
        "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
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

pub fn load_brand_logo_textures(
    ctx: &egui::Context,
) -> (Option<egui::TextureHandle>, Option<egui::TextureHandle>) {
    fn load_one(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
        let img = image::load_from_memory(bytes).ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        let color_img =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
        Some(ctx.load_texture(name, color_img, egui::TextureOptions::LINEAR))
    }
    let light = load_one(ctx, "xyzcode_brand_logo_light", include_bytes!("../icon-light-180.png"));
    let dark = load_one(ctx, "xyzcode_brand_logo_dark", include_bytes!("../icon-dark-180.png"));
    (light, dark)
}
