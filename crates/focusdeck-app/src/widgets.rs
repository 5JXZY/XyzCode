//! Custom Studio UI Component Kit — Apple Sequoia × Linear × Zed Design Language.
//! Every widget uses custom-painted rounded surfaces, 1px hairline strokes, and strict contrast tokens.

use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Brand,
    Success,
    Warning,
    Danger,
    Purple,
}

impl Tone {
    pub fn colors(self, p: &Palette) -> (Color32, Color32) {
        match self {
            Tone::Neutral => (p.card_elevated, p.fg_muted),
            Tone::Brand => (p.brand_surface, p.brand_fg),
            Tone::Success => (p.success_surface, p.success_fg),
            Tone::Warning => (p.warning_surface, p.warning_fg),
            Tone::Danger => (p.danger_surface, p.danger_fg),
            Tone::Purple => (p.purple_surface, p.purple_fg),
        }
    }
}

/// Renders a crisp translucent semantic pill badge (ZCode DESIGN.md compliant).
pub fn pill_badge(ui: &mut egui::Ui, p: &Palette, text: &str, tone: Tone) {
    let (bg, fg) = tone.colors(p);
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(8, 2))
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.28)))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).size(11.0).strong());
        });
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavIcon {
    Chat,
    Inbox,
    Workers,
    Shield,
    Briefcase,
    Bell,
    Sliders,
    Folder,
    File,
}

/// Paints a crisp 14x14 Linear / Zed style vector stroke icon (zero font glyph dependencies!).
fn paint_nav_icon(painter: &egui::Painter, center: egui::Pos2, icon: NavIcon, color: Color32) {
    let s = Stroke::new(1.5_f32, color);
    let r = 5.5_f32;
    match icon {
        NavIcon::Chat => {
            let rect = egui::Rect::from_center_size(egui::pos2(center.x, center.y - 0.5), Vec2::new(12.0, 9.5));
            painter.rect_stroke(rect, CornerRadius::same(3), s, egui::StrokeKind::Middle);
            painter.line_segment(
                [egui::pos2(center.x - 3.0, center.y + 4.2), egui::pos2(center.x - 4.5, center.y + 6.5)],
                s,
            );
        }
        NavIcon::Inbox => {
            let rect = egui::Rect::from_center_size(center, Vec2::new(12.0, 10.5));
            painter.rect_stroke(rect, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment(
                [egui::pos2(rect.left() + 1.0, center.y + 0.5), egui::pos2(center.x - 2.5, center.y + 0.5)],
                s,
            );
            painter.line_segment(
                [egui::pos2(center.x + 2.5, center.y + 0.5), egui::pos2(rect.right() - 1.0, center.y + 0.5)],
                s,
            );
            painter.line_segment(
                [egui::pos2(center.x - 2.5, center.y + 0.5), egui::pos2(center.x, center.y + 2.6)],
                s,
            );
            painter.line_segment(
                [egui::pos2(center.x, center.y + 2.6), egui::pos2(center.x + 2.5, center.y + 0.5)],
                s,
            );
        }
        NavIcon::Workers => {
            // 3 stacked horizontal layers
            for dy in [-3.8_f32, 0.0, 3.8] {
                painter.line_segment(
                    [egui::pos2(center.x - 5.5, center.y + dy), egui::pos2(center.x + 5.5, center.y + dy)],
                    s,
                );
            }
            painter.circle_filled(egui::pos2(center.x - 2.5, center.y - 3.8), 1.6, color);
            painter.circle_filled(egui::pos2(center.x + 2.5, center.y), 1.6, color);
            painter.circle_filled(egui::pos2(center.x - 1.0, center.y + 3.8), 1.6, color);
        }
        NavIcon::Shield => {
            // Clean diamond / diagnostic prism
            let pts = vec![
                egui::pos2(center.x, center.y - r),
                egui::pos2(center.x + r, center.y),
                egui::pos2(center.x, center.y + r),
                egui::pos2(center.x - r, center.y),
            ];
            painter.add(egui::Shape::closed_line(pts, s));
            painter.circle_filled(center, 1.7, color);
        }
        NavIcon::Briefcase => {
            let body = egui::Rect::from_center_size(egui::pos2(center.x, center.y + 1.0), Vec2::new(12.0, 8.5));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            let handle = egui::Rect::from_center_size(egui::pos2(center.x, center.y - 4.2), Vec2::new(5.5, 3.0));
            painter.rect_stroke(handle, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
        NavIcon::Bell => {
            painter.circle_stroke(egui::pos2(center.x, center.y - 0.8), 4.4, s);
            painter.line_segment(
                [egui::pos2(center.x - 5.5, center.y + 3.6), egui::pos2(center.x + 5.5, center.y + 3.6)],
                s,
            );
            painter.circle_filled(egui::pos2(center.x, center.y + 5.6), 1.3, color);
        }
        NavIcon::Sliders => {
            let rect = egui::Rect::from_center_size(center, Vec2::new(11.0, 11.0));
            painter.rect_stroke(rect, CornerRadius::same(3), s, egui::StrokeKind::Middle);
            painter.circle_stroke(center, 2.3, s);
        }
        NavIcon::Folder => {
            let body = egui::Rect::from_center_size(egui::pos2(center.x, center.y + 1.0), Vec2::new(12.0, 8.5));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment(
                [egui::pos2(center.x - 5.5, center.y - 3.2), egui::pos2(center.x - 1.0, center.y - 3.2)],
                s,
            );
        }
        NavIcon::File => {
            let body = egui::Rect::from_center_size(center, Vec2::new(9.5, 11.5));
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Middle);
            painter.line_segment(
                [egui::pos2(center.x - 2.4, center.y - 1.5), egui::pos2(center.x + 2.4, center.y - 1.5)],
                s,
            );
            painter.line_segment(
                [egui::pos2(center.x - 2.4, center.y + 1.8), egui::pos2(center.x + 1.4, center.y + 1.8)],
                s,
            );
        }
    }
}

/// Renders a Linear / Zed style sidebar navigation rail item with custom vector icon, glowing accent bar & counter pill.
pub fn nav_rail_item(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    label: &str,
    badge: Option<(&str, Tone)>,
    active: bool,
) -> bool {
    let width = ui.available_width();
    let height = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());

    let hovered = resp.hovered();
    let bg = if active {
        p.card_selected
    } else if hovered {
        p.hover_bg
    } else {
        Color32::TRANSPARENT
    };

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(8), bg);
        if active {
            painter.rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, p.brand_border),
                egui::StrokeKind::Inside,
            );
            // Crisp 3px left brand accent rail
            let bar = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 2.0, rect.top() + 7.0),
                Vec2::new(3.0, height - 14.0),
            );
            painter.rect_filled(bar, CornerRadius::same(2), p.brand);
        }

        let text_color = if active || hovered { p.fg } else { p.fg_muted };
        let icon_color = if active { p.brand_fg } else if hovered { p.fg } else { p.fg_subtle };

        paint_nav_icon(painter, egui::pos2(rect.left() + 19.0, rect.center().y), icon, icon_color);
        painter.text(
            egui::pos2(rect.left() + 36.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            text_color,
        );

        if let Some((b_txt, b_tone)) = badge {
            let (b_bg, b_fg) = b_tone.colors(p);
            let galley = painter.layout_no_wrap(b_txt.to_string(), egui::FontId::proportional(10.5), b_fg);
            let pill_w = (galley.size().x + 12.0).max(20.0);
            let pill_h = 18.0;
            let pill_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - pill_w - 8.0, rect.center().y - pill_h / 2.0),
                Vec2::new(pill_w, pill_h),
            );
            painter.rect_filled(pill_rect, CornerRadius::same(9), b_bg);
            painter.galley(
                egui::pos2(
                    pill_rect.center().x - galley.size().x / 2.0,
                    pill_rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                b_fg,
            );
        }
    }

    resp.clicked()
}

