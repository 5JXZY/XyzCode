//! 14 Real-World Profession Packs, Custom Workflow Studio & 14-Channel Notifications.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_accent, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary, page_header,
    studio_multiline_input, studio_text_input, surface_card, Tone,
};
use eframe::egui::{self, RichText};
use focusdeck_core::professions::{all_professions, get_profession, ProfessionDomain};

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
                ui.horizontal_wrapped(|ui| {
                    for prof in all
                        .iter()
                        .filter(|pr| self.wf_domain_filter.map(|d| pr.domain == d).unwrap_or(true))
                    {
                        let active = prof.id == active_id;
                        let resp = if active { btn_primary(ui, p, prof.name) } else { btn_secondary(ui, p, prof.name) };
                        if resp.clicked() {
                            let _ = self.orch.set_profession_id(prof.id);
                            self.set_toast(format!("已切换职业场景：{}", prof.name));
                        }
                    }
                });
                ui.add_space(10.0);
                let active = get_profession(&active_id);
                accent_card(ui, p, Tone::Orange, |ui| {
                    ui.label(RichText::new(format!("{} — {}", active.name, active.tagline)).color(p.fg).strong().size(14.0));
                    ui.add_space(6.0);
                    for c in active.hard_constraints {
                        ui.label(RichText::new(format!("• 红线约束：{}", c)).color(p.fg_muted).size(12.2));
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for tpl in active.templates {
                            if btn_secondary(ui, p, &format!("一键套用 · {}", tpl.title)).clicked() {
                                self.d_title = tpl.title.into();
                                self.d_prompt = tpl.prompt.into();
                                self.d_criteria = tpl.criteria.into();
                                self.show_dispatch_modal = true;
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
                        self.set_toast("已保存自定义工作流");
                    }
                });
            });
        });
    }
}
