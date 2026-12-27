//! 14 Real-World Profession Packs, Custom Workflow Studio & 14-Channel Notifications.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_primary, btn_primary_kbd, btn_secondary, btn_tone, page_header, pill_badge,
    studio_multiline_input, studio_text_input, surface_card, Tone,
};
use eframe::egui::{self, Align, RichText};
use focusdeck_core::notify::{all_channel_specs, send_channel_message, send_desktop_popup};
use focusdeck_core::professions::{all_professions, get_profession};
use std::sync::Arc;

impl FocusDeckApp {    pub(super) fn render_workflows_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        page_header(
            ui,
            p,
            "14 现实职业场景包 · 实战模板 & 自定义工作流",
            "切换职业角色自动注入专属红线约束与验收标准，支持绑定并行 ALL 校验命令",
            |_| {},
        );
        egui::ScrollArea::vertical().show(ui, |ui| {
            let active_id = self.orch.profession_id();
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for prof in all_professions() {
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

    pub(super) fn render_notify_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        page_header(
            ui,
            p,
            "14 渠道提醒 & 原生 OS 桌面弹窗",
            "飞书 / 企微 / 钉钉 / QQ / Telegram / Discord / Slack / 邮件 / Bark / Server酱 等 14 个开放协议",
            |ui| {
                if btn_primary(ui, p, "测试原生系统弹窗").clicked() {
                    let _ = send_desktop_popup("FocusDeck Studio (Pure Rust)", "原生桌面通知链路正常，L2 拍板卡将第一时间送达！");
                    self.set_toast("已发送原生系统桌面弹窗测试");
                }
            },
        );
        let specs = all_channel_specs();
        egui::ScrollArea::vertical().show(ui, |ui| {
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, sp) in specs.iter().enumerate() {
                        let label = if sp.supports_two_way { format!("{} · 双向", sp.label) } else { sp.label.to_string() };
                        let resp = if self.ch_spec_idx == i { btn_primary(ui, p, &label) } else { btn_secondary(ui, p, &label) };
                        if resp.clicked() {
                            self.ch_spec_idx = i;
                            self.ch_name = sp.label.into();
                            self.ch_fields.clear();
                            self.ch_two_way = sp.supports_two_way;
                        }
                    }
                });
                let sp = &specs[self.ch_spec_idx];
                ui.add_space(10.0);
                ui.label(RichText::new(sp.hint).color(p.fg_muted).size(12.0));
                ui.add_space(8.0);
                for (fk, fl, secret) in sp.fields {
                    let val = self.ch_fields.entry((*fk).to_string()).or_default();
                    ui.label(RichText::new(*fl).color(p.fg_muted).size(11.6));
                    studio_text_input(ui, p, val, *fl, *secret, 440.0);
                    ui.add_space(4.0);
                }
                ui.add_space(6.0);
                if btn_primary(ui, p, "保存并启用渠道").clicked() {
                    let _ = self.orch.save_notify_channel(self.ch_name.clone(), sp.channel_type.into(), self.ch_two_way, self.ch_fields.clone());
                    self.set_toast(format!("已保存提醒渠道「{}」", self.ch_name));
                }
            });
            let chs = self.orch.store.list_notify_channels();
            if !chs.is_empty() {
                ui.add_space(10.0);
                surface_card(ui, p, |ui| {
                    for ch in chs {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&ch.name).color(p.fg).strong());
                            pill_badge(ui, p, &ch.channel_type, Tone::Neutral);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_notify_channel(&ch.id);
                                }
                                if btn_secondary(ui, p, "测试推送").clicked() {
                                    let ch_c = ch.clone();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let r = send_channel_message(&ch_c, "FocusDeck Studio 联调测试", "100% 纯 Rust 通知链路正常！").await;
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(match r {
                                                Ok(m) => format!("推送成功: {}", m),
                                                Err(e) => format!("推送失败: {}", e),
                                            });
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                    }
                });
            }
        });
    }

}
