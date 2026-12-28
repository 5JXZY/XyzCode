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
    Grid,      // 职业包 & 工作流
    Broadcast, // 14 渠道提醒
    Sliders,   // 模型 & CLI & 护栏
    GitBranch, // Inspector: Changes
    Folder,    // Inspector: Files & Checkpoints
    File,      // File entry
    Terminal,  // Inspector: Terminal
    Brain,     // Inspector: Memory / FTS5
    Copy,      // Action: Copy message
    #[allow(dead_code)]
    Lock,      // 安全与网关 (Vault / 3-State Packs / Local API & MCP / Remote Pairing)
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
            painter.circle_stroke(egui::pos2(c.x, c.y - 0.8), 4.4, s);
            painter.line_segment([egui::pos2(c.x - 5.5, c.y + 3.8), egui::pos2(c.x + 5.5, c.y + 3.8)], s);
            painter.circle_filled(egui::pos2(c.x, c.y + 5.8), 1.3, color);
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
        NavIcon::Grid => {
            for (dx, dy) in [(-3.2_f32, -3.2_f32), (3.2, -3.2), (-3.2, 3.2), (3.2, 3.2)] {
                let r = egui::Rect::from_center_size(egui::pos2(c.x + dx, c.y + dy), Vec2::splat(4.6));
                painter.rect_stroke(r, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            }
        }
        NavIcon::Broadcast => {
            painter.circle_filled(c, 1.8, color);
            painter.circle_stroke(c, 4.5, s);
            painter.line_segment([egui::pos2(c.x - 6.8, c.y - 2.0), egui::pos2(c.x - 6.8, c.y + 2.0)], s);
            painter.line_segment([egui::pos2(c.x + 6.8, c.y - 2.0), egui::pos2(c.x + 6.8, c.y + 2.0)], s);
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
            painter.circle_stroke(c, 5.4, s);
            painter.circle_filled(egui::pos2(c.x - 1.8, c.y - 1.0), 1.1, color);
            painter.circle_filled(egui::pos2(c.x + 1.8, c.y - 1.0), 1.1, color);
            painter.line_segment([egui::pos2(c.x - 2.0, c.y + 2.0), egui::pos2(c.x + 2.0, c.y + 2.0)], s);
        }
        NavIcon::Copy => {
            let back = egui::Rect::from_center_size(egui::pos2(c.x - 1.6, c.y - 1.6), Vec2::splat(7.2));
            let front = egui::Rect::from_center_size(egui::pos2(c.x + 1.6, c.y + 1.6), Vec2::splat(7.2));
            painter.rect_stroke(back, CornerRadius::same(1), s, egui::StrokeKind::Middle);
            painter.rect_stroke(front, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
        NavIcon::Lock => {
            let body = egui::Rect::from_center_size(egui::pos2(c.x, c.y + 2.2), Vec2::new(9.2, 6.8));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            let pts: Vec<egui::Pos2> = (0..=8)
                .map(|i| {
                    let a = std::f32::consts::PI + (i as f32 / 8.0) * std::f32::consts::PI;
                    egui::pos2(c.x + a.cos() * 3.1, c.y - 1.2 + a.sin() * 3.2)
                })
                .collect();
            painter.add(egui::Shape::line(pts, s));
            painter.circle_filled(egui::pos2(c.x, c.y + 2.2), 1.1, color);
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

/// Fresh Seafoam Mist Editorial Banner Card (`#EAFBF5` + crisp mint border, zero garish yellow!).
pub fn lime_banner_card(ui: &mut egui::Ui, p: &Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    let fill = if p.is_dark { p.accent_surface } else { Color32::from_rgb(234, 251, 245) };
    let stroke_col = if p.is_dark { p.accent_border } else { Color32::from_rgb(183, 233, 220) };
    Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, stroke_col))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Signature Fresh Seafoam-Teal Accent Button (`#0D9488`) for focal moments (Hatch, Open Chest, Toss Ball).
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
        let pressed = resp.is_pointer_button_down_on();
        let draw_rect = if pressed { rect.translate(Vec2::new(0.0, 0.8)) } else { rect };
        let (bg, fg) = if p.is_dark {
            let c = if pressed {
                Color32::from_rgb(13, 148, 136)
            } else if resp.hovered() {
                Color32::from_rgb(45, 212, 191)
            } else {
                Color32::from_rgb(20, 184, 166)
            };
            (c, Color32::from_rgb(6, 20, 19))
        } else {
            let c = if pressed {
                Color32::from_rgb(17, 94, 89)
            } else if resp.hovered() {
                Color32::from_rgb(15, 118, 110)
            } else {
                Color32::from_rgb(13, 148, 136)
            };
            (c, Color32::WHITE)
        };
        if !pressed {
            let sh = draw_rect.translate(Vec2::new(0.0, 1.5));
            pnt.rect_filled(sh, CornerRadius::same(9), Color32::from_rgba_unmultiplied(13, 148, 136, if p.is_dark { 55 } else { 34 }));
        }
        pnt.rect_filled(draw_rect, CornerRadius::same(9), bg);
        pnt.line_segment(
            [egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 1.0), egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 1.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if pressed { 18 } else { 44 })),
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
        let pressed = enabled && resp.is_pointer_button_down_on();
        let draw_rect = if pressed { rect.translate(Vec2::new(0.0, 0.8)) } else { rect };
        let (bg, fg, stroke) = if !enabled {
            (p.card_elevated, p.fg_subtle, Stroke::new(1.0_f32, p.border))
        } else if pressed {
            (p.primary_bg, p.primary_fg, Stroke::new(1.0_f32, p.primary_bg))
        } else if resp.hovered() {
            (p.primary_hover, p.primary_fg, Stroke::new(1.0_f32, p.primary_hover))
        } else {
            (p.primary_bg, p.primary_fg, Stroke::new(1.0_f32, p.primary_bg))
        };
        if enabled && !pressed {
            let sh = draw_rect.translate(Vec2::new(0.0, 1.5));
            pnt.rect_filled(sh, CornerRadius::same(9), Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 60 } else { 26 }));
        }
        pnt.rect_filled(draw_rect, CornerRadius::same(9), bg);
        pnt.rect_stroke(draw_rect, CornerRadius::same(9), stroke, egui::StrokeKind::Inside);
        if enabled {
            // Crisp 1px Apple-style top inner highlight sheen
            pnt.line_segment(
                [egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 1.0), egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 1.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if pressed { 14 } else { 36 })),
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
        let pressed = resp.is_pointer_button_down_on();
        let draw_rect = if pressed { rect.translate(Vec2::new(0.0, 0.7)) } else { rect };
        if !pressed {
            let sh = draw_rect.translate(Vec2::new(0.0, 1.0));
            pnt.rect_filled(sh, CornerRadius::same(9), Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 36 } else { 12 }));
        }
        let fill = if pressed { p.card_elevated } else if resp.hovered() { p.hover_bg } else { p.card };
        let bdr = if resp.hovered() || pressed { p.border_strong } else { p.border };
        pnt.rect_filled(draw_rect, CornerRadius::same(9), fill);
        pnt.rect_stroke(draw_rect, CornerRadius::same(9), Stroke::new(1.0_f32, bdr), egui::StrokeKind::Inside);
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), p.fg);
        pnt.galley(egui::pos2(draw_rect.center().x - lg.size().x / 2.0, draw_rect.center().y - lg.size().y / 2.0), lg, p.fg);
    }
    resp
}

