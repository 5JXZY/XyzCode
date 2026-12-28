//! XyzCode chrome widgets: vector icon actions, app rail, agent rows, tabs, composer send button & bubbles.

use super::{lerp_color, paint_icon, truncate_chars, NavIcon};
use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
/// Subtle XyzCode action chip with 12x12 vector icon + label (used in message footer & composer toolbar).
pub fn chrome_icon_action(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    label: &str,
    color_override: Option<Color32>,
) -> egui::Response {
    let painter = ui.painter();
    let g = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.4), p.fg_muted);
    let w = g.size().x + 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        if hover_t > 0.01 {
            pnt.rect_filled(
                rect,
                CornerRadius::same(5),
                Color32::from_rgba_unmultiplied(p.hover_bg.r(), p.hover_bg.g(), p.hover_bg.b(), (hover_t * 255.0) as u8),
            );
        }
        let col = if let Some(c) = color_override {
            c
        } else {
            lerp_color(p.fg_muted, p.fg, hover_t)
        };
        paint_icon(pnt, egui::pos2(rect.left() + 10.0, rect.center().y), icon, col);
        pnt.text(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(11.4),
            col,
        );
    }
    resp
}

/// XyzCode far-left 44px App Rail icon button (32x32 hit target, subtle active surface, optional dot).
pub fn app_rail_icon_btn(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    tooltip: &str,
    active: bool,
    dot_color: Option<Color32>,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let bg = if active {
            p.accent_surface
        } else if hover_t > 0.01 {
            Color32::from_rgba_unmultiplied(p.hover_bg.r(), p.hover_bg.g(), p.hover_bg.b(), (hover_t * 255.0) as u8)
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(10), bg);
        if active {
            pnt.rect_stroke(
                rect,
                CornerRadius::same(10),
                Stroke::new(1.0_f32, p.accent_border),
                egui::StrokeKind::Inside,
            );
            if rect.left() < 24.0 {
                pnt.rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(rect.left() - 5.0, rect.center().y - 8.0),
                        Vec2::new(3.0, 16.0),
                    ),
                    CornerRadius::same(2),
                    p.accent,
                );
            }
        }
        let col = if active { p.accent } else { lerp_color(p.fg_muted, p.fg, hover_t) };
        paint_icon(pnt, rect.center(), icon, col);
        if let Some(dc) = dot_color {
            pnt.circle_filled(egui::pos2(rect.right() - 6.0, rect.top() + 6.0), 3.0, dc);
        }
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Sleek single-row 34px sidebar navigation item (icon + crisp title + quiet right badge/dot; full summary on hover).
pub fn chrome_nav_row(
    ui: &mut egui::Ui,
    p: &Palette,
    monogram: &str,
    avatar_bg: Color32,
    avatar_fg: Color32,
    title: &str,
    subtitle: &str,
    right_meta: &str,
    status_dot: Option<Color32>,
    active: bool,
) -> bool {
    let width = ui.available_width();
    let height = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let bg = if active {
            p.card_selected
        } else if resp.hovered() {
            p.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(8), bg);
        if active {
            pnt.rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
        }

        // Clean 22x22 icon well (lightweight, high scannability, zero heavy boxes)
        let av_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 8.0, rect.center().y - 11.0),
            Vec2::splat(22.0),
        );
        let icon_col = if active { p.accent } else { p.fg_muted };
        let _ = (avatar_bg, avatar_fg);
        if active {
            pnt.rect_filled(av_rect, CornerRadius::same(6), p.accent_surface);
        }
        let mapped_icon = match monogram {
            "FD" => NavIcon::Layers,
            "WK" => NavIcon::List,
            "WF" => NavIcon::Grid,
            "NT" => NavIcon::Broadcast,
            "AI" => NavIcon::Sliders,
            _ => NavIcon::Folder,
        };
        paint_icon(pnt, av_rect.center(), mapped_icon, icon_col);

        let text_x = av_rect.right() + 8.0;
        let dot_reserve = if status_dot.is_some() { 18.0 } else { 8.0 };
        let meta_reserve = if right_meta.is_empty() {
            dot_reserve
        } else {
            (right_meta.chars().count() as f32 * 7.5 + dot_reserve + 10.0).clamp(32.0, 68.0)
        };
        let max_text_w = (rect.right() - text_x - meta_reserve).max(54.0);
        let title_str = truncate_chars(title, (max_text_w / 7.5) as usize);

        pnt.text(
            egui::pos2(text_x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title_str,
            egui::FontId::proportional(12.5),
            if active { p.fg } else { p.fg_muted },
        );

        let right_cursor = if let Some(dot) = status_dot {
            let c = egui::pos2(rect.right() - 11.0, rect.center().y);
            pnt.circle_filled(c, 4.6, dot.gamma_multiply(0.18));
            pnt.circle_filled(c, 2.7, dot);
            rect.right() - 20.0
        } else {
            rect.right() - 8.0
        };

        if !right_meta.is_empty() {
            pnt.text(
                egui::pos2(right_cursor, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                right_meta,
                egui::FontId::proportional(10.2),
                if status_dot.is_some() { p.accent_fg } else { p.fg_subtle },
            );
        }
    }
    let resp = if !subtitle.is_empty() {
        resp.on_hover_text(subtitle)
    } else {
        resp
    };
    resp.clicked()
}

