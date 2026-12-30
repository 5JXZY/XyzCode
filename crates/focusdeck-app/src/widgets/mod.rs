//! Core UI primitives: semantic tones, vector icons, spinners, cards, buttons, inputs, KPI tiles & toasts.

mod companion;
mod luxury_egg;
mod chrome;
mod pet_vfx;
mod text;

pub use companion::{
    companion_sidebar_habitat, paint_pet_overlays, paint_species_creature,
    paint_species_creature_tiered, paint_sunlit_meadow, species_colors, CompanionHabitatEvent,
};
pub use luxury_egg::{egg_craft_badge, egg_luxury_palette, egg_narrative_whisper};
pub use pet_vfx::stage_vfx_label;
pub use chrome::{
    app_rail_icon_btn, chrome_nav_row, chrome_icon_action, chrome_pane_tab, chrome_send_circle_btn,
    chrome_sub_row, chrome_user_bubble, chrome_worker_update_card, theme_toggle_pill,
};
pub use text::{
    extract_file_line_refs, middle_ellipsis, rich_markdown_block, syntax_highlight_code_job,
    truncate_chars,
};

use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Brand,
    Success,
    Warning,
    Orange,
    Danger,
    Purple,
}

impl Tone {
    pub fn colors(self, p: &Palette) -> (Color32, Color32) {
        match self {
            Tone::Neutral => (p.card_elevated, p.fg_muted),
            Tone::Brand => (p.accent_surface, p.accent_fg),
            Tone::Success => (p.success_surface, p.success_fg),
            Tone::Warning => (p.warning_surface, p.warning_fg),
            Tone::Orange => (p.orange_surface, p.orange_fg),
            Tone::Danger => (p.danger_surface, p.danger_fg),
            Tone::Purple => (p.purple_surface, p.purple_fg),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavIcon {
    Layers,    // Workspace / Chat + Diff
    Bell,      // Attention / L2 拍板台
    List,      // Workers / 受管会话池
    Shield,    // 7 大金矿 & 体检
    Broadcast, // 14 渠道提醒
    Sliders,   // 模型 & CLI & 护栏
    GitBranch, // Inspector: Changes
    Folder,    // Inspector: Files & Checkpoints
    File,      // File entry
    Terminal,  // Inspector: Terminal
    Brain,     // Inspector: Memory / FTS5
    Copy,      // Action: Copy message
}

pub fn paint_icon(painter: &egui::Painter, c: egui::Pos2, icon: NavIcon, color: Color32) {
    let s = Stroke::new(1.45_f32, color);
    match icon {
        NavIcon::Layers => {
            // XyzCode stacked diamond layers icon
            let top = vec![
                egui::pos2(c.x, c.y - 6.0),
                egui::pos2(c.x + 6.5, c.y - 2.2),
                egui::pos2(c.x, c.y + 1.5),
                egui::pos2(c.x - 6.5, c.y - 2.2),
            ];
            painter.add(egui::Shape::closed_line(top, s));
            painter.line_segment([egui::pos2(c.x - 6.0, c.y + 1.8), egui::pos2(c.x, c.y + 5.2)], s);
            painter.line_segment([egui::pos2(c.x, c.y + 5.2), egui::pos2(c.x + 6.0, c.y + 1.8)], s);
        }
        NavIcon::Bell => {
            // Architectural Lucide-style notification bell (dome + flared rim + clapper)
            let bell = vec![
                egui::pos2(c.x - 4.2, c.y + 2.8),
                egui::pos2(c.x - 3.6, c.y - 2.0),
                egui::pos2(c.x - 1.8, c.y - 4.6),
                egui::pos2(c.x + 1.8, c.y - 4.6),
                egui::pos2(c.x + 3.6, c.y - 2.0),
                egui::pos2(c.x + 4.2, c.y + 2.8),
            ];
            painter.add(egui::Shape::line(bell, s));
            painter.line_segment([egui::pos2(c.x - 5.6, c.y + 3.0), egui::pos2(c.x + 5.6, c.y + 3.0)], s);
            painter.line_segment([egui::pos2(c.x, c.y - 6.0), egui::pos2(c.x, c.y - 4.6)], s);
            painter.circle_filled(egui::pos2(c.x, c.y + 5.2), 1.35, color);
        }
        NavIcon::List => {
            for dy in [-4.0_f32, 0.0, 4.0] {
                painter.circle_filled(egui::pos2(c.x - 5.0, c.y + dy), 1.2, color);
                painter.line_segment([egui::pos2(c.x - 1.5, c.y + dy), egui::pos2(c.x + 5.8, c.y + dy)], s);
            }
        }
        NavIcon::Shield => {
            let pts = vec![
                egui::pos2(c.x, c.y - 6.0),
                egui::pos2(c.x + 5.5, c.y - 3.5),
                egui::pos2(c.x + 4.8, c.y + 2.2),
                egui::pos2(c.x, c.y + 6.2),
                egui::pos2(c.x - 4.8, c.y + 2.2),
                egui::pos2(c.x - 5.5, c.y - 3.5),
            ];
            painter.add(egui::Shape::closed_line(pts, s));
        }
        NavIcon::Broadcast => {
            // Clean Lucide-style radar beacon with symmetric dual signal arcs `((·))`
            painter.circle_filled(c, 1.75, color);
            for r in [3.9_f32, 6.4_f32] {
                let mut left_arc = Vec::with_capacity(5);
                let mut right_arc = Vec::with_capacity(5);
                for k in 0..=4 {
                    let t = -0.68_f32 + (k as f32) * 0.34_f32; // -39 deg .. +39 deg
                    right_arc.push(egui::pos2(c.x + r * t.cos(), c.y + r * t.sin()));
                    left_arc.push(egui::pos2(c.x - r * t.cos(), c.y + r * t.sin()));
                }
                painter.add(egui::Shape::line(right_arc, s));
                painter.add(egui::Shape::line(left_arc, s));
            }
        }
        NavIcon::Sliders => {
            for (dy, kx) in [(-3.8_f32, -2.0_f32), (0.0, 2.5), (3.8, -1.0)] {
                painter.line_segment([egui::pos2(c.x - 5.8, c.y + dy), egui::pos2(c.x + 5.8, c.y + dy)], s);
                painter.circle_filled(egui::pos2(c.x + kx, c.y + dy), 1.9, color);
            }
        }
        NavIcon::GitBranch => {
            painter.circle_stroke(egui::pos2(c.x - 3.2, c.y - 4.2), 1.8, s);
            painter.circle_stroke(egui::pos2(c.x - 3.2, c.y + 4.2), 1.8, s);
            painter.circle_stroke(egui::pos2(c.x + 3.5, c.y - 1.5), 1.8, s);
            painter.line_segment([egui::pos2(c.x - 3.2, c.y - 2.4), egui::pos2(c.x - 3.2, c.y + 2.4)], s);
            painter.line_segment([egui::pos2(c.x + 3.5, c.y + 0.3), egui::pos2(c.x - 3.2, c.y + 3.5)], s);
        }
        NavIcon::Folder => {
            let body = egui::Rect::from_center_size(egui::pos2(c.x, c.y + 1.0), Vec2::new(12.0, 8.2));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment([egui::pos2(c.x - 5.5, c.y - 3.2), egui::pos2(c.x - 1.0, c.y - 3.2)], s);
        }
        NavIcon::File => {
            let body = egui::Rect::from_center_size(c, Vec2::new(9.5, 11.5));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment([egui::pos2(c.x - 2.4, c.y - 1.5), egui::pos2(c.x + 2.4, c.y - 1.5)], s);
            painter.line_segment([egui::pos2(c.x - 2.4, c.y + 1.8), egui::pos2(c.x + 1.4, c.y + 1.8)], s);
        }
        NavIcon::Terminal => {
            let body = egui::Rect::from_center_size(c, Vec2::new(12.5, 10.0));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment([egui::pos2(c.x - 3.5, c.y - 2.0), egui::pos2(c.x - 1.2, c.y)], s);
            painter.line_segment([egui::pos2(c.x - 1.2, c.y), egui::pos2(c.x - 3.5, c.y + 2.0)], s);
            painter.line_segment([egui::pos2(c.x + 0.5, c.y + 2.0), egui::pos2(c.x + 3.8, c.y + 2.0)], s);
        }
        NavIcon::Brain => {
            // Crisp Knowledge Book / Memory Vault icon (open twin pages + center spine)
            let left_page = vec![
                egui::pos2(c.x, c.y - 4.0),
                egui::pos2(c.x - 5.6, c.y - 5.0),
                egui::pos2(c.x - 5.6, c.y + 3.8),
                egui::pos2(c.x, c.y + 4.8),
            ];
            let right_page = vec![
                egui::pos2(c.x, c.y - 4.0),
                egui::pos2(c.x + 5.6, c.y - 5.0),
                egui::pos2(c.x + 5.6, c.y + 3.8),
                egui::pos2(c.x, c.y + 4.8),
            ];
            painter.add(egui::Shape::closed_line(left_page, s));
            painter.add(egui::Shape::closed_line(right_page, s));
            painter.line_segment([egui::pos2(c.x - 3.8, c.y - 1.2), egui::pos2(c.x - 1.6, c.y - 0.8)], s);
            painter.line_segment([egui::pos2(c.x + 1.6, c.y - 0.8), egui::pos2(c.x + 3.8, c.y - 1.2)], s);
        }
        NavIcon::Copy => {
            let back = egui::Rect::from_center_size(egui::pos2(c.x - 1.6, c.y - 1.6), Vec2::splat(7.2));
            let front = egui::Rect::from_center_size(egui::pos2(c.x + 1.6, c.y + 1.6), Vec2::splat(7.2));
            painter.rect_stroke(back, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            painter.rect_stroke(front, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
    }
}


pub fn pill_badge(ui: &mut egui::Ui, p: &Palette, text: &str, tone: Tone) {
    let (bg, fg) = tone.colors(p);
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(7, 2))
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.25)))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(text).color(fg).size(10.8).strong()).extend());
        });
}

