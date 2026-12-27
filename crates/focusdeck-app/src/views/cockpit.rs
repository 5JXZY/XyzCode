//! L2 Focus Cockpit (Pyramid decisions + F2 Pause Drift Guard) & Workers Review Pool.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_primary, btn_secondary, btn_tone, empty_state, kpi_tile, orca_worker_update_card,
    page_header, pill_badge, rich_markdown_block, studio_text_input, surface_card, tinted_card,
    Tone,
};
use eframe::egui::{self, RichText};
use focusdeck_core::types::{ContinueMode, Task, TaskStatus};

impl FocusDeckApp {    pub(super) fn render_cockpit_view(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        unread_l2: &[focusdeck_core::types::OutboxItem],
        roi: &focusdeck_core::types::RealRoiSummary,
    ) {
        page_header(
            ui,
            p,
            "专注拍板台 (L2 金字塔门禁)",
            "把时间留给关键拍板：仅展示通过验真的交付、16 故障归因停滞、高危红线与 L5 自进化提案",
            |_| {},
        );

        ui.columns(4, |cols| {
            kpi_tile(
                &mut cols[0],
                p,
                "待你拍板 (L2)",
                "<=450字",
                &unread_l2.len().to_string(),
                if unread_l2.is_empty() { "当前零打扰" } else { "建议按序拍板" },
                (unread_l2.len() as f32 / 5.0).min(1.0),
                if unread_l2.is_empty() { Tone::Success } else { Tone::Orange },
            );
            kpi_tile(
                &mut cols[1],
                p,
                "一次通过率",
                &format!("验收 {} 项", roi.accepted_tasks),
                &format!("{}%", roi.first_pass_rate_pct),
                "只读验真 + 测试硬锁",
                roi.first_pass_rate_pct as f32 / 100.0,
                Tone::Success,
            );
            kpi_tile(
                &mut cols[2],
                p,
                "单次成功成本",
                &format!("浪费 {}%", roi.waste_ratio_pct),
                &format!("{} τ", roi.avg_tau_per_accepted),
                "真实成功分母 (Cost/Pass)",
                1.0 - (roi.waste_ratio_pct as f32 / 100.0),
                Tone::Brand,
            );
            kpi_tile(
                &mut cols[3],
                p,
                "ACI 压缩省量",
                &format!("避坑 {} 次", roi.dead_end_prune_hits),
                &format!("{} 字", roi.aci_chars_saved),
                "人机双轨日志手术刀",
                if roi.aci_chars_saved > 0 { 0.85 } else { 0.15 },
                Tone::Purple,
            );
        });

        ui.add_space(14.0);
        if unread_l2.is_empty() {
            if empty_state(
                ui,
                p,
                "当前零打扰，专注当下",
                "后台隔离 Worker 正在静默推进；只有通过验真的交付、高危红线、停滞诊断或 L5 护栏提案才会浮现到这里。",
                Some("+ 派发新的后台并发任务"),
            ) {
                self.show_dispatch_modal = true;
            }
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in unread_l2 {
                surface_card(ui, p, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let tone = if item.high_stakes_blocked {
                            Tone::Danger
                        } else if item.budget_fuse_tripped {
                            Tone::Warning
                        } else if item.kind == "l5_proposal" {
                            Tone::Purple
                        } else {
                            Tone::Orange
                        };
                        let label = if item.high_stakes_blocked {
                            "高危红线"
                        } else if item.budget_fuse_tripped {
                            "保险丝熔断"
                        } else if item.kind == "l5_proposal" {
                            "L5 自进化"
                        } else {
                            "Needs You"
                        };
                        pill_badge(ui, p, label, tone);
                        ui.label(RichText::new(&item.title).color(p.fg).strong().size(14.5));
                    });
                    if let Some(ref d) = item.diagnosis {
                        ui.add_space(6.0);
                        tinted_card(ui, p, Tone::Danger, |ui| {
                            ui.label(
                                RichText::new(format!("#{:02} · {} — {}", d.code, d.layer.label(), d.title))
                                    .color(p.danger_fg)
                                    .strong()
                                    .size(12.2),
                            );
                            ui.label(RichText::new(&d.one_click_cure).color(p.fg_muted).size(12.0));
                        });
                    }
                    ui.add_space(8.0);
                    rich_markdown_block(ui, p, &item.summary);

                    // F2 (FIG. 03): Live Workspace Drift Guard (W@v1 -> W@v2) & Dual Continuation Semantics
                    let drift_opt = self.orch.check_outbox_drift(&item.id);
                    if let Some(ref dr) = drift_opt {
                        if dr.drifted {
                            ui.add_space(8.0);
                            tinted_card(ui, p, Tone::Orange, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    pill_badge(ui, p, "文件漂移 W@v1 -> W@v2", Tone::Orange);
                                    ui.label(
                                        RichText::new(format!(
                                            "暂停期间主干已变更 {} 个文件（{}），请选择诚实续跑语义：",
                                            dr.changed_files.len(),
                                            dr.changed_files.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                                        ))
                                        .color(p.fg)
                                        .size(11.8),
                                    );
                                });
                                ui.add_space(6.0);
                                let note_c = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                                ui.horizontal_wrapped(|ui| {
                                    if btn_secondary(ui, p, "隔离分支续跑 (W@v1)")
                                        .on_hover_text("保留旧进程世界观，在 W@v1 隔离 Worktree 跑完再合并，绝不覆盖主干 W@v2 新改动")
                                        .clicked()
                                    {
                                        if let Ok(m) = self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::ResumeIsolatedV1, &note_c) {
                                            self.set_toast(m);
                                            self.refresh_workspace_views();
                                        }
                                    }
                                    if btn_primary(ui, p, "重接最新主干 (W@v2)")
                                        .on_hover_text("基于最新主干 W@v2 启动干净续跑，并自动注入 v1->v2 外部变更摘要")
                                        .clicked()
                                    {
                                        if let Ok(m) = self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::AttachLatestV2, &note_c) {
                                            self.set_toast(m);
                                            self.refresh_workspace_views();
                                        }
                                    }
                                });
                            });
                        }
                    }
                    ui.add_space(10.0);

                    let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                    let mut refresh = false;
                    ui.horizontal(|ui| {
                        studio_text_input(ui, p, &mut note, "可选补充意见或返工指示...", false, 280.0);
                        if btn_primary(ui, p, "拍板放行").clicked() {
                            if let Ok(m) = self.orch.act_outbox(&item.id, "approve", &note) {
                                self.set_toast(m);
                                refresh = true;
                            }
                        }
                        if btn_tone(ui, p, "打回返工", Tone::Orange).clicked() {
                            let reason = if note.is_empty() { "按验真清单打回" } else { &note };
                            if let Ok(m) = self.orch.act_outbox(&item.id, "rework", reason) {
                                self.set_toast(m);
                            }
                        }
                    });
                    self.outbox_notes.insert(item.id.clone(), note);
                    if refresh {
                        self.refresh_workspace_views();
                    }
                });
                ui.add_space(10.0);
            }
        });
    }

    pub(super) fn render_workers_view(&mut self, ui: &mut egui::Ui, p: &Palette, tasks: &[Task]) {
        page_header(
            ui,
            p,
            "受管会话池 (Git Worktree 隔离 + 独立验真 + 3 大诚实出口)",
            "每个后台 Worker 独占任务隔离与加权 Token 保险丝，禁止修改 Git HEAD 既有测试",
            |_| {},
        );
        if tasks.is_empty() {
            if empty_state(
                ui,
                p,
                "当前暂无后台隔离 Worker",
                "按 Ctrl+K 或点击右上角「+ 派发任务」启动隔离开发会话。",
                Some("+ 派发任务"),
            ) {
                self.show_dispatch_modal = true;
            }
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for t in tasks {
                let st_col = match t.status {
                    TaskStatus::Done => p.success,
                    TaskStatus::Stalled | TaskStatus::Failed => p.danger,
                    _ => p.warning,
                };
                orca_worker_update_card(
                    ui,
                    p,
                    &t.title,
                    &format!("{} · {} / {} τ", t.routed_model, t.token_ledger.weighted_tau, t.token_cap_tau),
                    if t.last_summary.is_empty() { "后台隔离推进中..." } else { &t.last_summary },
                    st_col,
                );
                ui.add_space(8.0);
            }
        });
    }

}