/// XyzCode indented child row under an Agent (e.g. Home Chat, L2 Inbox, Active Worker).
pub fn chrome_sub_row(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    label: &str,
    right_meta: &str,
    active: bool,
) -> bool {
    let width = ui.available_width();
    let height = 27.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let bg = if active {
            p.card_selected
        } else if resp.hovered() {
            p.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(6), bg);
        // Subtle 1px vertical hierarchy thread guide line
        pnt.line_segment(
            [egui::pos2(rect.left() + 14.0, rect.top()), egui::pos2(rect.left() + 14.0, rect.bottom())],
            Stroke::new(1.0_f32, p.divider),
        );
        let col = if active || resp.hovered() { p.fg } else { p.fg_muted };
        paint_icon(pnt, egui::pos2(rect.left() + 28.0, rect.center().y), icon, p.fg_subtle);
        pnt.text(
            egui::pos2(rect.left() + 43.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            truncate_chars(label, 19),
            egui::FontId::proportional(12.0),
            col,
        );
        if !right_meta.is_empty() {
            pnt.text(
                egui::pos2(rect.right() - 8.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                right_meta,
                egui::FontId::proportional(10.5),
                p.fg_subtle,
            );
        }
    }
    resp.clicked()
}

/// XyzCode 36px pane tab strip button (subtle `#262626` rounded pill when active).
pub fn chrome_pane_tab(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    dot: Option<Color32>,
    active: bool,
) -> bool {
    let painter = ui.painter();
    let g = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), p.fg);
    let dot_w = if dot.is_some() { 14.0 } else { 0.0 };
    let w = g.size().x + 20.0 + dot_w;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let bg = if active {
            p.card
        } else if hover_t > 0.01 {
            Color32::from_rgba_unmultiplied(p.hover_bg.r(), p.hover_bg.g(), p.hover_bg.b(), (hover_t * 255.0) as u8)
        } else {
            Color32::TRANSPARENT
        };
        if active {
            let sh = rect.translate(Vec2::new(0.0, 1.0));
            pnt.rect_filled(sh, CornerRadius::same(8), Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 44 } else { 15 }));
        }
        pnt.rect_filled(rect, CornerRadius::same(8), bg);
        if active {
            pnt.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, p.border_strong), egui::StrokeKind::Inside);
        }
        let mut x = rect.left() + 10.0;
        if let Some(dc) = dot {
            pnt.circle_filled(egui::pos2(x + 3.5, rect.center().y), 3.3, dc);
            x += 12.0;
        }
        let fg = if active { p.fg } else { lerp_color(p.fg_muted, p.fg, hover_t) };
        pnt.text(
            egui::pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.2),
            fg,
        );
    }
    resp.clicked()
}