pub fn hairline_divider(ui: &mut egui::Ui, p: &Palette) {
    let w = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().line_segment(
        [egui::pos2(rect.left(), rect.center().y), egui::pos2(rect.right(), rect.center().y)],
        Stroke::new(1.0_f32, p.divider),
    );
}

pub fn surface_card(ui: &mut egui::Ui, p: &Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    let sh = egui::Shadow {
        offset: [0, 2],
        blur: 10,
        spread: 0,
        color: if p.is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 44)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 8)
        },
    };
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(14))
        .shadow(sh)
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::symmetric(18, 15))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Theme-Harmonized Editorial Accent Banner Card (adapts seamlessly to all 5 palettes!).
pub fn lime_banner_card(ui: &mut egui::Ui, p: &Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(p.accent_surface)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, p.accent_border))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Smooth linear RGB/RGBA interpolation for 60fps hover/press transitions.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

/// Theme-Adaptive Accent Button (derives live from `p.accent` across all 5 palettes!) with 60fps elevation.
pub fn btn_accent(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let painter = ui.painter();
    let lg0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), Color32::WHITE);
    let w = (28.0 + lg0.size().x).max(68.0);
    let h = 30.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.13);
        let pressed = resp.is_pointer_button_down_on();
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), pressed, 0.07);
        let draw_rect = rect.translate(Vec2::new(0.0, press_t * 0.9 - hover_t * 0.4 * (1.0 - press_t)));
        let idle_bg = p.accent;
        let hov_bg = if p.is_dark {
            lerp_color(p.accent, Color32::WHITE, 0.14)
        } else {
            lerp_color(p.accent, Color32::BLACK, 0.12)
        };
        let prs_bg = lerp_color(p.accent, Color32::BLACK, 0.22);
        let fg = if p.is_dark { p.primary_fg } else { Color32::WHITE };
        let bg = lerp_color(lerp_color(idle_bg, hov_bg, hover_t), prs_bg, press_t);
        let sh_alpha = ((if p.is_dark { 50.0 } else { 28.0 } + hover_t * 18.0) * (1.0 - press_t * 0.8)) as u8;
        if sh_alpha > 2 {
            let sh = draw_rect.translate(Vec2::new(0.0, 1.5 + hover_t * 0.7));
            pnt.rect_filled(
                sh,
                CornerRadius::same(9),
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), sh_alpha),
            );
        }
        pnt.rect_filled(draw_rect, CornerRadius::same(9), bg);
        pnt.line_segment(
            [egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 1.0), egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 1.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, ((44.0 + hover_t * 22.0) * (1.0 - press_t * 0.6)) as u8)),
        );
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), fg);
        pnt.galley(egui::pos2(draw_rect.center().x - lg.size().x / 2.0, draw_rect.center().y - lg.size().y / 2.0), lg, fg);
    }
    resp
}