/// Renders an Apple Sequoia style segmented pill switcher (`options`: slice of `(value, label)`).
pub fn segmented_pill<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    p: &Palette,
    current: &mut T,
    options: &[(T, &str)],
) -> bool {
    let mut changed = false;
    Frame::NONE
        .fill(p.input_bg)
        .corner_radius(CornerRadius::same(9))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for &(val, label) in options {
                    let active = *current == val;
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .size(12.2)
                            .strong()
                            .color(if active { Color32::WHITE } else { p.fg_muted }),
                    )
                    .fill(if active { p.brand } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 24.0));
                    if ui.add(btn).clicked() && !active {
                        *current = val;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Elevated rounded content card with 1px hairline border and guaranteed vertical inner layout.
pub fn surface_card(ui: &mut egui::Ui, p: &Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(11))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Elevated card with a subtle colored surface tint and guaranteed vertical inner layout.
pub fn tinted_card(ui: &mut egui::Ui, p: &Palette, tone: Tone, add_contents: impl FnOnce(&mut egui::Ui)) {
    let (bg, fg) = tone.colors(p);
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(11))
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.32)))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

/// Renders a cleanly centered top-down vertical column up to `max_w` (prevents horizontal-layout bleed).
pub fn centered_column(ui: &mut egui::Ui, max_w: f32, add_contents: impl FnOnce(&mut egui::Ui, f32)) {
    let avail = ui.available_width();
    let col_w = avail.min(max_w).max(280.0);
    let pad = ((avail - col_w) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if pad > 0.0 {
            ui.add_space(pad);
        }
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, 0.0),
            egui::Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(col_w);
                add_contents(ui, col_w);
            },
        );
    });
}

