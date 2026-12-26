//! Orca-Aligned Pure Rust UI Component Kit for FocusDeck Studio.
//! Mirrors stablyai/orca's monochrome Carbon/Paper surfaces, 44px app rail, bot/worktree rows,
//! 36px pane tab strips, right-aligned user bubbles, circular ↑ send CTA, and inline code chips.

use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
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
}

pub fn paint_icon(painter: &egui::Painter, c: egui::Pos2, icon: NavIcon, color: Color32) {
    let s = Stroke::new(1.45_f32, color);
    match icon {
        NavIcon::Layers => {
            // Orca stacked diamond layers icon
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
    }
}

/// Subtle Orca action chip with 12x12 vector icon + label (used in message footer & composer toolbar).
pub fn orca_icon_action(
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
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        if resp.hovered() {
            pnt.rect_filled(rect, CornerRadius::same(5), p.hover_bg);
        }
        let col = if let Some(c) = color_override {
            c
        } else if resp.hovered() {
            p.fg
        } else {
            p.fg_muted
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

/// Orca far-left 44px App Rail icon button (32x32 hit target, subtle active surface, optional dot).
pub fn app_rail_icon_btn(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    tooltip: &str,
    active: bool,
    dot_color: Option<Color32>,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let bg = if active {
            p.card_selected
        } else if resp.hovered() {
            p.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(7), bg);
        let col = if active { p.fg } else if resp.hovered() { p.fg } else { p.fg_muted };
        paint_icon(pnt, rect.center(), icon, col);
        if let Some(dc) = dot_color {
            pnt.circle_filled(egui::pos2(rect.right() - 6.0, rect.top() + 6.0), 3.0, dc);
        }
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Orca signature sidebar Bot/Agent row (28x28 rounded avatar badge + title + 1-line subtitle + right meta/dot).
pub fn orca_bot_row(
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
    let height = 44.0;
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
        pnt.rect_filled(rect, CornerRadius::same(8), bg);

        // 28x28 frosted tinted avatar badge with delicate 1px hairline border
        let av_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 8.0, rect.center().y - 14.0),
            Vec2::splat(28.0),
        );
        pnt.rect_filled(av_rect, CornerRadius::same(7), avatar_bg);
        pnt.rect_stroke(
            av_rect,
            CornerRadius::same(7),
            Stroke::new(1.0_f32, avatar_fg.gamma_multiply(0.32)),
            egui::StrokeKind::Inside,
        );
        pnt.text(
            av_rect.center(),
            egui::Align2::CENTER_CENTER,
            monogram,
            egui::FontId::monospace(10.5),
            avatar_fg,
        );

        let text_x = av_rect.right() + 9.0;
        let max_text_w = (rect.right() - text_x - 36.0).max(60.0);
        let title_str = truncate_chars(title, (max_text_w / 7.5) as usize);
        let sub_str = truncate_chars(subtitle, (max_text_w / 6.5) as usize);

        pnt.text(
            egui::pos2(text_x, rect.top() + 14.0),
            egui::Align2::LEFT_CENTER,
            title_str,
            egui::FontId::proportional(12.6),
            if active || resp.hovered() { p.fg } else { p.fg },
        );
        pnt.text(
            egui::pos2(text_x, rect.top() + 30.0),
            egui::Align2::LEFT_CENTER,
            sub_str,
            egui::FontId::proportional(11.0),
            p.fg_subtle,
        );

        if !right_meta.is_empty() {
            pnt.text(
                egui::pos2(rect.right() - 8.0, rect.top() + 14.0),
                egui::Align2::RIGHT_CENTER,
                right_meta,
                egui::FontId::proportional(10.5),
                p.fg_subtle,
            );
        }
        if let Some(dot) = status_dot {
            let c = egui::pos2(rect.right() - 12.0, rect.top() + 30.0);
            paint_orca_spinner(pnt, c, 3.8, dot, ui.ctx().input(|i| i.time));
        }
    }
    resp.clicked()
}

/// Orca indented child row under an Agent (e.g. Home Chat, L2 Inbox, Active Worker).
pub fn orca_sub_row(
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

/// Orca 36px pane tab strip button (subtle `#262626` rounded pill when active).
pub fn orca_pane_tab(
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
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let bg = if active {
            p.card_elevated
        } else if resp.hovered() {
            p.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        pnt.rect_filled(rect, CornerRadius::same(6), bg);
        if active {
            pnt.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, p.border_strong), egui::StrokeKind::Inside);
            if p.is_dark {
                pnt.line_segment(
                    [egui::pos2(rect.left() + 5.0, rect.top() + 1.0), egui::pos2(rect.right() - 5.0, rect.top() + 1.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
                );
            }
        }
        let mut x = rect.left() + 10.0;
        if let Some(dc) = dot {
            pnt.circle_filled(egui::pos2(x + 3.5, rect.center().y), 3.3, dc);
            x += 12.0;
        }
        let fg = if active || resp.hovered() { p.fg } else { p.fg_muted };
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

/// Orca signature circular up-arrow Send button (`↑`).
pub fn orca_send_circle_btn(ui: &mut egui::Ui, p: &Palette, enabled: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), sense);
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let (bg, arrow_col) = if enabled {
            (if resp.hovered() { p.primary_hover } else { p.primary_bg }, p.primary_fg)
        } else {
            (p.card_elevated, p.fg_subtle)
        };
        let c = rect.center();
        pnt.circle_filled(c, 14.0, bg);
        let st = Stroke::new(1.8_f32, arrow_col);
        pnt.line_segment([egui::pos2(c.x, c.y + 4.8), egui::pos2(c.x, c.y - 4.8)], st);
        pnt.line_segment([egui::pos2(c.x - 4.2, c.y - 0.8), egui::pos2(c.x, c.y - 5.0)], st);
        pnt.line_segment([egui::pos2(c.x + 4.2, c.y - 0.8), egui::pos2(c.x, c.y - 5.0)], st);
    }
    resp
}

/// Orca right-aligned dark pill bubble for user messages.
pub fn orca_user_bubble(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
        let max_w = (ui.available_width() * 0.78).max(160.0);
        Frame::NONE
            .fill(p.card_elevated)
            .corner_radius(CornerRadius::same(14))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(text).color(p.fg).size(13.2)).wrap());
                });
            });
    });
}