pub fn accent_card(ui: &mut egui::Ui, p: &Palette, tone: Tone, add_contents: impl FnOnce(&mut egui::Ui)) {
    let (_, fg) = tone.colors(p);
    let resp = Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .inner_margin(Margin { left: 17, right: 15, top: 13, bottom: 13 })
        .show(ui, |ui| {
            let inner_w = (ui.available_width() - 16.0).max(80.0);
            ui.vertical(|ui| {
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                add_contents(ui);
            });
        })
        .response;
    let rect = resp.rect;
    let bar = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 4.0, rect.top() + 9.0),
        Vec2::new(2.5, (rect.height() - 18.0).max(8.0)),
    );
    ui.painter().rect_filled(bar, CornerRadius::same(2), fg);
}

pub fn tinted_card(ui: &mut egui::Ui, p: &Palette, tone: Tone, add_contents: impl FnOnce(&mut egui::Ui)) {
    let (bg, fg) = tone.colors(p);
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.32)))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Restrained Occam's-Razor collapsible accordion section card (`▸ / ▾` header + right badge + smooth toggle).
pub fn collapsible_section(
    ui: &mut egui::Ui,
    p: &Palette,
    id_salt: &str,
    title: &str,
    badge: &str,
    tone: Tone,
    default_open: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    let id = egui::Id::new(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let is_open = state.is_open();

    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(11))
        .stroke(Stroke::new(1.0_f32, if is_open { p.border_strong } else { p.border }))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                let header_rect = ui.available_rect_before_wrap();
                let header_h = 26.0;
                let row_rect = egui::Rect::from_min_size(
                    header_rect.min,
                    Vec2::new(header_rect.width(), header_h),
                );
                let resp = ui.allocate_rect(row_rect, Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        row_rect.expand2(Vec2::new(6.0, 2.0)),
                        CornerRadius::same(7),
                        p.hover_bg,
                    );
                }
                if resp.clicked() {
                    state.toggle(ui);
                }
                let chevron = if state.is_open() { "▾" } else { "▸" };
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(row_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        ui.label(
                            RichText::new(chevron)
                                .color(if state.is_open() { p.accent_fg } else { p.fg_subtle })
                                .strong()
                                .size(13.0),
                        );
                        ui.label(RichText::new(title).color(p.fg).strong().size(13.0));
                        if !badge.is_empty() {
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                pill_badge(ui, p, badge, tone);
                            });
                        }
                    });
                });

                if state.is_open() {
                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(8.0);
                    add_contents(ui);
                }
            });
        });

    state.store(ui.ctx());
    state.is_open()
}