pub fn btn_tone(ui: &mut egui::Ui, p: &Palette, label: &str, tone: Tone) -> egui::Response {
    let (bg, fg) = tone.colors(p);
    ui.add(
        egui::Button::new(RichText::new(label).color(fg).strong().size(12.0))
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.24)))
            .corner_radius(CornerRadius::same(9))
            .min_size(Vec2::new(0.0, 29.0)),
    )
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
        if resp.is_pointer_button_down_on() {
            pnt.rect_filled(rect, CornerRadius::same(7), p.card_elevated);
        } else if resp.hovered() {
            pnt.rect_filled(rect, CornerRadius::same(7), p.hover_bg);
        }
        let col = if resp.hovered() { p.fg } else { p.fg_muted };
        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.0), col);
        pnt.galley(egui::pos2(rect.center().x - lg.size().x / 2.0, rect.center().y - lg.size().y / 2.0), lg, col);
    }
    resp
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
    out.inner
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
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).color(p.fg_muted).size(11.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(tag).color(p.fg_subtle).size(10.4));
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(value).color(p.fg).strong().size(22.0));
                    if tone != Tone::Neutral {
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 2.8, accent);
                    }
                });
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
            ui.label(RichText::new(title).color(p.fg).strong().size(17.5));
            ui.label(RichText::new(subtitle).color(p.fg_muted).size(12.2));
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), right_slot);
    });
    ui.add_space(10.0);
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

pub fn floating_toast(ctx: &egui::Context, p: &Palette, msg: &str) -> bool {
    let mut dismiss = false;
    egui::Area::new(egui::Id::new("fd_floating_toast"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -16.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let toast_shadow = egui::Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: if p.is_dark {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 120)
                } else {
                    Color32::from_rgba_unmultiplied(15, 23, 42, 24)
                },
            };
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(10))
                .shadow(toast_shadow)
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.5, p.success);
                        ui.label(RichText::new(msg).color(p.fg).size(12.2));
                        if btn_ghost(ui, p, "×").clicked() {
                            dismiss = true;
                        }
                    });
                });
        });
    dismiss
}


pub fn paint_chrome_spinner(painter: &egui::Painter, center: egui::Pos2, radius: f32, color: Color32, time_secs: f64) {
    let start = (time_secs as f32) * 4.5;
    let sweep = std::f32::consts::PI * 1.45;
    let steps = 12;
    let mut pts = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let a = start + sweep * (k as f32 / steps as f32);
        pts.push(egui::pos2(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.5_f32, color)));
}

/// Layout-stable button whose width NEVER jumps when toggling between idle and busy labels!
pub fn btn_stable_busy(
    ui: &mut egui::Ui,
    p: &Palette,
    idle_label: &str,
    busy_label: &str,
    is_busy: bool,
    min_width: f32,
) -> egui::Response {
    let label = if is_busy { busy_label } else { idle_label };
    let fill = if is_busy { p.card_elevated } else { p.primary_bg };
    let fg = if is_busy { p.fg_muted } else { p.primary_fg };
    ui.add_enabled(
        !is_busy,
        egui::Button::new(RichText::new(label).color(fg).strong().size(11.8))
            .min_size(Vec2::new(min_width, 28.0))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, if is_busy { p.border } else { p.primary_bg }))
            .corner_radius(CornerRadius::same(8)),
    )
}