/// Tactile circular up-arrow Send button (`↑`) with press depression & subtle elevation glow.
pub fn chrome_send_circle_btn(ui: &mut egui::Ui, p: &Palette, enabled: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), sense);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), enabled && resp.hovered(), 0.13);
        let pressed = enabled && resp.is_pointer_button_down_on();
        let press_t = ui.ctx().animate_bool_with_time(resp.id.with("p"), pressed, 0.07);
        let c = rect.center() + Vec2::new(0.0, press_t * 0.8 - hover_t * 0.35 * (1.0 - press_t));
        let (bg, arrow_col) = if enabled {
            (
                lerp_color(lerp_color(p.primary_bg, p.primary_hover, hover_t), p.accent, press_t),
                p.primary_fg,
            )
        } else {
            (p.card_elevated, p.fg_subtle)
        };
        if enabled {
            let sh_a = ((if p.is_dark { 68.0 } else { 24.0 } + hover_t * 18.0) * (1.0 - press_t * 0.85)) as u8;
            if sh_a > 2 {
                pnt.circle_filled(c + Vec2::new(0.0, 1.6), 14.0, Color32::from_rgba_unmultiplied(15, 23, 42, sh_a));
            }
            if hover_t > 0.05 {
                pnt.circle_stroke(
                    c,
                    15.6,
                    Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), (hover_t * 130.0) as u8)),
                );
            }
        }
        pnt.circle_filled(c, 14.0, bg);
        if !enabled {
            pnt.circle_stroke(c, 13.5, Stroke::new(1.0_f32, p.border));
        }
        let st = Stroke::new(1.8_f32, arrow_col);
        pnt.line_segment([egui::pos2(c.x, c.y + 4.8), egui::pos2(c.x, c.y - 4.8)], st);
        pnt.line_segment([egui::pos2(c.x - 4.2, c.y - 0.8), egui::pos2(c.x, c.y - 5.0)], st);
        pnt.line_segment([egui::pos2(c.x + 4.2, c.y - 0.8), egui::pos2(c.x, c.y - 5.0)], st);
    }
    resp
}

/// Apple iMessage / Arc-crafted right-aligned Seafoam-frosted user bubble with subtle directional corner (`se: 5`).
pub fn chrome_user_bubble(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
        let max_w = (ui.available_width() * 0.80).max(160.0);
        let bubble_fill = if p.is_dark {
            Color32::from_rgb(20, 44, 43)
        } else {
            p.accent_surface
        };
        let bubble_shadow = egui::Shadow {
            offset: [0, 1],
            blur: 6,
            spread: 0,
            color: if p.is_dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 48)
            } else {
                Color32::from_rgba_unmultiplied(13, 148, 136, 14)
            },
        };
        Frame::NONE
            .fill(bubble_fill)
            .corner_radius(CornerRadius { nw: 15, ne: 15, sw: 15, se: 5 })
            .shadow(bubble_shadow)
            .stroke(Stroke::new(1.0_f32, p.accent_border))
            .inner_margin(Margin::symmetric(13, 8))
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(text).color(p.fg).size(13.0)).wrap());
                });
            });
    });
}

/// XyzCode `Update from worker <name>` quiet bordered card.
pub fn chrome_worker_update_card(
    ui: &mut egui::Ui,
    p: &Palette,
    worker_title: &str,
    meta: &str,
    summary: &str,
    status_col: Color32,
) {
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, status_col);
                    ui.label(RichText::new("Update from worker").color(p.fg_muted).size(11.8));
                    ui.label(RichText::new(worker_title).color(p.fg).strong().size(12.2));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(meta).color(p.fg_subtle).size(11.0));
                    });
                });
                if !summary.is_empty() {
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(summary).color(p.fg).size(12.8)).wrap());
                }
            });
        });
}


pub fn theme_toggle_pill(ui: &mut egui::Ui, p: &Palette, dark_mode: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let hover_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let bg = if hover_t > 0.01 {
            Color32::from_rgba_unmultiplied(p.hover_bg.r(), p.hover_bg.g(), p.hover_bg.b(), (hover_t * 255.0) as u8)
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(7), bg);
        let c = rect.center();
        let col = lerp_color(p.fg_muted, p.fg, hover_t);
        let s = Stroke::new(1.4_f32, col);
        if dark_mode {
            pnt.circle_stroke(c, 3.4, s);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (dx, dy) = (ang.cos(), ang.sin());
                pnt.line_segment(
                    [egui::pos2(c.x + dx * 5.2, c.y + dy * 5.2), egui::pos2(c.x + dx * 7.2, c.y + dy * 7.2)],
                    s,
                );
            }
        } else {
            pnt.circle_filled(c, 4.8, col);
            pnt.circle_filled(egui::pos2(c.x + 2.4, c.y - 1.6), 4.1, if resp.hovered() { p.hover_bg } else { p.shell });
        }
    }
    resp.on_hover_text(if dark_mode { "切换到浅色主题" } else { "切换到深色主题" })
}

