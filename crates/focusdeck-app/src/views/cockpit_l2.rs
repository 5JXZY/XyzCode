//! Focus Cockpit L2 Steward Approval Queue:
//! - Inline collapsible Worktree Diff Evidence Drawer (zero "blind approvals", async-loaded)
//! - Keyboard Approval Flow (`J`/`K` navigate, `D` toggle Diff, `Y` approve, `R` focus rework note)
//! - Full L2 action wiring: High-stakes authorize & run, Worktree merge, Rework, Budget grant, L5 evolve, F2 drift W@v1/W@v2.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, btn_tone, hairline_divider, pill_badge,
    rich_markdown_block, studio_text_input, surface_card, tinted_card, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::types::{ContinueMode, OutboxItem, WorkspaceDriftReport};
use std::collections::HashMap;
use std::sync::{atomic::Ordering, Arc};

impl FocusDeckApp {
    pub(super) fn render_cockpit_l2_decisions(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        unread_l2: &[OutboxItem],
        drift_snap: &HashMap<String, WorkspaceDriftReport>,
    ) {
        if unread_l2.is_empty() {
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, p, "✓ 零打扰", Tone::Success);
                    ui.label(
                        RichText::new("当前无待拍板 L2 交付卡；常驻管家在后台静默推进，完成后自动汇入此处等你拍板。")
                            .color(p.fg_muted)
                            .size(12.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "+ 派发任务").clicked() {
                            self.show_dispatch_modal = true;
                        }
                    });
                });
            });
            return;
        }

        if self.cockpit_selected_l2_idx >= unread_l2.len() {
            self.cockpit_selected_l2_idx = 0;
        }

        // Keyboard Approval Flow (`J`/`K` select · `D` toggle Diff · `Y` approve · `R` focus rework input)
        let modal_open = self.show_cmd_palette
            || self.show_dispatch_modal
            || self.show_worktree_modal
            || self.show_intent_launchpad
            || self.show_companion_hall
            || self.show_companion_adopt;
        let mut kb_approve_idx: Option<usize> = None;
        if !modal_open && !ctx.wants_keyboard_input() {
            if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::J)) {
                self.cockpit_selected_l2_idx = (self.cockpit_selected_l2_idx + 1) % unread_l2.len();
            } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::K)) {
                self.cockpit_selected_l2_idx = if self.cockpit_selected_l2_idx == 0 {
                    unread_l2.len() - 1
                } else {
                    self.cockpit_selected_l2_idx - 1
                };
            } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::D)) {
                let target_id = unread_l2[self.cockpit_selected_l2_idx].id.clone();
                self.toggle_l2_diff_drawer(ctx, &target_id);
            } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::R)) {
                self.cockpit_focus_note_id = Some(unread_l2[self.cockpit_selected_l2_idx].id.clone());
            } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::Y)) {
                kb_approve_idx = Some(self.cockpit_selected_l2_idx);
            }
        }

        // Quiet 1-line section eyebrow with keyboard accelerator hint
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("待你拍板（{}）", unread_l2.len()))
                    .color(p.fg)
                    .strong()
                    .size(12.8),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("快捷键：J/K 切卡 · D 看改动 · Y 放行 · R 写返工意见")
                        .color(p.fg_subtle)
                        .size(10.8),
                );
            });
        });
        ui.add_space(6.0);

        for (idx, item) in unread_l2.iter().enumerate() {
            let is_selected = idx == self.cockpit_selected_l2_idx;
            let trigger_kb_approve = kb_approve_idx == Some(idx);

            ui.push_id(&item.id, |ui| {
                let card_resp = Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(
                        if is_selected { 1.35_f32 } else { 1.0_f32 },
                        if is_selected { p.accent_border } else { p.border },
                    ))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        self.render_single_l2_card_body(ui, ctx, p, item, drift_snap, trigger_kb_approve);
                    })
                    .response;
                if card_resp.clicked() {
                    self.cockpit_selected_l2_idx = idx;
                }
            });
            ui.add_space(8.0);
        }
    }

    fn toggle_l2_diff_drawer(&mut self, ctx: &egui::Context, outbox_id: &str) {
        if self.cockpit_l2_diff_open.contains(outbox_id) {
            self.cockpit_l2_diff_open.remove(outbox_id);
            return;
        }
        self.cockpit_l2_diff_open.insert(outbox_id.to_string());
        let already_cached = self
            .cockpit_l2_diff_cache
            .lock()
            .map(|c| c.contains_key(outbox_id))
            .unwrap_or(false);
        if already_cached {
            return;
        }
        let already_loading = self
            .cockpit_l2_diff_loading
            .lock()
            .map(|mut s| !s.insert(outbox_id.to_string()))
            .unwrap_or(true);
        if already_loading {
            return;
        }
        let orch = Arc::clone(&self.orch);
        let cache = Arc::clone(&self.cockpit_l2_diff_cache);
        let loading = Arc::clone(&self.cockpit_l2_diff_loading);
        let oid = outbox_id.to_string();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let diffs = orch.inspect_outbox_diff(&oid);
            if let Ok(mut map) = cache.lock() {
                map.insert(oid.clone(), diffs);
            }
            if let Ok(mut set) = loading.lock() {
                set.remove(&oid);
            }
            c.request_repaint();
        });
    }

    fn render_single_l2_card_body(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        item: &OutboxItem,
        drift_snap: &HashMap<String, WorkspaceDriftReport>,
        trigger_kb_approve: bool,
    ) {
        let is_l5 = item.kind == "l5_proposal";
        ui.horizontal_wrapped(|ui| {
            let tone = if item.high_stakes_blocked {
                Tone::Danger
            } else if item.budget_fuse_tripped {
                Tone::Warning
            } else if is_l5 {
                Tone::Purple
            } else {
                Tone::Orange
            };
            let label = if item.high_stakes_blocked {
                "高危红线"
            } else if item.budget_fuse_tripped {
                "预算熔断"
            } else if is_l5 {
                "L5 自进化"
            } else {
                "待拍板"
            };
            pill_badge(ui, p, label, tone);
            ui.label(RichText::new(&item.title).color(p.fg).strong().size(14.0));
        });

        if let Some(ref d) = item.diagnosis {
            ui.add_space(6.0);
            tinted_card(ui, p, Tone::Danger, |ui| {
                ui.label(
                    RichText::new(format!("#{:02} · {} — {}", d.code, d.layer.label(), d.title))
                        .color(p.danger_fg)
                        .strong()
                        .size(12.0),
                );
                ui.label(RichText::new(&d.one_click_cure).color(p.fg_muted).size(11.8));
            });
        }

        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt(format!("l2_summary_scroll_{}", item.id))
            .max_height(190.0)
            .show(ui, |ui| {
                rich_markdown_block(ui, p, &item.summary);
            });

        // Inline Evidence Diff Drawer (eliminates blind approvals without cluttering collapsed view!)
        if !is_l5 && !item.high_stakes_blocked && item.task_id.is_some() {
            ui.add_space(6.0);
            let is_open = self.cockpit_l2_diff_open.contains(&item.id);
            let is_loading = self
                .cockpit_l2_diff_loading
                .lock()
                .map(|s| s.contains(&item.id))
                .unwrap_or(false);
            let cached_diffs = self
                .cockpit_l2_diff_cache
                .lock()
                .ok()
                .and_then(|m| m.get(&item.id).cloned());

            let diff_hdr = match &cached_diffs {
                Some(files) if !files.is_empty() => {
                    let adds: usize = files.iter().map(|f| f.additions).sum();
                    let dels: usize = files.iter().map(|f| f.deletions).sum();
                    format!(
                        "{} 真实改动证据（{} 文件 · +{} -{}）",
                        if is_open { "▾" } else { "▸" },
                        files.len(),
                        adds,
                        dels
                    )
                }
                Some(_) => format!("{} 真实改动证据（当前无未合并文件改动）", if is_open { "▾" } else { "▸" }),
                None if is_loading => "… 正在读取隔离 Worktree 改动 Diff…".into(),
                None => format!("{} 查看真实改动 Diff（核实后再拍板）", if is_open { "▾" } else { "▸" }),
            };

            ui.horizontal(|ui| {
                if btn_ghost(ui, p, &diff_hdr)
                    .on_hover_text("展开/收起此任务的隔离分支真实代码改动（快捷键 D）")
                    .clicked()
                {
                    self.toggle_l2_diff_drawer(ctx, &item.id);
                }
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if is_open && btn_ghost(ui, p, "去分屏详审 →").clicked() {
                        self.tab = MainTab::Chat;
                        self.split_diff_open = true;
                        self.save_ui_prefs();
                    }
                });
            });

            if is_open {
                ui.add_space(4.0);
                Frame::NONE
                    .fill(p.card_elevated)
                    .corner_radius(CornerRadius::same(9))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match cached_diffs {
                            None => {
                                ui.label(RichText::new("正在后台读取隔离 Worktree Diff…").color(p.fg_muted).size(11.4));
                            }
                            Some(ref files) if files.is_empty() => {
                                ui.label(
                                    RichText::new("未检测到独立分支文件改动（可能为纯分析/配置或已提交至主干）。")
                                        .color(p.fg_muted)
                                        .size(11.4),
                                );
                            }
                            Some(ref files) => {
                                egui::ScrollArea::vertical()
                                    .id_salt(format!("l2_diff_body_{}", item.id))
                                    .max_height(180.0)
                                    .show(ui, |ui| {
                                        for (fi, f) in files.iter().take(8).enumerate() {
                                            if fi > 0 {
                                                ui.add_space(5.0);
                                                hairline_divider(ui, p);
                                                ui.add_space(5.0);
                                            }
                                            ui.horizontal(|ui| {
                                                let st_tone = match f.status.as_str() {
                                                    "A" | "??" => Tone::Success,
                                                    "D" => Tone::Danger,
                                                    _ => Tone::Brand,
                                                };
                                                pill_badge(ui, p, &f.status, st_tone);
                                                ui.label(RichText::new(&f.path).monospace().color(p.fg).strong().size(11.2));
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    ui.label(
                                                        RichText::new(format!("-{}", f.deletions))
                                                            .monospace()
                                                            .color(p.danger_fg)
                                                            .size(10.6),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!("+{}", f.additions))
                                                            .monospace()
                                                            .color(p.success_fg)
                                                            .size(10.6),
                                                    );
                                                });
                                            });
                                            ui.add_space(3.0);
                                            for dl in f.lines.iter().take(24) {
                                                let (bg, fg) = match dl.kind {
                                                    '+' => (p.diff_add_bg, p.diff_add_fg),
                                                    '-' => (p.diff_del_bg, p.diff_del_fg),
                                                    '@' => (p.diff_hunk_bg, p.diff_hunk_fg),
                                                    _ => (Color32::TRANSPARENT, p.fg_muted),
                                                };
                                                Frame::NONE
                                                    .fill(bg)
                                                    .inner_margin(Margin::symmetric(6, 1))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.label(
                                                            RichText::new(&dl.text)
                                                                .monospace()
                                                                .color(fg)
                                                                .size(10.5),
                                                        );
                                                    });
                                            }
                                        }
                                    });
                            }
                        }
                    });
            }
        }

        // F2 (FIG. 03): Live Workspace Drift Guard (W@v1 -> W@v2) & Dual Continuation Semantics
        if let Some(dr) = drift_snap.get(&item.id) {
            if dr.drifted {
                ui.add_space(8.0);
                tinted_card(ui, p, Tone::Orange, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, p, "文件漂移 W@v1 -> W@v2", Tone::Orange);
                        ui.label(
                            RichText::new(format!(
                                "暂停期间主干已变更 {} 个文件（{}），请选择续跑方式：",
                                dr.changed_files.len(),
                                dr.changed_files.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                            ))
                            .color(p.fg)
                            .size(11.6),
                        );
                    });
                    ui.add_space(6.0);
                    let note_c = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                    ui.horizontal_wrapped(|ui| {
                        if btn_secondary(ui, p, "隔离分支续跑 (W@v1)")
                            .on_hover_text("在 W@v1 隔离 Worktree 跑完再合并，绝不覆盖主干 W@v2 新改动")
                            .clicked()
                        {
                            match self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::ResumeIsolatedV1, &note_c) {
                                Ok(m) => {
                                    self.set_toast(m);
                                    self.bg_refresh_needed.store(true, Ordering::SeqCst);
                                }
                                Err(e) => self.set_toast(format!("续跑失败: {}", e)),
                            }
                        }
                        if btn_primary(ui, p, "重接最新主干 (W@v2)")
                            .on_hover_text("基于最新主干 W@v2 启动干净续跑，并自动注入 v1->v2 外部变更摘要")
                            .clicked()
                        {
                            match self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::AttachLatestV2, &note_c) {
                                Ok(m) => {
                                    self.set_toast(m);
                                    self.bg_refresh_needed.store(true, Ordering::SeqCst);
                                }
                                Err(e) => self.set_toast(format!("续跑失败: {}", e)),
                            }
                        }
                    });
                });
            }
        }
        ui.add_space(8.0);

        let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
        let approve_lbl = if is_l5 {
            "采纳提案"
        } else if item.high_stakes_blocked {
            "确认安全放行并执行"
        } else {
            "拍板放行"
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
            let note_resp = studio_text_input(ui, p, &mut note, "可选补充意见或返工指示...", false, 260.0);
            if self.cockpit_focus_note_id.as_deref() == Some(item.id.as_str()) {
                note_resp.request_focus();
                self.cockpit_focus_note_id = None;
            }
            if btn_primary(ui, p, approve_lbl).clicked() || trigger_kb_approve {
                let oid = item.id.clone();
                let n_clone = note.clone();
                if item.high_stakes_blocked {
                    match self.orch.act_outbox(&oid, "approve", &n_clone) {
                        Ok(m) => {
                            self.set_toast(m);
                            self.bg_refresh_needed.store(true, Ordering::SeqCst);
                        }
                        Err(e) => self.set_toast(format!("放行失败: {}", e)),
                    }
                } else {
                    self.spawn_bg_io(
                        ctx,
                        Some("正在执行拍板放行与分支合并检查...".into()),
                        true,
                        move |orch| {
                            Some(match orch.act_outbox(&oid, "approve", &n_clone) {
                                Ok(m) => m,
                                Err(e) => format!("拍板失败: {}", e),
                            })
                        },
                    );
                }
            }
            if item.budget_fuse_tripped {
                if let Some(ref tid) = item.task_id {
                    if btn_accent(ui, p, "扩容 +150k 续跑").clicked() {
                        match self.orch.grant_budget(tid, 150_000) {
                            Ok(m) => {
                                let _ = self.orch.act_outbox(&item.id, "dismiss", "已扩容续跑");
                                self.set_toast(m);
                            }
                            Err(e) => self.set_toast(format!("扩容失败: {}", e)),
                        }
                    }
                }
            }
            if !is_l5 && !item.high_stakes_blocked && btn_tone(ui, p, "打回返工", Tone::Orange).clicked() {
                let reason = if note.trim().is_empty() { "按验真清单打回" } else { note.trim() };
                match self.orch.act_outbox(&item.id, "rework", reason) {
                    Ok(m) => self.set_toast(m),
                    Err(e) => self.set_toast(format!("打回返工失败: {}", e)),
                }
            }
            let dismiss_lbl = if is_l5 { "驳回提案" } else { "忽略止损" };
            if btn_ghost(ui, p, dismiss_lbl).clicked() {
                match self.orch.act_outbox(&item.id, "dismiss", &note) {
                    Ok(m) => {
                        self.set_toast(m);
                        self.bg_refresh_needed.store(true, Ordering::SeqCst);
                    }
                    Err(e) => self.set_toast(format!("操作失败: {}", e)),
                }
            }
        });
        self.outbox_notes.insert(item.id.clone(), note);
    }
}