/// Bulk-expands or collapses a group of `collapsible_section` cards cleanly in 1 click.
pub fn set_collapsible_sections_open(ctx: &egui::Context, id_salts: &[&str], open: bool) {
    for salt in id_salts {
        let id = egui::Id::new(*salt);
        let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ctx, id, open);
        st.set_open(open);
        st.store(ctx);
    }
}

/// XyzCode Monochrome Primary CTA (`#E6E6E6` fill + `#141414` text in dark; `#171717` + `#FAFAFA` in light).
pub fn btn_primary(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    btn_primary_kbd(ui, p, label, None, true)
}

pub fn btn_primary_kbd(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    kbd: Option<&str>,
    enabled: bool,
) -> egui::Response {
    let painter = ui.painter();
    let label_g0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), p.primary_fg);
    let kbd_g = kbd.map(|k| {
        painter.layout_no_wrap(k.to_string(), egui::FontId::monospace(10.0), if enabled { p.primary_fg } else { p.fg_subtle })
    });
    let kbd_w = kbd_g.as_ref().map(|g| g.size().x + 10.0 + 6.0).unwrap_or(0.0);
    let w = (28.0 + label_g0.size().x + kbd_w).max(66.0);
    let h = 30.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), enabled && resp.hovered(), 0.13);
        let pressed = enabled && resp.is_pointer_button_down_on();
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), pressed, 0.07);
        let draw_rect = rect.translate(Vec2::new(0.0, press_t * 0.9 - hover_t * 0.35 * (1.0 - press_t)));
        let (bg, fg, stroke) = if !enabled {
            (p.card_elevated, p.fg_subtle, Stroke::new(1.0_f32, p.border))
        } else {
            let c = lerp_color(p.primary_bg, p.primary_hover, hover_t * (1.0 - press_t));
            (c, p.primary_fg, Stroke::new(1.0_f32, c))
        };
        if enabled {
            let sh_a = ((if p.is_dark { 56.0 } else { 24.0 } + hover_t * 16.0) * (1.0 - press_t * 0.85)) as u8;
            if sh_a > 2 {
                let sh = draw_rect.translate(Vec2::new(0.0, 1.5 + hover_t * 0.6));
                pnt.rect_filled(sh, CornerRadius::same(9), Color32::from_rgba_unmultiplied(15, 23, 42, sh_a));
            }
        }
        pnt.rect_filled(draw_rect, CornerRadius::same(9), bg);
        pnt.rect_stroke(draw_rect, CornerRadius::same(9), stroke, egui::StrokeKind::Inside);
        if enabled {
            pnt.line_segment(
                [egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 1.0), egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 1.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, ((36.0 + hover_t * 18.0) * (1.0 - press_t * 0.6)) as u8)),
            );
        }

        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), fg);
        let total = lg.size().x + kbd_w;
        let sx = draw_rect.center().x - total / 2.0;
        pnt.galley(egui::pos2(sx, draw_rect.center().y - lg.size().y / 2.0), lg.clone(), fg);
        if let Some(kg) = kbd_g {
            let cap_rect = egui::Rect::from_min_size(
                egui::pos2(sx + lg.size().x + 6.0, draw_rect.center().y - 8.5),
                Vec2::new(kg.size().x + 8.0, 17.0),
            );
            pnt.rect_filled(cap_rect, CornerRadius::same(4), fg.gamma_multiply(0.14));
            pnt.galley(
                egui::pos2(cap_rect.center().x - kg.size().x / 2.0, cap_rect.center().y - kg.size().y / 2.0),
                kg,
                fg,
            );
        }
    }
    resp
}

