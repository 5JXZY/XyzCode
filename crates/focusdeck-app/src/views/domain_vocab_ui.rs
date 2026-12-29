//! XyzCode Pro Vocabulary & Reference Co-Pilot UI («行家积木与参考辞典», 100% Pure Rust):
//! - Procedural 30×22 miniature vector wireframe thumbnails (`paint_wireframe_glyph`)
//! - 4-slot upward popover right above the chat composer (mutually exclusive with Lenses)
//! - 0-Token Vernacular-to-Pro whisper upgrade strip with 1-click Undo & Context Bank save

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_secondary, hairline_divider, pill_badge, truncate_chars, Tone,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use focusdeck_core::domain_vocab::{
    compose_pro_prompt_spec_with_target, VocabSlot, WireframeGlyph,
};

/// Paints a crisp 30×22 miniature architectural/UI wireframe thumbnail so beginners SEE every concept!
pub fn paint_wireframe_glyph(
    painter: &egui::Painter,
    rect: Rect,
    p: &Palette,
    glyph: WireframeGlyph,
    selected: bool,
) {
    let bg = if selected {
        p.accent_surface
    } else if p.is_dark {
        p.card_elevated
    } else {
        p.tab_strip
    };
    let fg = if selected { p.accent_fg } else { p.fg_muted };
    let hi = if selected { p.accent } else { p.accent.gamma_multiply(0.75) };
    let dim = if p.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 38)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 30)
    };
    let st = Stroke::new(1.0_f32, fg.gamma_multiply(0.7));

    painter.rect_filled(rect, CornerRadius::same(5), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0_f32, if selected { p.accent } else { p.border }),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(3.5);
    let w = inner.width();
    let h = inner.height();
    let l = inner.left();
    let t = inner.top();

    match glyph {
        WireframeGlyph::Bento => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t), Vec2::new(w * 0.52, h)), CornerRadius::same(2), hi.gamma_multiply(0.55));
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.58, t), Vec2::new(w * 0.42, h * 0.45)), CornerRadius::same(2), dim);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.58, t + h * 0.54), Vec2::new(w * 0.42, h * 0.46)), CornerRadius::same(2), dim);
        }
        WireframeGlyph::Split => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t), Vec2::new(w * 0.34, h)), CornerRadius::same(2), dim);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.40, t), Vec2::new(w * 0.60, h)), CornerRadius::same(2), hi.gamma_multiply(0.45));
        }
        WireframeGlyph::Dashboard => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t), Vec2::new(w * 0.24, h)), CornerRadius::same(2), dim);
            for i in 0..3 {
                let x = l + w * (0.30 + i as f32 * 0.24);
                painter.rect_filled(Rect::from_min_size(Pos2::new(x, t), Vec2::new(w * 0.20, h * 0.34)), CornerRadius::same(1), hi.gamma_multiply(0.55));
            }
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.30, t + h * 0.44), Vec2::new(w * 0.68, h * 0.56)), CornerRadius::same(2), dim);
        }
        WireframeGlyph::Hero => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.22, t + 1.0), Vec2::new(w * 0.56, 2.8)), CornerRadius::same(1), hi);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.34, t + 5.2), Vec2::new(w * 0.32, 2.2)), CornerRadius::same(1), dim);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.14, t + h * 0.54), Vec2::new(w * 0.72, h * 0.44)), CornerRadius::same(2), dim);
        }
        WireframeGlyph::CommandK => {
            let box_r = Rect::from_min_size(Pos2::new(l + w * 0.12, t + 1.0), Vec2::new(w * 0.76, h - 2.0));
            painter.rect_filled(box_r, CornerRadius::same(2), p.card);
            painter.rect_stroke(box_r, CornerRadius::same(2), Stroke::new(1.0_f32, hi), egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(box_r.left() + 2.5, box_r.top() + 4.5), Pos2::new(box_r.right() - 2.5, box_r.top() + 4.5)], st);
            painter.rect_filled(Rect::from_min_size(Pos2::new(box_r.left() + 2.5, box_r.top() + 7.0), Vec2::new(box_r.width() - 5.0, 2.6)), CornerRadius::same(1), hi.gamma_multiply(0.5));
        }
        WireframeGlyph::Segmented => {
            let track = Rect::from_center_size(inner.center(), Vec2::new(w * 0.92, 8.0));
            painter.rect_filled(track, CornerRadius::same(4), dim);
            let pill = Rect::from_min_size(Pos2::new(track.left() + 1.5, track.top() + 1.5), Vec2::new(track.width() * 0.44, 5.0));
            painter.rect_filled(pill, CornerRadius::same(3), hi);
        }
        WireframeGlyph::Drawer => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t), Vec2::new(w * 0.48, h)), CornerRadius::same(2), dim);
            let dr = Rect::from_min_size(Pos2::new(l + w * 0.48, t), Vec2::new(w * 0.52, h));
            painter.rect_filled(dr, CornerRadius::same(2), hi.gamma_multiply(0.65));
        }
        WireframeGlyph::Skeleton => {
            for (i, wf) in [(0, 0.90_f32), (1, 0.72), (2, 0.50)] {
                let y = t + 1.5 + i as f32 * 4.5;
                painter.rect_filled(Rect::from_min_size(Pos2::new(l, y), Vec2::new(w * wf, 2.8)), CornerRadius::same(1), if i == 0 { hi.gamma_multiply(0.6) } else { dim });
            }
        }
        WireframeGlyph::FilterBar => {
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t + 1.0), Vec2::new(w * 0.40, 4.2)), CornerRadius::same(2), dim);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.45, t + 1.0), Vec2::new(w * 0.24, 4.2)), CornerRadius::same(2), hi);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l + w * 0.74, t + 1.0), Vec2::new(w * 0.24, 4.2)), CornerRadius::same(2), dim);
            painter.rect_filled(Rect::from_min_size(Pos2::new(l, t + 7.5), Vec2::new(w, h - 7.5)), CornerRadius::same(2), dim);
        }
        WireframeGlyph::Toast => {
            let tr = Rect::from_min_size(Pos2::new(l + w * 0.24, t + 1.0), Vec2::new(w * 0.76, 7.0));
            painter.rect_filled(tr, CornerRadius::same(2), p.card);
            painter.rect_stroke(tr, CornerRadius::same(2), Stroke::new(1.0_f32, hi), egui::StrokeKind::Inside);
            painter.circle_filled(Pos2::new(tr.left() + 3.5, tr.center().y), 1.6, p.success);
        }
        WireframeGlyph::ThemeDark => {
            painter.rect_filled(inner, CornerRadius::same(2), Color32::from_rgb(20, 26, 36));
            painter.circle_filled(Pos2::new(l + 5.5, inner.center().y), 2.5, Color32::from_rgb(94, 234, 212));
            painter.circle_filled(Pos2::new(l + 12.0, inner.center().y), 2.5, Color32::from_rgb(168, 139, 250));
        }
        WireframeGlyph::ThemeAiry => {
            painter.rect_filled(inner, CornerRadius::same(2), Color32::from_rgb(248, 251, 252));
            painter.circle_filled(Pos2::new(l + 5.5, inner.center().y), 2.5, Color32::from_rgb(13, 148, 136));
            painter.circle_filled(Pos2::new(l + 12.0, inner.center().y), 2.5, Color32::from_rgb(148, 163, 184));
        }
        WireframeGlyph::ThemeTrust => {
            painter.rect_filled(inner, CornerRadius::same(2), Color32::from_rgb(238, 246, 252));
            painter.circle_filled(Pos2::new(l + 5.5, inner.center().y), 2.5, Color32::from_rgb(37, 99, 235));
            painter.circle_filled(Pos2::new(l + 12.0, inner.center().y), 2.5, Color32::from_rgb(15, 118, 110));
        }
        WireframeGlyph::ThemeCraft => {
            painter.rect_filled(inner, CornerRadius::same(2), Color32::from_rgb(252, 245, 232));
            painter.circle_filled(Pos2::new(l + 5.5, inner.center().y), 2.5, Color32::from_rgb(166, 194, 158));
            painter.circle_filled(Pos2::new(l + 12.0, inner.center().y), 2.5, Color32::from_rgb(232, 152, 132));
        }
        WireframeGlyph::Layers => {
            for i in 0..3 {
                let y = t + 1.5 + i as f32 * 4.5;
                painter.rect_filled(Rect::from_min_size(Pos2::new(l + i as f32 * 1.5, y), Vec2::new(w - i as f32 * 3.0, 2.8)), CornerRadius::same(1), if i == 0 { hi } else { dim });
            }
        }
        WireframeGlyph::Timeline => {
            let cy = inner.center().y;
            painter.line_segment([Pos2::new(l + 2.0, cy), Pos2::new(l + w - 2.0, cy)], st);
            for i in 0..3 {
                let x = l + 3.0 + i as f32 * (w - 6.0) * 0.5;
                painter.circle_filled(Pos2::new(x, cy), 2.2, if i == 1 { hi } else { fg });
            }
        }
        WireframeGlyph::Camera => {
            let cr = Rect::from_center_size(inner.center(), Vec2::new(w * 0.68, h * 0.72));
            painter.rect_stroke(cr, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.circle_stroke(cr.center(), 2.8, Stroke::new(1.2_f32, hi));
        }
        WireframeGlyph::Matrix => {
            for r in 0..2 {
                for c in 0..2 {
                    let cell = Rect::from_min_size(Pos2::new(l + c as f32 * (w * 0.52), t + r as f32 * (h * 0.52)), Vec2::new(w * 0.45, h * 0.44));
                    painter.rect_filled(cell, CornerRadius::same(1), if r == 0 && c == 0 { hi.gamma_multiply(0.65) } else { dim });
                }
            }
        }
        WireframeGlyph::Funnel => {
            for (i, wf) in [(0, 0.94_f32), (1, 0.66), (2, 0.38)] {
                let bw = w * wf;
                let y = t + 1.2 + i as f32 * 4.6;
                painter.rect_filled(Rect::from_min_size(Pos2::new(inner.center().x - bw * 0.5, y), Vec2::new(bw, 2.8)), CornerRadius::same(1), if i == 2 { hi } else { dim });
            }
        }
        WireframeGlyph::Document => {
            let doc = Rect::from_center_size(inner.center(), Vec2::new(w * 0.58, h * 0.92));
            painter.rect_stroke(doc, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(doc.left() + 2.5, doc.top() + 4.0), Pos2::new(doc.right() - 2.5, doc.top() + 4.0)], Stroke::new(1.2_f32, hi));
            painter.line_segment([Pos2::new(doc.left() + 2.5, doc.top() + 7.5), Pos2::new(doc.right() - 4.0, doc.top() + 7.5)], st);
        }
        WireframeGlyph::Shield => {
            let c = inner.center();
            let pts = vec![
                Pos2::new(c.x, t + 1.0),
                Pos2::new(c.x + 6.0, t + 3.5),
                Pos2::new(c.x + 4.5, t + h - 4.0),
                Pos2::new(c.x, t + h - 1.0),
                Pos2::new(c.x - 4.5, t + h - 4.0),
                Pos2::new(c.x - 6.0, t + 3.5),
            ];
            painter.add(egui::Shape::convex_polygon(pts, hi.gamma_multiply(0.32), Stroke::new(1.1_f32, hi)));
        }
        WireframeGlyph::Check => {
            let c = inner.center();
            let ck = Stroke::new(1.6_f32, hi);
            painter.line_segment([Pos2::new(c.x - 5.0, c.y + 0.5), Pos2::new(c.x - 1.5, c.y + 4.0)], ck);
            painter.line_segment([Pos2::new(c.x - 1.5, c.y + 4.0), Pos2::new(c.x + 5.5, c.y - 3.5)], ck);
        }
    }
}