/// Orca `Update from worker <name>` quiet bordered card.
pub fn orca_worker_update_card(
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

pub fn pill_badge(ui: &mut egui::Ui, p: &Palette, text: &str, tone: Tone) {
    let (bg, fg) = tone.colors(p);
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(7, 2))
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.25)))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).size(10.8).strong());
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
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::symmetric(15, 13))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

pub fn accent_card(ui: &mut egui::Ui, p: &Palette, tone: Tone, add_contents: impl FnOnce(&mut egui::Ui)) {
    let (_, fg) = tone.colors(p);
    let resp = Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .inner_margin(Margin { left: 17, right: 15, top: 13, bottom: 13 })
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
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

/// Orca Monochrome Primary CTA (`#E6E6E6` fill + `#141414` text in dark; `#171717` + `#FAFAFA` in light).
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
    let w = (24.0 + label_g0.size().x + kbd_w).max(60.0);
    let h = 28.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);

    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let (bg, fg, stroke) = if !enabled {
            (p.card_elevated, p.fg_subtle, Stroke::new(1.0_f32, p.border))
        } else if resp.hovered() {
            (p.primary_hover, p.primary_fg, Stroke::new(1.0_f32, p.primary_hover))
        } else {
            (p.primary_bg, p.primary_fg, Stroke::new(1.0_f32, p.primary_bg))
        };
        pnt.rect_filled(rect, CornerRadius::same(7), bg);
        pnt.rect_stroke(rect, CornerRadius::same(7), stroke, egui::StrokeKind::Inside);

        let lg = pnt.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.2), fg);
        let total = lg.size().x + kbd_w;
        let sx = rect.center().x - total / 2.0;
        pnt.galley(egui::pos2(sx, rect.center().y - lg.size().y / 2.0), lg.clone(), fg);
        if let Some(kg) = kbd_g {
            let cap_rect = egui::Rect::from_min_size(
                egui::pos2(sx + lg.size().x + 6.0, rect.center().y - 8.5),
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
    ui.add(
        egui::Button::new(RichText::new(label).color(p.fg).size(12.2))
            .fill(p.card_elevated)
            .stroke(Stroke::new(1.0_f32, p.border_strong))
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 27.0)),
    )
}

pub fn btn_tone(ui: &mut egui::Ui, p: &Palette, label: &str, tone: Tone) -> egui::Response {
    let (bg, fg) = tone.colors(p);
    ui.add(
        egui::Button::new(RichText::new(label).color(fg).strong().size(12.0))
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.35)))
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 27.0)),
    )
}