pub fn btn_secondary(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let painter = ui.painter();
    let lg0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), p.fg);
    let w = (24.0 + lg0.size().x).max(52.0);
    let h = 29.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.13);
        let pressed = resp.is_pointer_button_down_on();
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), pressed, 0.07);
        let draw_rect = rect.translate(Vec2::new(0.0, press_t * 0.7));
        let sh_a = ((if p.is_dark { 34.0 } else { 12.0 } + hover_t * 10.0) * (1.0 - press_t * 0.85)) as u8;
        if sh_a > 1 {
            let sh = draw_rect.translate(Vec2::new(0.0, 1.0 + hover_t * 0.4));
            pnt.rect_filled(sh, CornerRadius::same(9), Color32::from_rgba_unmultiplied(15, 23, 42, sh_a));
        }
        let fill = lerp_color(lerp_color(p.card, p.hover_bg, hover_t), p.card_elevated, press_t);
        let bdr = lerp_color(p.border, p.border_strong, hover_t.max(press_t));
        pnt.rect_filled(draw_rect, CornerRadius::same(9), fill);
        pnt.rect_stroke(draw_rect, CornerRadius::same(9), Stroke::new(1.0_f32, bdr), egui::StrokeKind::Inside);
        if p.is_dark {
            pnt.line_segment(
                [egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 1.0), egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 1.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, ((14.0 + hover_t * 10.0) * (1.0 - press_t * 0.5)) as u8)),
            );
        }
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), p.fg);
        pnt.galley(egui::pos2(draw_rect.center().x - lg.size().x / 2.0, draw_rect.center().y - lg.size().y / 2.0), lg, p.fg);
    }
    resp
}

pub fn btn_tone(ui: &mut egui::Ui, p: &Palette, label: &str, tone: Tone) -> egui::Response {
    let (bg, fg) = tone.colors(p);
    let painter = ui.painter();
    let lg0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.0), fg);
    let w = (24.0 + lg0.size().x).max(56.0);
    let h = 29.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.13);
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), resp.is_pointer_button_down_on(), 0.07);
        let draw_rect = rect.translate(Vec2::new(0.0, press_t * 0.7));
        let fill = lerp_color(bg, fg.gamma_multiply(0.22), hover_t * 0.35 + press_t * 0.25);
        let bdr = lerp_color(fg.gamma_multiply(0.26), fg.gamma_multiply(0.55), hover_t.max(press_t));
        pnt.rect_filled(draw_rect, CornerRadius::same(9), fill);
        pnt.rect_stroke(draw_rect, CornerRadius::same(9), Stroke::new(1.0_f32, bdr), egui::StrokeKind::Inside);
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.0), fg);
        pnt.galley(egui::pos2(draw_rect.center().x - lg.size().x / 2.0, draw_rect.center().y - lg.size().y / 2.0), lg, fg);
    }
    resp
}