impl FocusDeckApp {
    /// Quiet 1-line 0-Token Vernacular-to-Pro whisper strip right above the chat composer.
    /// Surfaces ONLY when the user's draft contains vague/colloquial wording (or right after upgrading for 1-click Undo!).
    pub(super) fn render_vernacular_upgrade_strip(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if self.show_composer_lenses
            || self.show_composer_vocab
            || self.show_pii_popover
            || self.show_composer_attach
        {
            return;
        }

        // If user just applied an upgrade, offer a clean 1-click Undo strip!
        if let Some(backup) = self.vocab_undo_backup.clone() {
            Frame::NONE
                .fill(p.accent_surface)
                .corner_radius(CornerRadius::same(9))
                .stroke(Stroke::new(1.0_f32, p.accent_border))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✓ 已转为行家专业规格，可直接发送或继续微调").color(p.accent_fg).size(11.0));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "×").clicked() {
                                self.vocab_undo_backup = None;
                            }
                            if btn_secondary(ui, p, "↩ 撤销还原").clicked() {
                                self.chat_input = backup;
                                self.vocab_undo_backup = None;
                                self.set_toast("已还原为原始大白话描述");
                            }
                        });
                    });
                });
            ui.add_space(4.0);
            return;
        }

        let Some(sug) = self.orch.detect_input_vernacular_upgrade(&self.chat_input) else {
            return;
        };
        if self.vocab_hint_dismissed_key == sug.detected_phrase {
            return;
        }

        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(9))
            .stroke(Stroke::new(1.0_f32, p.accent_border))
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    pill_badge(ui, p, "✨ 行家表达", Tone::Brand);
                    ui.label(
                        RichText::new(truncate_chars(&sug.hint_zh, 46))
                            .color(p.fg_muted)
                            .size(11.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").on_hover_text("暂不提示").clicked() {
                            self.vocab_hint_dismissed_key = sug.detected_phrase.clone();
                        }
                        if btn_ghost(ui, p, "自选积木 ▾").clicked() {
                            self.vocab_selected_ids = sug.recommended_ids.iter().map(|s| (*s).into()).collect();
                            self.close_all_composer_popovers();
                            self.show_composer_vocab = true;
                        }
                        if btn_accent(ui, p, "一键转行家表达").clicked() {
                            self.vocab_undo_backup = Some(self.chat_input.clone());
                            self.chat_input = sug.upgraded_prompt.clone();
                            self.set_toast("已一键升级为行家专业规格（可随时点「撤销还原」）");
                        }
                    });
                });
            });
        ui.add_space(4.0);
    }

    /// Clean upward floating 4-slot Pro Vocabulary & Reference Popover with live vector wireframes!
    pub(super) fn render_domain_vocab_popover(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if !self.show_composer_vocab {
            return;
        }
        let kit = self.orch.active_domain_vocab();
        // Self-sanitize stale IDs & target dialect whenever user switches profession!
        self.vocab_selected_ids.retain(|id| kit.find_item(id).is_some());
        if let Some(ref tid) = self.vocab_target_id {
            if kit.find_target(tid).is_none() {
                self.vocab_target_id = None;
            }
        }
        let active_slot = self.vocab_active_slot;
        let slot_items = kit.items_in_slot(active_slot);

        super::chat_composer::composer_popover_frame(p, Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());

                    // Row 1: Header + 4 Domain-Morphed Slot Tabs + Switch Profession + Close
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                        pill_badge(ui, p, kit.button_label, Tone::Brand);
                        for slot in VocabSlot::ALL {
                            let lbl = kit.slot_labels[slot.index()];
                            let cnt_in_slot = kit
                                .items_in_slot(slot)
                                .iter()
                                .filter(|it| self.vocab_selected_ids.iter().any(|s| s == it.id))
                                .count();
                            let tab_lbl = if cnt_in_slot > 0 {
                                format!("{} ({})", lbl, cnt_in_slot)
                            } else {
                                lbl.into()
                            };
                            let active = active_slot == slot;
                            let r = if active {
                                btn_secondary(ui, p, &tab_lbl)
                            } else {
                                btn_ghost(ui, p, &tab_lbl)
                            };
                            if r.clicked() {
                                self.vocab_active_slot = slot;
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "×").clicked() {
                                self.show_composer_vocab = false;
                            }
                            if btn_ghost(ui, p, "切换职业")
                                .on_hover_text("切换职业后，此处积木与参考辞典自动随行业变形")
                                .clicked()
                            {
                                self.show_composer_vocab = false;
                                self.show_intent_launchpad = true;
                            }
                        });
                    });
                    ui.add_space(5.0);

                    // Row 1.5: Target Dialect / Output Engine Pill Strip (e.g. 可灵/即梦 I2V · Veo/Sora · MJ 首帧 | React · Vue3 | 商业平衡 · 红圈防卫)
                    if !kit.targets.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                            ui.label(RichText::new("目标输出:").color(p.fg_subtle).size(10.5));
                            for td in kit.targets {
                                let is_t = self.vocab_target_id.as_deref() == Some(td.id);
                                let btn = ui.add(
                                    egui::Button::new(
                                        RichText::new(td.label)
                                            .color(if is_t { p.accent_fg } else { p.fg_muted })
                                            .size(10.4),
                                    )
                                    .fill(if is_t { p.accent_surface } else { p.tab_strip })
                                    .stroke(if is_t {
                                        Stroke::new(1.0_f32, p.accent_border)
                                    } else {
                                        Stroke::NONE
                                    })
                                    .corner_radius(CornerRadius::same(6)),
                                );
                                if btn
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(td.directive)
                                    .clicked()
                                {
                                    self.vocab_target_id = if is_t { None } else { Some(td.id.to_string()) };
                                }
                            }
                        });
                        ui.add_space(5.0);
                    }

                    // Row 2: 2-Column Visual Wireframe Selectable Grid (bounded ScrollArea + clean 6px column gutter!)
                    let mut hovered_id: Option<String> = None;
                    let vocab_grid_max_h = (ui.ctx().screen_rect().height() - 590.0).clamp(124.0, 240.0);
                    egui::ScrollArea::vertical()
                        .id_salt("xyz_vocab_cards_scroll")
                        .max_height(vocab_grid_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                    for pair in slot_items.chunks(2) {
                        ui.columns(2, |cols| {
                            for (ci, it) in pair.iter().enumerate() {
                                let sel = self.vocab_selected_ids.iter().any(|s| s == it.id);
                                let gutter = Margin {
                                    left: if ci == 1 { 3 } else { 0 },
                                    right: if ci == 0 { 3 } else { 0 },
                                    top: 0,
                                    bottom: 0,
                                };
                                let card = Frame::NONE
                                    .outer_margin(gutter)
                                    .fill(if sel { p.card_selected } else { p.canvas })
                                    .corner_radius(CornerRadius::same(9))
                                    .stroke(Stroke::new(
                                        if sel { 1.3_f32 } else { 1.0_f32 },
                                        if sel { p.accent } else { p.border },
                                    ))
                                    .inner_margin(Margin::symmetric(9, 7))
                                    .show(&mut cols[ci], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 8.0;
                                            let (g_rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 24.0), Sense::hover());
                                            paint_wireframe_glyph(ui.painter(), g_rect, p, it.glyph, sel);
                                            ui.vertical(|ui| {
                                                ui.set_width(ui.available_width());
                                                ui.spacing_mut().item_spacing.y = 2.0;
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(it.label)
                                                            .color(if sel { p.accent_fg } else { p.fg })
                                                            .strong()
                                                            .size(11.6),
                                                    );
                                                    if sel {
                                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                            ui.label(RichText::new("✓").color(p.accent).strong().size(11.2));
                                                        });
                                                    }
                                                });
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(it.plain_zh)
                                                            .color(p.fg_muted)
                                                            .size(10.3),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                        });
                                    });
                                let resp = card
                                    .response
                                    .interact(Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if resp.hovered() {
                                    hovered_id = Some(it.id.to_string());
                                }
                                if resp.clicked() {
                                    if let Some(pos) = self.vocab_selected_ids.iter().position(|s| s == it.id) {
                                        self.vocab_selected_ids.remove(pos);
                                    } else {
                                        self.vocab_selected_ids.push(it.id.to_string());
                                    }
                                }
                            }
                        });
                        ui.add_space(5.0);
                    }
                    });
                    if hovered_id.is_some() {
                        self.vocab_hover_id = hovered_id;
                    }

                    // Row 3: Live Reference & Plain-Language Explanation Bar
                    let preview_it = self
                        .vocab_hover_id
                        .as_deref()
                        .and_then(|id| kit.find_item(id))
                        .or_else(|| self.vocab_selected_ids.last().and_then(|id| kit.find_item(id)))
                        .or_else(|| slot_items.first().copied());
                    if let Some(pit) = preview_it {
                        ui.add_space(4.0);
                        Frame::NONE
                            .fill(p.tab_strip)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(9, 5))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
                                    ui.label(RichText::new("◈ 参考标杆").color(p.accent_fg).strong().size(10.6));
                                    ui.label(RichText::new(pit.reference_ex).color(p.fg).strong().size(10.6));
                                    ui.label(RichText::new("—").color(p.fg_subtle).size(10.5));
                                    ui.label(RichText::new(truncate_chars(pit.spec_phrase, 44)).color(p.fg_muted).size(10.5))
                                        .on_hover_text(pit.spec_phrase);
                                });
                            });
                    }

                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);

                    // Row 4: Action Footer (wrapped cleanly so hint never collides with right action buttons!)
                    let sel_cnt = self.vocab_selected_ids.len() + usize::from(self.vocab_target_id.is_some());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(
                            RichText::new(if sel_cnt == 0 {
                                "选目标方言或点选积木，自动拼成可直接出活的行家规格"
                            } else {
                                "已选积木可一键插入或存银行复用"
                            })
                            .color(p.fg_subtle)
                            .size(10.4),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let spec_block = compose_pro_prompt_spec_with_target(
                                &kit,
                                &self.vocab_selected_ids,
                                self.vocab_target_id.as_deref(),
                            );
                            if sel_cnt > 0 && !spec_block.is_empty() {
                                if btn_accent(ui, p, &format!("插入输入框 ({})", sel_cnt)).clicked() {
                                    self.vocab_undo_backup = Some(self.chat_input.clone());
                                    if self.chat_input.trim().is_empty() {
                                        self.chat_input = spec_block.trim_start().to_string();
                                    } else {
                                        self.chat_input.push_str(&spec_block);
                                    }
                                    self.show_composer_vocab = false;
                                    self.set_toast(format!("已插入 {} 项「{}」行家规格！", sel_cnt, kit.button_label));
                                }
                                if btn_secondary(ui, p, "存为快捷词")
                                    .on_hover_text("保存到上下文银行，以后任意会话敲 #快捷词 即可秒调出")
                                    .clicked()
                                {
                                    match self.orch.save_vocab_combo_to_bank(kit.button_label, &spec_block) {
                                        Ok(entry) => self.set_toast(format!("已存入上下文银行：#{}（{}）", entry.shortcut, entry.title)),
                                        Err(e) => self.set_toast(format!("保存失败: {}", e)),
                                    }
                                }
                                if btn_ghost(ui, p, "清空").clicked() {
                                    self.vocab_selected_ids.clear();
                                    self.vocab_target_id = None;
                                }
                            }
                        });
                    });
                });
            });
        ui.add_space(4.0);
    }
}
