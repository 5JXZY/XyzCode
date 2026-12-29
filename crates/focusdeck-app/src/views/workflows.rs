//! 14 Real-World Profession Packs, Custom Workflow Studio & 14-Channel Notifications.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_accent, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary, btn_tone,
    hairline_divider, page_header, pill_badge, studio_multiline_input, studio_text_input,
    surface_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, RichText};
use focusdeck_core::professions::{all_professions, ProfessionDomain};

impl FocusDeckApp {
    pub(super) fn render_workflows_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        page_header(
            ui,
            p,
            "职业场景与工作流",
            "按领域快速切换专业红线规范与自定义提示词模板",
            |_| {},
        );
        egui::ScrollArea::vertical().show(ui, |ui| {
            let active_id = self.orch.profession_id();
            let all = all_professions();
            surface_card(ui, p, |ui| {
                // Clean Domain Filter Tabs (eliminates 26-button flat cognitive wall!)
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let all_lbl = format!("全部 ({})", all.len());
                    if self.wf_domain_filter.is_none() {
                        let _ = btn_accent(ui, p, &all_lbl);
                    } else if btn_ghost(ui, p, &all_lbl).clicked() {
                        self.wf_domain_filter = None;
                    }
                    for &(dom, lbl) in &[
                        (ProfessionDomain::Engineering, "研发与安全"),
                        (ProfessionDomain::VideoCreative, "影视与创作"),
                        (ProfessionDomain::LegalCompliance, "法律合规"),
                        (ProfessionDomain::FinanceAnalysis, "金融分析"),
                        (ProfessionDomain::WritingProduct, "产品与研究"),
                        (ProfessionDomain::DesignVisual, "视觉设计"),
                        (ProfessionDomain::GrowthOps, "增长运营"),
                    ] {
                        let cnt = all.iter().filter(|x| x.domain == dom).count();
                        if cnt == 0 {
                            continue;
                        }
                        let tag = format!("{} ({})", lbl, cnt);
                        if self.wf_domain_filter == Some(dom) {
                            let _ = btn_accent(ui, p, &tag);
                        } else if btn_ghost(ui, p, &tag).clicked() {
                            self.wf_domain_filter = Some(dom);
                        }
                    }
                });
                ui.add_space(8.0);
                let domain_filter = self.wf_domain_filter;
                ui.horizontal_wrapped(|ui| {
                    for prof in all
                        .iter()
                        .filter(|pr| domain_filter.map(|d| pr.domain == d).unwrap_or(true))
                    {
                        let active = prof.id == active_id;
                        let resp = if active { btn_primary(ui, p, prof.name) } else { btn_secondary(ui, p, prof.name) };
                        if resp.clicked() {
                            if let Ok(rp) = self.orch.switch_profession_with_mind_graph(prof.id) {
                                let auto_pii = matches!(
                                    rp.domain,
                                    ProfessionDomain::LegalCompliance | ProfessionDomain::FinanceAnalysis
                                );
                                self.apply_profession_ui_sync(rp.canvas_kind, auto_pii);
                                self.set_toast(format!(
                                    "已切换职业场景：{} · 右屏：{}",
                                    rp.name,
                                    rp.canvas_kind.label()
                                ));
                            }
                        }
                    }
                });
                ui.add_space(10.0);
                let active = self.orch.resolved_profession();
                accent_card(ui, p, Tone::Orange, |ui| {
                    ui.label(RichText::new(format!("{} — {}", active.name, active.tagline)).color(p.fg).strong().size(14.0));
                    ui.add_space(6.0);
                    for c in &active.hard_constraints {
                        ui.label(RichText::new(format!("• 红线约束：{}", c)).color(p.fg_muted).size(12.2));
                    }
                    ui.add_space(8.0);
                    let builtin_tpls = all.iter().find(|pr| pr.id == active.id).map(|pr| pr.templates);
                    ui.horizontal_wrapped(|ui| {
                        if let Some(tpls) = builtin_tpls {
                            for tpl in tpls {
                                if btn_secondary(ui, p, &format!("一键套用 · {}", tpl.title)).clicked() {
                                    self.d_title = tpl.title.into();
                                    self.d_prompt = tpl.prompt.into();
                                    self.d_criteria = tpl.criteria.into();
                                    self.show_dispatch_modal = true;
                                }
                            }
                        } else {
                            for (lbl, prompt_txt) in &active.next_moves {
                                if btn_secondary(ui, p, &format!("一键套用 · {}", lbl)).clicked() {
                                    self.d_title = lbl.clone();
                                    self.d_prompt = prompt_txt.clone();
                                    self.d_criteria.clear();
                                    self.show_dispatch_modal = true;
                                }
                            }
                        }
                    });
                });
            });
            ui.add_space(12.0);
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("自定义工作流工坊").color(p.fg).strong().size(14.0));
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("工作流名称").color(p.fg_muted).size(11.6));
                    studio_text_input(&mut cols[0], p, &mut self.wf_title, "如：PR 安全审计", false, f32::INFINITY);
                    cols[1].label(RichText::new("并行校验命令（逗号分隔）").color(p.fg_muted).size(11.6));
                    studio_text_input(&mut cols[1], p, &mut self.wf_checks, "如：cargo test, cargo clippy", false, f32::INFINITY);
                });
                ui.add_space(8.0);
                studio_multiline_input(ui, p, &mut self.wf_prompt, "提示词骨架...", 2);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.wf_criteria, "验收标准（可选）", false, (ui.available_width() - 120.0).max(200.0));
                    let ready = !self.wf_title.trim().is_empty() && !self.wf_prompt.trim().is_empty();
                    if btn_primary_kbd(ui, p, "保存工作流", None, ready).clicked() && ready {
                        let checks = self.wf_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                        let _ = self.orch.save_custom_workflow(self.wf_title.clone(), self.wf_prompt.clone(), self.wf_criteria.clone(), vec![], checks, false);
                        self.wf_title.clear();
                        self.wf_prompt.clear();
                        self.wf_criteria.clear();
                        self.wf_checks.clear();
                        self.set_toast("已保存自定义工作流，下方列表可一键运行或管理");
                    }
                });

                let saved_wfs = self.orch.store.list_workflows();
                if !saved_wfs.is_empty() {
                    ui.add_space(10.0);
                    hairline_divider(ui, p);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("已保存自定义工作流 ({})", saved_wfs.len()))
                            .color(p.fg)
                            .strong()
                            .size(12.6),
                    );
                    ui.add_space(6.0);
                    for wf in saved_wfs {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&wf.title).color(p.fg).strong().size(12.2));
                            if !wf.check_commands.is_empty() {
                                pill_badge(ui, p, &format!("{} 条校验", wf.check_commands.len()), Tone::Neutral);
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_workflow(&wf.id);
                                    self.set_toast(format!("已删除自定义工作流「{}」", wf.title));
                                }
                                if btn_primary(ui, p, "一键派单").clicked() {
                                    self.d_title = wf.title.clone();
                                    self.d_prompt = wf.prompt_skeleton.clone();
                                    self.d_criteria = wf.acceptance_criteria.clone();
                                    self.d_files = wf.expected_files.join(", ");
                                    self.d_checks = wf.check_commands.join(", ");
                                    self.d_flagship = wf.force_flagship;
                                    self.show_dispatch_modal = true;
                                }
                                if btn_ghost(ui, p, "填入对话").clicked() {
                                    self.chat_input = wf.prompt_skeleton.clone();
                                    self.tab = crate::state::MainTab::Chat;
                                    self.set_toast(format!("已填入工作流「{}」到对话输入框", wf.title));
                                }
                            });
                        });
                        ui.label(
                            RichText::new(truncate_chars(&wf.prompt_skeleton, 110))
                                .color(p.fg_muted)
                                .size(11.0),
                        );
                        ui.add_space(5.0);
                    }
                }
            });
        });
    }
}