pub fn btn_ghost(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let painter = ui.painter();
    let lg0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.0), p.fg_muted);
    let w = (16.0 + lg0.size().x).max(26.0);
    let h = 26.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), resp.is_pointer_button_down_on(), 0.07);
        if hover_t > 0.01 || press_t > 0.01 {
            let bg = lerp_color(
                Color32::from_rgba_unmultiplied(p.hover_bg.r(), p.hover_bg.g(), p.hover_bg.b(), (hover_t * 255.0) as u8),
                p.card_elevated,
                press_t,
            );
            pnt.rect_filled(rect, CornerRadius::same(7), bg);
        }
        let col = lerp_color(p.fg_muted, p.fg, hover_t.max(press_t));
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.0), col);
        pnt.galley(egui::pos2(rect.center().x - lg.size().x / 2.0, rect.center().y - lg.size().y / 2.0), lg, col);
    }
    resp
}


fn is_example_placeholder_value(s: &str) -> bool {
    let t = s.trim();
    t.contains("example.com") || t == "default-model" || t.starts_with("例如：")
}

pub fn studio_text_input(
    ui: &mut egui::Ui,
    p: &Palette,
    value: &mut String,
    hint: &str,
    password: bool,
    width: f32,
) -> egui::Response {
    let id = ui.make_persistent_id(hint);
    let has_focus = ui.ctx().memory(|m| m.has_focus(id));
    let stroke = if has_focus {
        Stroke::new(1.5_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    let out = Frame::NONE
        .fill(p.input_bg)
        .corner_radius(CornerRadius::same(9))
        .stroke(stroke)
        .inner_margin(Margin::symmetric(11, 6))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(value)
                    .id(id)
                    .frame(false)
                    .password(password)
                    .hint_text(RichText::new(hint).color(p.fg_subtle))
                    .desired_width(width),
            )
        });
    let resp = out.inner;
    // Smart auto-overwrite on focus:
    // 1. Dummy example URLs/placeholders clear automatically on focus so users never backspace them.
    // 2. Pre-filled URLs/endpoints auto-select-all on focus (like a browser address bar) so typing/pasting replaces cleanly!
    if resp.gained_focus() {
        if is_example_placeholder_value(value) {
            value.clear();
        } else if !password && !value.is_empty() && (value.starts_with("http://") || value.starts_with("https://")) {
            let char_len = value.chars().count();
            if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(char_len),
                )));
                state.store(ui.ctx(), id);
            }
        }
    }
    if has_focus {
        ui.painter().rect_stroke(
            out.response.rect.expand(1.5),
            CornerRadius::same(10),
            Stroke::new(2.5_f32, p.accent.gamma_multiply(0.18)),
            egui::StrokeKind::Outside,
        );
    } else if out.response.hovered() {
        ui.painter().rect_stroke(
            out.response.rect,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, p.border_strong),
            egui::StrokeKind::Inside,
        );
    }
    resp
}

pub fn studio_multiline_input(
    ui: &mut egui::Ui,
    p: &Palette,
    value: &mut String,
    hint: &str,
    rows: usize,
) -> egui::Response {
    let id = ui.make_persistent_id(hint);
    let has_focus = ui.ctx().memory(|m| m.has_focus(id));
    let stroke = if has_focus {
        Stroke::new(1.5_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    let out = Frame::NONE
        .fill(p.input_bg)
        .corner_radius(CornerRadius::same(11))
        .stroke(stroke)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(value)
                    .id(id)
                    .frame(false)
                    .desired_rows(rows)
                    .hint_text(RichText::new(hint).color(p.fg_subtle))
                    .desired_width(f32::INFINITY),
            )
        });
    if has_focus {
        ui.painter().rect_stroke(
            out.response.rect.expand(1.5),
            CornerRadius::same(12),
            Stroke::new(2.5_f32, p.accent.gamma_multiply(0.18)),
            egui::StrokeKind::Outside,
        );
    } else if out.response.hovered() {
        ui.painter().rect_stroke(
            out.response.rect,
            CornerRadius::same(11),
            Stroke::new(1.0_f32, p.border_strong),
            egui::StrokeKind::Inside,
        );
    }
    out.inner
}

pub fn studio_toggle_row(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    subtitle: &str,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    ui.allocate_ui(Vec2::new(ui.available_width(), 42.0), |ui| {
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 20.0), Sense::click());
            if resp.clicked() {
                *value = !*value;
                changed = true;
            }
            if ui.is_rect_visible(rect) {
                let pnt = ui.painter();
                let track = if *value { p.primary_bg } else { p.card_elevated };
                let knob = if *value { p.primary_fg } else { p.fg_muted };
                pnt.rect_filled(rect, CornerRadius::same(10), track);
                pnt.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, p.border_strong), egui::StrokeKind::Inside);
                let kx = if *value { rect.right() - 10.0 } else { rect.left() + 10.0 };
                pnt.circle_filled(egui::pos2(kx, rect.center().y), 7.2, knob);
            }
            ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).color(p.fg).strong().size(12.8));
                ui.label(RichText::new(subtitle).color(p.fg_muted).size(11.4));
            });
        });
    });
    changed
}