pub fn btn_primary(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong().size(12.8))
            .fill(p.brand)
            .stroke(Stroke::new(1.0_f32, p.brand_hover))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn btn_secondary(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.fg).size(12.5))
            .fill(p.card_elevated)
            .stroke(Stroke::new(1.0_f32, p.border_strong))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 29.0)),
    )
}

pub fn btn_tone(ui: &mut egui::Ui, p: &Palette, label: &str, tone: Tone) -> egui::Response {
    let (bg, fg) = tone.colors(p);
    ui.add(
        egui::Button::new(RichText::new(label).color(fg).strong().size(12.5))
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 29.0)),
    )
}

pub fn btn_ghost(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.fg_muted).size(12.2))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(7))
            .min_size(Vec2::new(0.0, 26.0)),
    )
}

/// Apple Sequoia KPI metric tile with clean progress bar and top mini-badge.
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
        .corner_radius(CornerRadius::same(11))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).color(p.fg_muted).size(12.0));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(tag).color(p.fg_subtle).size(10.8));
                    });
                });
                ui.add_space(5.0);
                ui.label(RichText::new(value).color(p.fg).strong().size(24.0));
                ui.add_space(7.0);
                // Crisp 4px progress bar
                let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(bar_rect, CornerRadius::same(2), p.card_elevated);
                let fill_w = (bar_rect.width() * progress.clamp(0.0, 1.0)).max(if progress > 0.0 { 4.0 } else { 0.0 });
                if fill_w > 0.0 {
                    let fill_rect = egui::Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0));
                    painter.rect_filled(fill_rect, CornerRadius::same(2), accent);
                }
                ui.add_space(6.0);
                ui.label(RichText::new(subtitle).color(p.fg_subtle).size(11.3));
            });
        });
}

/// Linear-style clean page header with title, subtitle & optional right CTA.
pub fn page_header(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    subtitle: &str,
    right_slot: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).color(p.fg).strong().size(19.0));
            ui.label(RichText::new(subtitle).color(p.fg_muted).size(12.5));
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), right_slot);
    });
    ui.add_space(10.0);
}

/// Calm, Apple-inspired empty state card with crisp vector circular checkmark badge.
pub fn empty_state(
    ui: &mut egui::Ui,
    p: &Palette,
    _symbol: &str,
    headline: &str,
    detail: &str,
    cta_label: Option<&str>,
) -> bool {
    let mut clicked = false;
    surface_card(ui, p, |ui| {
        ui.add_space(26.0);
        ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
            let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
            let c = badge_rect.center();
            let painter = ui.painter();
            painter.circle_filled(c, 22.0, p.success_surface);
            painter.circle_stroke(c, 22.0, Stroke::new(1.0_f32, p.success_fg.gamma_multiply(0.35)));
            let ck = Stroke::new(2.2_f32, p.success_fg);
            painter.line_segment([egui::pos2(c.x - 7.0, c.y + 0.5), egui::pos2(c.x - 2.0, c.y + 5.5)], ck);
            painter.line_segment([egui::pos2(c.x - 2.0, c.y + 5.5), egui::pos2(c.x + 8.0, c.y - 5.5)], ck);

            ui.add_space(12.0);
            ui.label(RichText::new(headline).color(p.fg).strong().size(16.0));
            ui.add_space(5.0);
            ui.label(RichText::new(detail).color(p.fg_muted).size(13.0));
            if let Some(cta) = cta_label {
                ui.add_space(14.0);
                if btn_primary(ui, p, cta).clicked() {
                    clicked = true;
                }
            }
        });
        ui.add_space(26.0);
    });
    clicked
}

/// Clean formatted rich text renderer (supports `**bold**`, `` `code` ``, bullet points `• ` / `- `).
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
        if is_bullet {
            job.append(
                "  •  ",
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::proportional(13.5),
                    color: p.brand_fg,
                    ..Default::default()
                },
            );
        }

        // Parse simple inline **bold** and `code` spans cleanly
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
                                font_id: egui::FontId::proportional(13.5),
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
                                font_id: egui::FontId::monospace(12.0),
                                color: p.brand_fg,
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

        ui.label(job);
    }
}

fn append_plain(job: &mut egui::text::LayoutJob, s: &str, color: Color32) {
    job.append(
        s,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(13.5),
            color,
            ..Default::default()
        },
    );
}

/// Floating bottom-right macOS HUD toast overlay (zero layout shift!).
pub fn floating_toast(ctx: &egui::Context, p: &Palette, msg: &str) -> bool {
    let mut dismiss = false;
    egui::Area::new(egui::Id::new("fd_floating_toast"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.brand_border))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("●").color(p.brand).size(10.0));
                        ui.label(RichText::new(msg).color(p.fg).size(12.8));
                        if btn_ghost(ui, p, "×").clicked() {
                            dismiss = true;
                        }
                    });
                });
        });
    dismiss
}
