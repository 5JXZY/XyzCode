//! XyzCode Quality & Safety Audit — Organized into Collapsible Categories (Occam's Razor).

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_ghost, btn_primary, btn_secondary, collapsible_section, kpi_tile, page_header, pill_badge,
    set_collapsible_sections_open, surface_card, Tone,
};
use eframe::egui::{self, Align, RichText, Vec2};
use focusdeck_core::goldmines::{stage_permission_boundary, PipelineStage};

const GOLDMINE_SECTIONS: &[&str] = &[
    "xyz_gm_telemetry",
    "xyz_gm_decay",
    "xyz_gm_architecture",
];

impl FocusDeckApp {
    pub(super) fn render_goldmines_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        page_header(
            ui,
            p,
            "质量与安全体检",
            "运行遥测、规则消融减法审计与四阶段权限隔离边界（按类折叠）",
            |ui| {
                if btn_ghost(ui, p, "全部收起").clicked() {
                    set_collapsible_sections_open(ui.ctx(), GOLDMINE_SECTIONS, false);
                }
                if btn_ghost(ui, p, "全部展开").clicked() {
                    set_collapsible_sections_open(ui.ctx(), GOLDMINE_SECTIONS, true);
                }
                if btn_primary(ui, p, "运行 L5 护栏自进化分析").clicked() {
                    match self.orch.trigger_l5_evolution() {
                        Some(prop) => self.set_toast(format!("已生成 L5 提案「{}」并推入 L2 人工拍板台！", prop.title)),
                        None => self.set_toast("当前无足够失败 Trace，系统护栏处于健康状态！"),
                    }
                }
            },
        );
        egui::ScrollArea::vertical().id_salt("xyz_goldmines_scroll").show(ui, |ui| {
            // 1. Telemetry (Open by default)
            let tel = self.orch.get_decoupled_telemetry();
            let cur_spec = self.orch.default_compute_spec();
            collapsible_section(
                ui,
                p,
                GOLDMINE_SECTIONS[0],
                "一、存算分离北极星遥测",
                cur_spec.profile.label(),
                Tone::Brand,
                true,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("FS-Direct 零 Shell 直连与算力唤醒延迟监控").color(p.fg_muted).size(11.6));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_secondary(ui, p, "执行隐式快照扁平 GC").clicked() {
                                let rpt = self.orch.run_checkpoint_flat_gc(12, true);
                                self.set_toast(rpt.summary);
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.columns(3, |tcols| {
                        kpi_tile(
                            &mut tcols[0],
                            p,
                            "FS-Direct 省算率",
                            &format!("{} 直连 / {} 计算", tel.fs_direct_calls, tel.compute_exec_calls),
                            &format!("{}%", tel.fs_direct_ratio_pct),
                            "文件读写零 Shell / 零 VM 唤醒",
                            tel.fs_direct_ratio_pct as f32 / 100.0,
                            Tone::Success,
                        );
                        kpi_tile(
                            &mut tcols[1],
                            p,
                            "附着延迟 (Attach)",
                            &format!("最近 {} ms", tel.last_attach_ms),
                            &format!("{} ms", tel.avg_attach_ms),
                            "exec 触发到算力就绪耗时",
                            if tel.avg_attach_ms > 0 { (1.0 - (tel.avg_attach_ms as f32 / 2000.0)).clamp(0.1, 1.0) } else { 0.95 },
                            Tone::Brand,
                        );
                        kpi_tile(
                            &mut tcols[2],
                            p,
                            "交接延迟 (Handoff)",
                            &format!("最近 {} ms", tel.last_handoff_ms),
                            &format!("{} ms", tel.avg_handoff_ms),
                            "执行完毕到释放算力落盘耗时",
                            if tel.avg_handoff_ms > 0 { (1.0 - (tel.avg_handoff_ms as f32 / 1000.0)).clamp(0.1, 1.0) } else { 0.95 },
                            Tone::Purple,
                        );
                    });
                },
            );

            ui.add_space(10.0);

            // 2. Harness Decay / Ablation Subtraction Audit (Open by default)
            let decay = self.orch.run_decay_audit();
            let decay_badge = if decay.is_empty() {
                "全部健康".into()
            } else {
                format!("{} 条可精简", decay.len())
            };
            collapsible_section(
                ui,
                p,
                GOLDMINE_SECTIONS[1],
                "二、规则消融与防腐减法体检",
                &decay_badge,
                if decay.is_empty() { Tone::Success } else { Tone::Warning },
                true,
                |ui| {
                    if decay.is_empty() {
                        ui.horizontal(|ui| {
                            pill_badge(ui, p, "PASS", Tone::Success);
                            ui.label(RichText::new("体检通过：当前无过期或零命中的冗余自然语言规则。").color(p.success_fg).size(12.2));
                        });
                    } else {
                        for d in decay {
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(ui, p, &format!("{}天 · 命中{}次", d.age_days, d.hit_count), Tone::Warning);
                                ui.label(RichText::new(&d.label).color(p.fg).strong());
                                ui.label(RichText::new(&d.recommendation).color(p.fg_muted).size(11.6));
                                if d.target_kind == "ledger_rule" && btn_secondary(ui, p, "消融精简").clicked() {
                                    let _ = self.orch.resolve_ledger_rule(&d.target_id);
                                    self.set_toast("已按消融实验精简冗余旧规则");
                                }
                            });
                        }
                    }
                },
            );

            ui.add_space(10.0);

            // 3. Architecture & 4-Stage Isolation Matrix (Folded by default — Occam's Razor!)
            collapsible_section(
                ui,
                p,
                GOLDMINE_SECTIONS[2],
                "三、三层防线架构与四阶段权限隔离矩阵",
                "4 阶段边界",
                Tone::Neutral,
                false,
                |ui| {
                    ui.columns(3, |cols| {
                        surface_card(&mut cols[0], p, |ui| {
                            pill_badge(ui, p, "HARNESS · 空间层", Tone::Brand);
                            ui.add_space(6.0);
                            ui.label(RichText::new("工具 · 权限 · 状态 · 传感器").color(p.fg).strong().size(12.6));
                            ui.add_space(4.0);
                            ui.label(RichText::new("• 外部密钥隔离代理\n• ACI 手术刀日志压缩 (#02)\n• 契约越界硬核验 (#01)").color(p.fg_muted).size(11.4));
                        });
                        surface_card(&mut cols[1], p, |ui| {
                            pill_badge(ui, p, "LOOP · 时间循环层", Tone::Success);
                            ui.add_space(6.0);
                            ui.label(RichText::new("三大诚实出口 · 收敛检测").color(p.fg).strong().size(12.6));
                            ui.add_space(4.0);
                            ui.label(RichText::new("• 既有测试防作弊硬锁 (#10)\n• 连续 2 轮不降即 STALL (#08)\n• 并行 ALL 防震荡 (#09)").color(p.fg_muted).size(11.4));
                        });
                        surface_card(&mut cols[2], p, |ui| {
                            pill_badge(ui, p, "GRAPH · 结构编排层", Tone::Purple);
                            ui.add_space(6.0);
                            ui.label(RichText::new("隔离流水线 · 打破致命三角").color(p.fg).strong().size(12.6));
                            ui.add_space(4.0);
                            ui.label(RichText::new("• Triage 只读隔离外部输入\n• 持久 commandId 幂等 (#14)\n• Worktree 物理防踩踏 (#16)").color(p.fg_muted).size(11.4));
                        });
                    });
                    ui.add_space(10.0);
                    egui::Grid::new("xyz_trifecta_tbl").striped(true).spacing(Vec2::new(22.0, 8.0)).show(ui, |ui| {
                        for h in ["阶段", "只读隔离", "Shell 权限", "外部通信", "接触不可信原文"] {
                            ui.label(RichText::new(h).color(p.fg_subtle).strong().size(11.5));
                        }
                        ui.end_row();
                        for st in [PipelineStage::Triage, PipelineStage::Fix, PipelineStage::Verify, PipelineStage::Review] {
                            let b = stage_permission_boundary(st);
                            ui.label(RichText::new(format!("{:?}", b.stage)).color(p.fg).strong().size(12.4));
                            pill_badge(ui, p, if b.read_only { "只读" } else { "可写" }, if b.read_only { Tone::Success } else { Tone::Warning });
                            pill_badge(ui, p, if b.allow_shell { "沙盒允许" } else { "禁止" }, if b.allow_shell { Tone::Warning } else { Tone::Success });
                            pill_badge(ui, p, if b.allow_external_comms { "允许" } else { "禁止" }, Tone::Success);
                            pill_badge(ui, p, if b.sees_raw_untrusted_input { "仅此阶段可见" } else { "物理隔离" }, if b.sees_raw_untrusted_input { Tone::Brand } else { Tone::Success });
                            ui.end_row();
                        }
                    });
                },
            );
        });
    }
}