/// Quiet editorial metric card (no decorative fake progress bars!).
pub fn kpi_tile(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    tag: &str,
    value: &str,
    subtitle: &str,
    _progress: f32,
    tone: Tone,
) {
    let (_, accent) = tone.colors(p);
    let tile_shadow = egui::Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: if p.is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 56)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 10)
        },
    };
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(11))
        .shadow(tile_shadow)
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::symmetric(15, 13))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if tone != Tone::Neutral {
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 2.8, accent);
                    }
                    ui.label(RichText::new(label).color(p.fg_muted).size(11.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(tag).color(p.fg_subtle).size(10.4));
                    });
                });
                ui.add_space(7.0);
                ui.label(RichText::new(value).color(p.fg).strong().size(23.5));
                ui.add_space(4.0);
                ui.label(RichText::new(subtitle).color(p.fg_subtle).size(10.8));
            });
        });
}

pub fn page_header(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    subtitle: &str,
    right_slot: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(RichText::new(title).color(p.fg).strong().size(19.5));
            ui.label(RichText::new(subtitle).color(p.fg_muted).size(12.0));
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), right_slot);
    });
    ui.add_space(14.0);
}

pub fn empty_state(
    ui: &mut egui::Ui,
    p: &Palette,
    headline: &str,
    detail: &str,
    cta_label: Option<&str>,
) -> bool {
    let mut clicked = false;
    surface_card(ui, p, |ui| {
        ui.add_space(24.0);
        ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
            let c = r.center();
            let pnt = ui.painter();
            pnt.circle_filled(c, 20.0, p.success_surface);
            let ck = Stroke::new(2.0_f32, p.success_fg);
            pnt.line_segment([egui::pos2(c.x - 6.0, c.y + 0.5), egui::pos2(c.x - 1.5, c.y + 5.0)], ck);
            pnt.line_segment([egui::pos2(c.x - 1.5, c.y + 5.0), egui::pos2(c.x + 7.0, c.y - 5.0)], ck);
            ui.add_space(10.0);
            ui.label(RichText::new(headline).color(p.fg).strong().size(15.0));
            ui.add_space(4.0);
            ui.label(RichText::new(detail).color(p.fg_muted).size(12.5));
            if let Some(cta) = cta_label {
                ui.add_space(12.0);
                if btn_primary(ui, p, cta).clicked() {
                    clicked = true;
                }
            }
        });
        ui.add_space(24.0);
    });
    clicked
}

/// XyzCode borderless rich markdown renderer (neutral `#E8E8E8` text, crisp `#222222` inline code chips, hanging-indent bullets).

/// Smart semantic floating toast with auto-detected status dot & silky bottom countdown hairline!
pub fn floating_toast_with_progress(ctx: &egui::Context, p: &Palette, msg: &str, remaining_ratio: f32) -> bool {
    let mut dismiss = false;
    let (dot_col, icon_txt) = if msg.contains("失败") || msg.contains("错误") || msg.contains("拦截") || msg.contains("高危") {
        (p.danger, "!")
    } else if msg.contains("⚠") || msg.contains("提醒") || msg.contains("未审") || msg.contains("停止") {
        (p.warning, "!")
    } else {
        (p.success, "✓")
    };
    egui::Area::new(egui::Id::new("fd_floating_toast"))
        .anchor(egui::Align2::RIGHT_TOP, Vec2::new(-18.0, 50.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let toast_shadow = egui::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: if p.is_dark {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 145)
                } else {
                    Color32::from_rgba_unmultiplied(15, 23, 42, 28)
                },
            };
            let out = Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(11))
                .shadow(toast_shadow)
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .inner_margin(Margin { left: 12, right: 8, top: 8, bottom: 10 })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 8.0, dot_col.gamma_multiply(0.18));
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            icon_txt,
                            egui::FontId::proportional(10.0),
                            dot_col,
                        );
                        ui.label(RichText::new(msg).color(p.fg).size(12.2));
                        if btn_ghost(ui, p, "×").clicked() {
                            dismiss = true;
                        }
                    });
                });
            // Subtle bottom countdown progress bar
            let rect = out.response.rect;
            let bar_w = ((rect.width() - 16.0) * remaining_ratio.clamp(0.0, 1.0)).max(0.0);
            if bar_w > 1.0 {
                let bar = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 8.0, rect.bottom() - 2.5),
                    Vec2::new(bar_w, 2.0),
                );
                ui.painter().rect_filled(bar, CornerRadius::same(1), dot_col.gamma_multiply(0.75));
            }
        });
    dismiss
}