pub fn btn_ghost(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.fg_muted).size(12.0))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(0.0, 24.0)),
    )
}

pub fn theme_toggle_pill(ui: &mut egui::Ui, p: &Palette, dark_mode: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let pnt = ui.painter();
        let bg = if resp.hovered() { p.hover_bg } else { Color32::TRANSPARENT };
        pnt.rect_filled(rect, CornerRadius::same(7), bg);
        let c = rect.center();
        let col = if resp.hovered() { p.fg } else { p.fg_muted };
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
        Stroke::new(1.2_f32, p.fg_muted)
    } else {
        Stroke::new(1.0_f32, p.border_strong)
    };
    Frame::NONE
        .fill(p.input_bg)
        .corner_radius(CornerRadius::same(7))
        .stroke(stroke)
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(value)
                    .id(id)
                    .frame(false)
                    .password(password)
                    .hint_text(RichText::new(hint).color(p.fg_subtle))
                    .desired_width(width),
            )
        })
        .inner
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
        Stroke::new(1.2_f32, p.fg_muted)
    } else {
        Stroke::new(1.0_f32, p.border_strong)
    };
    Frame::NONE
        .fill(p.input_bg)
        .corner_radius(CornerRadius::same(8))
        .stroke(stroke)
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(value)
                    .id(id)
                    .frame(false)
                    .desired_rows(rows)
                    .hint_text(RichText::new(hint).color(p.fg_subtle))
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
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

pub fn kpi_tile(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    tag: &str,
    value: &str,
    subtitle: &str,
    progress: f32,
    tone: Tone,
) {
    let (_, accent) = tone.colors(p);
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).color(p.fg_muted).size(11.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(tag).color(p.fg_subtle).size(10.5));
                    });
                });
                ui.add_space(5.0);
                ui.label(RichText::new(value).color(p.fg).strong().size(23.0));
                ui.add_space(7.0);
                let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.5), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(bar_rect, CornerRadius::same(2), p.card_elevated);
                let fill_w = (bar_rect.width() * progress.clamp(0.0, 1.0)).max(if progress > 0.0 { 4.0 } else { 0.0 });
                if fill_w > 0.0 {
                    painter.rect_filled(egui::Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 3.5)), CornerRadius::same(2), accent);
                }
                ui.add_space(6.0);
                ui.label(RichText::new(subtitle).color(p.fg_subtle).size(11.2));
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

/// Orca borderless rich markdown renderer (neutral `#E8E8E8` text, crisp `#222222` inline code chips, hanging-indent bullets).
pub fn rich_markdown_block(ui: &mut egui::Ui, p: &Palette, text: &str) {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            ui.add_space(5.0);
            continue;
        }
        let (is_bullet, content) = if let Some(rest) = trimmed.strip_prefix("• ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("- ") {
            (true, rest)
        } else {
            (false, trimmed)
        };

        let mut job = egui::text::LayoutJob::default();
        let mut rest = content;
        while !rest.is_empty() {
            let next_bold = rest.find("**");
            let next_code = rest.find('`');
            match (next_bold, next_code) {
                (Some(b), c) if c.map(|ci| b < ci).unwrap_or(true) => {
                    if b > 0 {
                        append_plain(&mut job, &rest[..b], p.fg);
                    }
                    let after = &rest[b + 2..];
                    if let Some(end) = after.find("**") {
                        job.append(
                            &after[..end],
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(13.2),
                                color: p.fg,
                                ..Default::default()
                            },
                        );
                        rest = &after[end + 2..];
                    } else {
                        append_plain(&mut job, &rest[b..], p.fg);
                        break;
                    }
                }
                (_, Some(c)) => {
                    if c > 0 {
                        append_plain(&mut job, &rest[..c], p.fg);
                    }
                    let after = &rest[c + 1..];
                    if let Some(end) = after.find('`') {
                        job.append(
                            &format!(" {} ", &after[..end]),
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::monospace(11.8),
                                color: p.fg,
                                background: p.card_elevated,
                                ..Default::default()
                            },
                        );
                        rest = &after[end + 1..];
                    } else {
                        append_plain(&mut job, &rest[c..], p.fg);
                        break;
                    }
                }
                _ => {
                    append_plain(&mut job, rest, p.fg);
                    break;
                }
            }
        }

        if is_bullet {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.add_space(4.0);
                ui.label(RichText::new("•").color(p.fg_muted).size(13.5));
                ui.add(egui::Label::new(job).wrap());
            });
            ui.add_space(2.0);
        } else {
            ui.add(egui::Label::new(job).wrap());
        }
    }
}

