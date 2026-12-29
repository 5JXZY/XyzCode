//! XyzCode Cognitive Lens (9 Timeless Principles), Personal Compound Handbook,
//! Rule Ablation Lab & Custom User Lenses — Organized into Clean Collapsible Sections.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, collapsible_section, pill_badge,
    set_collapsible_sections_open, studio_text_input, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke};
use focusdeck_core::cognitive_lens::{
    lenses_by_stage, preset_custom_lenses, resolve_any_lens, AblationVerdict, LensStage,
};

const LENS_SECTIONS: &[&str] = &[
    "xyz_lens_stage_1",
    "xyz_lens_stage_2",
    "xyz_lens_stage_3",
    "xyz_lens_compound_book",
    "xyz_lens_ablation_lab",
    "xyz_lens_custom_ext",
];

impl FocusDeckApp {
    pub(super) fn render_cognitive_lenses_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let st = self.orch.active_cognitive_lenses();
        let custom_lenses = self.orch.list_custom_lenses();
        let rules = self.orch.list_compound_rules();
        let enabled_rules_n = rules.iter().filter(|r| r.enabled).count();

        // Compact top control bar: Active lenses + Auto-Suggest toggle + Fold All / Expand All
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(11))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("思维透镜 · 9 大经典原理 + 复利手册 + 规则消融（最多叠 2 枚）")
                            .color(p.fg)
                            .strong()
                            .size(13.0),
                    );
                    if let Some(ref bid) = st.base_lens {
                        if let Some((_, name, _, _)) = resolve_any_lens(bid, &custom_lenses) {
                            if btn_accent(ui, p, &format!("常驻: {} ×", name))
                                .on_hover_text("点击取消常驻底色")
                                .clicked()
                            {
                                let _ = self.orch.set_base_cognitive_lens(None);
                                self.set_toast("已取消常驻思维底色");
                            }
                        }
                    }
                    if let Some(ref tid) = st.turn_lens {
                        if let Some((_, name, _, _)) = resolve_any_lens(tid, &custom_lenses) {
                            if btn_primary(ui, p, &format!("本轮: {} ×", name))
                                .on_hover_text("点击取消本轮透镜")
                                .clicked()
                            {
                                let _ = self.orch.set_turn_cognitive_lens(None);
                                self.set_toast("已取消本轮思维透镜");
                            }
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "全部收起").clicked() {
                            set_collapsible_sections_open(ui.ctx(), LENS_SECTIONS, false);
                        }
                        if btn_ghost(ui, p, "全部展开").clicked() {
                            set_collapsible_sections_open(ui.ctx(), LENS_SECTIONS, true);
                        }
                        let mut auto_on = st.auto_suggest;
                        if ui
                            .checkbox(&mut auto_on, "对话中智能推荐")
                            .on_hover_text("输入报错/学习/批量/合入等信号时，在输入框上方轻提示可用理论")
                            .changed()
                        {
                            let _ = self.orch.set_lens_auto_suggest(auto_on);
                            self.set_toast(if auto_on {
                                "已开启对话中思维透镜智能推荐"
                            } else {
                                "已关闭对话中自动推荐（可随时手动点选）"
                            });
                        }
                    });
                });
            });

        ui.add_space(10.0);

        // 1-3: 3 Collapsible Lifecycle Stage Categories (Stage 1 open by default, Stages 2 & 3 neatly folded!)
        for (idx, stage) in LensStage::all().iter().enumerate() {
            let lenses = lenses_by_stage(*stage);
            let sec_id = LENS_SECTIONS[idx];
            let active_in_stage = lenses.iter().any(|l| {
                st.base_lens.as_deref() == Some(l.id) || st.turn_lens.as_deref() == Some(l.id)
            });
            let badge = if active_in_stage {
                format!("{} 项 · 已启用", lenses.len())
            } else {
                format!("{} 项", lenses.len())
            };
            let tone = if active_in_stage { Tone::Brand } else { Tone::Neutral };
            collapsible_section(ui, p, sec_id, stage.title(), &badge, tone, idx == 0, |ui| {
                for l in lenses {
                    let is_base = st.base_lens.as_deref() == Some(l.id);
                    let is_turn = st.turn_lens.as_deref() == Some(l.id);
                    Frame::NONE
                        .fill(if is_base || is_turn { p.card_selected } else { p.card_elevated })
                        .corner_radius(CornerRadius::same(9))
                        .stroke(Stroke::new(
                            1.0_f32,
                            if is_base || is_turn { p.accent } else { p.border },
                        ))
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("{:02} {}", l.index, l.name))
                                            .color(p.fg)
                                            .strong()
                                            .size(12.8),
                                    );
                                    ui.label(
                                        RichText::new(format!("· {}", l.motto))
                                            .color(p.accent_fg)
                                            .size(11.6),
                                    );
                                    ui.label(
                                        RichText::new(l.slash_alias)
                                            .monospace()
                                            .color(p.fg_subtle)
                                            .size(10.6),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_ghost(ui, p, "填入对话")
                                            .on_hover_text("将该方法论排查/学习指令直接填入对话输入框")
                                            .clicked()
                                        {
                                            let _ = self.orch.set_turn_cognitive_lens(Some(l.id));
                                            self.chat_input = l.quick_action_prompt.to_string();
                                            self.tab = MainTab::Chat;
                                            self.set_toast(format!("已带入「{}」指令并开启本轮透镜", l.name));
                                        }
                                        if l.id == "pareto"
                                            && btn_ghost(ui, p, "绑定二八权限锁")
                                                .on_hover_text("开启高危拦截 + 既有测试锁，同时设为二八常驻底色")
                                                .clicked()
                                        {
                                            let _ = self.orch.apply_pareto_guardrail_preset();
                                            self.set_toast("已启用二八法则硬锁：20% 不可逆高危强拦，80% 可回滚操作直通");
                                        }
                                        let base_lbl = if is_base { "✓ 常驻底色" } else { "设为常驻" };
                                        let r_base = if is_base {
                                            btn_accent(ui, p, base_lbl)
                                        } else {
                                            btn_ghost(ui, p, base_lbl)
                                        };
                                        if r_base.clicked() {
                                            let next = if is_base { None } else { Some(l.id) };
                                            let _ = self.orch.set_base_cognitive_lens(next);
                                            self.set_toast(if next.is_some() {
                                                format!("已设「{}」为跨会话常驻底色", l.name)
                                            } else {
                                                format!("已取消「{}」常驻底色", l.name)
                                            });
                                        }
                                        let turn_lbl = if is_turn { "✓ 本轮已选" } else { "本轮选用" };
                                        let r_turn = if is_turn {
                                            btn_primary(ui, p, turn_lbl)
                                        } else {
                                            btn_secondary(ui, p, turn_lbl)
                                        };
                                        if r_turn.clicked() {
                                            let next = if is_turn { None } else { Some(l.id) };
                                            let _ = self.orch.set_turn_cognitive_lens(next);
                                            self.set_toast(if next.is_some() {
                                                format!("已启用本轮思维透镜：{}", l.name)
                                            } else {
                                                "已取消本轮思维透镜".into()
                                            });
                                        }
                                    });
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(format!("大白话：{} · 举例：{}", l.plain_tagline, l.example_zh))
                                        .color(p.fg_muted)
                                        .size(11.3),
                                );
                            });
                        });
                    ui.add_space(6.0);
                }
            });
            ui.add_space(8.0);
        }

        // 4. Collapsible Personal Compound Handbook (Cross-Model Permanent Rules)
        let cmp_badge = format!("{} 条生效 / 共 {} 条", enabled_rules_n, rules.len());
        collapsible_section(
            ui,
            p,
            LENS_SECTIONS[3],
            "四、个人复利手册（跨模型永久沉淀）",
            &cmp_badge,
            if enabled_rules_n > 0 { Tone::Success } else { Tone::Neutral },
            false,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("同一纠正说两次就提炼为简短原则写入此处，自动注入每次对话，换任何模型无需重教。")
                            .color(p.fg_muted)
                            .size(11.4),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "同步到 .xyzcode/rules/compound-handbook.md").clicked() {
                            match self.orch.sync_compound_handbook_to_workspace() {
                                Ok(path) => self.set_toast(format!("已同步复利手册到 {}", path.display())),
                                Err(e) => self.set_toast(format!("同步失败: {}", e)),
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.compound_title_input, "原则标题（如 改前先复现）", false, 180.0);
                    studio_text_input(
                        ui,
                        p,
                        &mut self.compound_content_input,
                        "40 字以内通用原则（触发条件 + 动作准则）...",
                        false,
                        (ui.available_width() - 96.0).max(120.0),
                    );
                    if btn_primary(ui, p, "沉淀入册").clicked() && !self.compound_content_input.trim().is_empty() {
                        let t = std::mem::take(&mut self.compound_title_input);
                        let c = std::mem::take(&mut self.compound_content_input);
                        let lid = self.compound_lens_id.clone();
                        match self.orch.add_compound_rule(t, lid, c) {
                            Ok(r) => self.set_toast(format!("已沉淀复利原则「{}」（+4 智识 XP）", r.title)),
                            Err(e) => self.set_toast(format!("保存失败: {}", e)),
                        }
                    }
                });
                if !rules.is_empty() {
                    ui.add_space(8.0);
                    for r in &rules {
                        Frame::NONE
                            .fill(p.card_elevated)
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let mut en = r.enabled;
                                    if ui.checkbox(&mut en, "").changed() {
                                        let _ = self.orch.toggle_compound_rule(&r.id);
                                    }
                                    ui.label(RichText::new(&r.title).color(p.fg).strong().size(12.0));
                                    ui.label(RichText::new(&r.content).color(p.fg_muted).size(11.5));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_ghost(ui, p, "删除").clicked() {
                                            let _ = self.orch.delete_compound_rule(&r.id);
                                            self.set_toast("已删除该复利条目");
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            },
        );
        ui.add_space(8.0);

        // 5. Collapsible Rule Ablation Lab (0-Token Subtraction & Deterministic Hook Upgrade!)
        let ab_rep = self.orch.run_rule_ablation_audit();
        let ab_badge = if ab_rep.prune_count == 0 && ab_rep.hook_upgrade_count == 0 {
            format!("{} 条全健康", ab_rep.total_audited)
        } else {
            let mut parts = Vec::new();
            if ab_rep.prune_count > 0 {
                parts.push(format!("删减 {}", ab_rep.prune_count));
            }
            if ab_rep.hook_upgrade_count > 0 {
                parts.push(format!("转Hook {}", ab_rep.hook_upgrade_count));
            }
            if ab_rep.estimated_tokens_reclaimable > 0 {
                parts.push(format!("省 ~{} tok", ab_rep.estimated_tokens_reclaimable));
            }
            parts.join(" · ")
        };
        let ab_tone = if ab_rep.hook_upgrade_count > 0 || ab_rep.prune_count > 0 {
            Tone::Warning
        } else {
            Tone::Success
        };
        collapsible_section(
            ui,
            p,
            LENS_SECTIONS[4],
            "五、规则消融实验（给旧规则做减法 · 漏防升级为硬 Hook）",
            &ab_badge,
            ab_tone,
            false,
            |ui| {
                ui.label(
                    RichText::new("定期做消融体检：拿掉也不影响效果的旧条款直接删；文字反复强调仍管不住的红线禁令，一键升级为确定性脚本 Hook。")
                        .color(p.fg_muted)
                        .size(11.4),
                );
                ui.add_space(6.0);
                if ab_rep.items.is_empty() {
                    ui.label(
                        RichText::new("当前仓库尚无冗长规则或复利条目需要消融，规则体系保持极简健康。")
                            .color(p.success_fg)
                            .size(11.6),
                    );
                } else {
                    for it in &ab_rep.items {
                        let v_tone = match it.verdict {
                            AblationVerdict::KeepActive => Tone::Success,
                            AblationVerdict::DeleteCandidate => Tone::Warning,
                            AblationVerdict::UpgradeToHardHook => Tone::Orange,
                        };
                        Frame::NONE
                            .fill(p.card_elevated)
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    pill_badge(ui, p, it.verdict.label_zh(), v_tone);
                                    ui.label(RichText::new(&it.label).color(p.fg).strong().size(11.8));
                                    ui.label(
                                        RichText::new(format!("({}字 · {})", it.char_count, it.reason))
                                            .color(p.fg_muted)
                                            .size(11.0),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if it.verdict == AblationVerdict::UpgradeToHardHook
                                            && btn_accent(ui, p, "升级为硬 Hook").clicked()
                                        {
                                            match self.orch.upgrade_rule_to_hard_hook(&it.label, &it.reason) {
                                                Ok(path) => self.set_toast(format!(
                                                    "已开启确定性硬锁并生成脚本 Hook：{}",
                                                    path.display()
                                                )),
                                                Err(e) => self.set_toast(format!("升级失败: {}", e)),
                                            }
                                        }
                                        if it.verdict == AblationVerdict::DeleteCandidate {
                                            if it.target_kind == "ledger_rule"
                                                && btn_secondary(ui, p, "消融删减").clicked()
                                            {
                                                let _ = self.orch.resolve_ledger_rule(&it.target_id);
                                                self.set_toast("已消融精简该冗余旧规则");
                                            } else if it.target_kind == "compound_rule"
                                                && btn_secondary(ui, p, "停用精简").clicked()
                                            {
                                                let _ = self.orch.toggle_compound_rule(&it.target_id);
                                                self.set_toast("已停用该冗长复利条目");
                                            }
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            },
        );
        ui.add_space(8.0);

        // 6. Collapsible Custom User Cognitive Lenses Extension
        let ext_badge = format!("{} 个自定义", custom_lenses.len());
        collapsible_section(
            ui,
            p,
            LENS_SECTIONS[5],
            "六、自定义思维法扩展（逆向思维 · 控制变量 · 苏格拉底）",
            &ext_badge,
            Tone::Neutral,
            false,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("一键导入经典扩展:").color(p.fg_muted).size(11.2));
                    for (name, motto, when, contract) in preset_custom_lenses() {
                        if btn_secondary(ui, p, &format!("+ {}", name))
                            .on_hover_text(format!("{} — {}", motto, when))
                            .clicked()
                        {
                            let _ = self.orch.add_custom_lens(name, motto, when, contract);
                            self.set_toast(format!("已添加扩展思维法「{}」", name));
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.custom_lens_name, "名称（如 逆向思维）", false, 150.0);
                    studio_text_input(ui, p, &mut self.custom_lens_motto, "一句话心法", false, 170.0);
                    studio_text_input(
                        ui,
                        p,
                        &mut self.custom_lens_contract,
                        "注入提示词契约（留空自动生成）...",
                        false,
                        (ui.available_width() - 88.0).max(120.0),
                    );
                    if btn_primary(ui, p, "添加").clicked() && !self.custom_lens_name.trim().is_empty() {
                        let n = std::mem::take(&mut self.custom_lens_name);
                        let m = std::mem::take(&mut self.custom_lens_motto);
                        let c = std::mem::take(&mut self.custom_lens_contract);
                        match self.orch.add_custom_lens(n, m, "自定义方法论场景", c) {
                            Ok(cl) => self.set_toast(format!("已创建自定义思维法「{}」", cl.name)),
                            Err(e) => self.set_toast(format!("创建失败: {}", e)),
                        }
                    }
                });
                if !custom_lenses.is_empty() {
                    ui.add_space(8.0);
                    for cl in &custom_lenses {
                        let is_turn = st.turn_lens.as_deref() == Some(cl.id.as_str());
                        Frame::NONE
                            .fill(if is_turn { p.card_selected } else { p.card_elevated })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, if is_turn { p.accent } else { p.border }))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&cl.name).color(p.fg).strong().size(12.0));
                                    ui.label(RichText::new(format!("· {}", cl.motto)).color(p.accent_fg).size(11.2));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_ghost(ui, p, "删除").clicked() {
                                            let _ = self.orch.delete_custom_lens(&cl.id);
                                            self.set_toast("已删除自定义思维法");
                                        }
                                        let lbl = if is_turn { "✓ 本轮已选" } else { "本轮选用" };
                                        let r = if is_turn { btn_primary(ui, p, lbl) } else { btn_secondary(ui, p, lbl) };
                                        if r.clicked() {
                                            let next = if is_turn { None } else { Some(cl.id.as_str()) };
                                            let _ = self.orch.set_turn_cognitive_lens(next);
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            },
        );
    }
}