/// High-craft variable-sweep 60fps loading spinner (subtle track ring + breathing arc + luminous head dot).
pub fn paint_chrome_spinner(painter: &egui::Painter, center: egui::Pos2, radius: f32, color: Color32, time_secs: f64) {
    let t = time_secs as f32;
    let stroke_w = (radius * 0.28).clamp(1.3, 2.2);
    painter.circle_stroke(center, radius, Stroke::new(stroke_w, color.gamma_multiply(0.20)));
    let start = t * 4.4 + (t * 2.1).sin() * 0.55;
    let sweep = std::f32::consts::PI * (1.05 + 0.45 * (t * 2.4).cos());
    let steps = 20;
    let mut pts = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let a = start + sweep * (k as f32 / steps as f32);
        pts.push(egui::pos2(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(stroke_w, color)));
    let head_a = start + sweep;
    painter.circle_filled(
        egui::pos2(center.x + head_a.cos() * radius, center.y + head_a.sin() * radius),
        stroke_w * 0.62,
        color,
    );
}

/// Silky horizontal shimmer skeleton bar for waiting / streaming states (zero heavy layout shift).
pub fn paint_shimmer_bar(ui: &mut egui::Ui, p: &Palette, width: f32, height: f32, phase_offset: f32, time_secs: f64) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width.max(36.0), height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pnt = ui.painter().with_clip_rect(rect);
    let base = if p.is_dark { p.card_elevated } else { Color32::from_rgb(232, 238, 242) };
    let r = (height * 0.5).clamp(3.0, 8.0) as u8;
    pnt.rect_filled(rect, CornerRadius::same(r), base);
    let sweep = (((time_secs as f32) * 0.85 + phase_offset) % 1.45) - 0.25;
    let band_w = (rect.width() * 0.34).clamp(36.0, 140.0);
    let cx = rect.left() + sweep * rect.width();
    let glow = if p.is_dark {
        Color32::from_rgba_unmultiplied(94, 234, 212, 34)
    } else {
        Color32::from_rgba_unmultiplied(13, 148, 136, 30)
    };
    let band = egui::Rect::from_center_size(egui::pos2(cx, rect.center().y), Vec2::new(band_w, height));
    pnt.rect_filled(band, CornerRadius::same(r), glow);
}

/// Layout-stable button whose width NEVER jumps when toggling between idle and busy labels (with live inline spinner!).
pub fn btn_stable_busy(
    ui: &mut egui::Ui,
    p: &Palette,
    idle_label: &str,
    busy_label: &str,
    is_busy: bool,
    min_width: f32,
) -> egui::Response {
    let label = if is_busy { busy_label } else { idle_label };
    let painter = ui.painter();
    let lg0 = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.8), p.primary_fg);
    let spin_w = if is_busy { 18.0 } else { 0.0 };
    let w = (24.0 + lg0.size().x + spin_w).max(min_width);
    let h = 29.0;
    let sense = if is_busy { Sense::hover() } else { Sense::click() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    if !is_busy && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), !is_busy && resp.hovered(), 0.13);
        let fill = if is_busy { p.card_elevated } else { lerp_color(p.primary_bg, p.primary_hover, hover_t) };
        let fg = if is_busy { p.fg_muted } else { p.primary_fg };
        let bdr = if is_busy { p.border } else { fill };
        pnt.rect_filled(rect, CornerRadius::same(8), fill);
        pnt.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, bdr), egui::StrokeKind::Inside);
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.8), fg);
        let total = lg.size().x + spin_w;
        let sx = rect.center().x - total / 2.0;
        if is_busy {
            let t = ui.input(|i| i.time);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            paint_chrome_spinner(pnt, egui::pos2(sx + 5.5, rect.center().y), 4.8, p.accent, t);
            pnt.galley(egui::pos2(sx + 16.0, rect.center().y - lg.size().y / 2.0), lg, fg);
        } else {
            pnt.galley(egui::pos2(sx, rect.center().y - lg.size().y / 2.0), lg, fg);
        }
    }
    resp
}

