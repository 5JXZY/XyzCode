//! XyzCode Cognitive Lens (9 Timeless Principles) & Personal Compound Handbook View.
//! Organized into 3 collapsible lifecycle categories + 1 collapsible Compound Handbook section.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, collapsible_section,
    set_collapsible_sections_open, studio_text_input, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke};
use focusdeck_core::cognitive_lens::{find_lens_by_id, lenses_by_stage, LensStage};

const LENS_SECTIONS: &[&str] = &[
    "xyz_lens_stage_1",
    "xyz_lens_stage_2",
    "xyz_lens_stage_3",
    "xyz_lens_compound_book",
];

impl FocusDeckApp {
    pub(super) fn render_cognitive_lenses_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let st = self.orch.active_cognitive_lenses();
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
                        RichText::new("思维透镜 · 9 大经典原理（最多叠 2 枚防臃肿）")
                            .color(p.fg)
                            .strong()
                            .size(13.2),
                    );
                    if let Some(ref bid) = st.base_lens {
                        if let Some(l) = find_lens_by_id(bid) {
                            if btn_accent(ui, p, &format!("常驻: {} ×", l.name))
                                .on_hover_text("点击取消常驻底色")
                                .clicked()
                            {
                                let _ = self.orch.set_base_cognitive_lens(None);
                                self.set_toast("已取消常驻思维底色");
                            }
                        }
                    }
                    if let Some(ref tid) = st.turn_lens {
                        if let Some(l) = find_lens_by_id(tid) {
                            if btn_primary(ui, p, &format!("本轮: {} ×", l.name))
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

        // 3 Collapsible Lifecycle Stage Categories (Stage 1 open by default, Stages 2 & 3 neatly foldable!)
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
                                    RichText::new(format!("适用：{}", l.when_to_use))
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

        // 4th Collapsible Category: Personal Compound Handbook (Cross-Model Permanent Rules)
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
                            Ok(r) => self.set_toast(format!("已沉淀复利原则「{}」", r.title)),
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
    }
}