fn append_plain(job: &mut egui::text::LayoutJob, s: &str, color: Color32) {
    job.append(
        s,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(13.2),
            color,
            ..Default::default()
        },
    );
}

pub fn floating_toast(ctx: &egui::Context, p: &Palette, msg: &str) -> bool {
    let mut dismiss = false;
    egui::Area::new(egui::Id::new("fd_floating_toast"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -16.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(9))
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

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    if max_chars < 4 || s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Paints a smooth 60fps Orca-style open spinning progress arc (driven by `time_secs`).
pub fn paint_orca_spinner(painter: &egui::Painter, center: egui::Pos2, radius: f32, color: Color32, time_secs: f64) {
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

/// Extension-aware 100% Pure-Rust syntax highlighter for Orca Diff Viewer (Rust / TS / JS / Python / TOML / JSON / Markdown).
pub fn syntax_highlight_code_job(
    p: &Palette,
    file_path: &str,
    code: &str,
    fallback_color: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::monospace(11.2);

    let ext = file_path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let hash_is_comment = matches!(ext.as_str(), "py" | "toml" | "sh" | "bash" | "yml" | "yaml" | "env");
    let is_markdown = matches!(ext.as_str(), "md" | "markdown");

    let (kw_col, str_col, num_col, type_col, cmt_col) = if p.is_dark {
        (
            Color32::from_rgb(192, 132, 252), // violet keywords
            Color32::from_rgb(251, 191, 118), // warm strings & inline code
            Color32::from_rgb(125, 211, 252), // sky numbers
            Color32::from_rgb(147, 197, 253), // blue types / headings
            p.fg_subtle,
        )
    } else {
        (
            Color32::from_rgb(124, 58, 237),
            Color32::from_rgb(180, 83, 9),
            Color32::from_rgb(3, 105, 161),
            Color32::from_rgb(29, 78, 216),
            p.fg_subtle,
        )
    };

    let push = |job: &mut egui::text::LayoutJob, s: &str, color: Color32| {
        if !s.is_empty() {
            job.append(
                s,
                0.0,
                egui::TextFormat {
                    font_id: font.clone(),
                    color,
                    ..Default::default()
                },
            );
        }
    };

    // Markdown headings stay bright accent blue instead of grey comments!
    if is_markdown && code.trim_start().starts_with('#') {
        push(&mut job, code, type_col);
        return job;
    }

    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        // Rust attribute `#[...]` / `#![...]`
        if !hash_is_comment && !is_markdown && bytes[i] == b'#' && i + 1 < len && (bytes[i + 1] == b'[' || bytes[i + 1] == b'!') {
            push(&mut job, &code[i..], kw_col);
            break;
        }
        // Line comment: // or (language-appropriate) #
        if (bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/')
            || (hash_is_comment && bytes[i] == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()))
        {
            push(&mut job, &code[i..], cmt_col);
            break;
        }
        // Quoted string or Markdown backtick code span
        if bytes[i] == b'"' || bytes[i] == b'\'' || (is_markdown && bytes[i] == b'`') {
            let q = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push(&mut job, &code[start..i], str_col);
            continue;
        }
        // Numeric literal
        if bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_') {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_') {
                i += 1;
            }
            push(&mut job, &code[start..i], num_col);
            continue;
        }
        // Identifier / Keyword / PascalCase Type
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let col = if matches!(
                word,
                "pub" | "fn" | "let" | "mut" | "struct" | "enum" | "impl" | "trait" | "use" | "mod"
                    | "match" | "if" | "else" | "for" | "while" | "loop" | "return" | "async"
                    | "await" | "const" | "static" | "type" | "where" | "ref" | "self" | "Self"
                    | "true" | "false" | "export" | "import" | "from" | "function" | "class"
                    | "interface" | "def" | "None" | "Some" | "Ok" | "Err"
            ) {
                kw_col
            } else if word.as_bytes()[0].is_ascii_uppercase() && word.len() > 1 {
                type_col
            } else {
                fallback_color
            };
            push(&mut job, word, col);
            continue;
        }
        let ch = code[i..].chars().next().unwrap();
        let next = i + ch.len_utf8();
        push(&mut job, &code[i..next], fallback_color);
        i = next;
    }

    job
}
