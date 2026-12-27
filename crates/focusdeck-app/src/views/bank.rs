//! Context Bank View (「上下文银行 · 跨会话复用资产 & 抽丝剥茧提纯工坊」).
//! Dedicated modular view matching the Amber Atelier warm design system.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_ghost, btn_primary, btn_secondary, btn_tone, hairline_divider, page_header,
    pill_badge, studio_multiline_input, studio_text_input, surface_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, RichText};
use focusdeck_core::context_bank::{distill_context_l0, BankCategory};

impl FocusDeckApp {
    pub(super) fn render_bank_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let all_entries = self.orch.list_bank_entries();
        let habits = self.orch.list_habit_candidates();
        let total_uses: u32 = all_entries.iter().map(|e| e.use_count).sum();

        page_header(
            ui,
            p,
            "上下文银行 · 跨会话复用与抽丝剥茧",
            &format!(
                "当前库存 {} 条资产 · 累计支取 {} 次 · 对话框键入 `#` 毫秒级快捷上屏（全局 / 仓库双隔离）",
                all_entries.len(),
                total_uses
            ),
            |ui| {
                if btn_secondary(ui, p, "导出 bank.json")
                    .on_hover_text("导出整套上下文银行供同事/团队共享复用")
                    .clicked()
                {
                    match self.orch.export_bank_json(None) {
                        Ok(path) => self.set_toast(format!("已导出团队共享上下文银行: {}", path.display())),
                        Err(e) => self.set_toast(format!("导出失败: {}", e)),
                    }
                }
                if btn_ghost(ui, p, "导入 bank.json").clicked() {
                    match self.orch.import_bank_json(None) {
                        Ok(n) => self.set_toast(format!("已导入 {} 条上下文银行资产", n)),
                        Err(e) => self.set_toast(format!("导入失败: {}", e)),
                    }
                }
            },
        );

        egui::ScrollArea::vertical().id_salt("amber_bank_scroll").show(ui, |ui| {
            // 1. 0-Token Habit Learner Candidates (Phrases repeated >= 3 times across sessions!)
            if !habits.is_empty() {
                accent_card(ui, p, Tone::Orange, |ui| {
                    ui.horizontal(|ui| {
                        pill_badge(ui, p, "用户习惯自学习 · 0 Token", Tone::Orange);
                        ui.label(
                            RichText::new(format!("检测到 {} 条跨会话高频重复句式，一键收入银行即可 `#` 秒调：", habits.len()))
                                .color(p.fg)
                                .strong()
                                .size(12.2),
                        );
                    });
                    ui.add_space(6.0);
                    for h in habits {
                        ui.horizontal(|ui| {
                            pill_badge(ui, p, &format!("{}次", h.count), Tone::Warning);
                            ui.label(RichText::new(truncate_chars(&h.phrase, 56)).color(p.fg).size(11.8));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "忽略").clicked() {
                                    let _ = self.orch.dismiss_habit(&h.phrase);
                                }
                                if btn_primary(ui, p, "一键收入银行").clicked() {
                                    match self.orch.promote_habit_to_bank(&h.phrase, &h.suggested_shortcut) {
                                        Ok(e) => self.set_toast(format!("已将高频习惯收入银行：#{}", e.shortcut)),
                                        Err(e) => self.set_toast(format!("收入失败: {}", e)),
                                    }
                                }
                            });
                        });
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(10.0);
            }

            // 2. Deposit & L0 "抽丝剥茧" Surgical Distill Workshop
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    let head = if self.bank_editing_id.is_some() {
                        "编辑上下文资产"
                    } else {
                        "存入新上下文 · 抽丝剥茧提纯工坊"
                    };
                    ui.label(RichText::new(head).color(p.fg).strong().size(13.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if self.bank_editing_id.is_some() && btn_ghost(ui, p, "取消编辑").clicked() {
                            self.bank_editing_id = None;
                            self.bank_shortcut.clear();
                            self.bank_title.clear();
                            self.bank_content.clear();
                            self.bank_distill_preview = None;
                        }
                        if btn_secondary(ui, p, "抽丝剥茧提纯 (L0 零Token)")
                            .on_hover_text("自动剔除废话与冗余日志，提炼关键路径、报错锚点、硬约束与校验命令")
                            .clicked()
                        {
                            if self.bank_content.trim().is_empty() {
                                self.set_toast("请先在下方粘贴冗长对话、报错或调试说明");
                            } else {
                                let rpt = distill_context_l0(&self.bank_content);
                                self.bank_content = rpt.distilled_text.clone();
                                let msg = format!(
                                    "抽丝剥茧完成：{} → {} 字符（压缩 {}%，每次支取约省 {} Token）",
                                    rpt.original_chars, rpt.distilled_chars, rpt.saved_pct, rpt.estimated_tokens_saved
                                );
                                self.bank_distill_preview = Some(msg.clone());
                                self.set_toast(msg);
                            }
                        }
                    });
                });
                ui.add_space(6.0);

                ui.columns(3, |cols| {
                    cols[0].label(RichText::new("快捷触发码 (#shortcut)").color(p.fg_muted).size(11.2));
                    studio_text_input(&mut cols[0], p, &mut self.bank_shortcut, "如 min-diff / dbg-auth", false, f32::INFINITY);

                    cols[1].label(RichText::new("资产标题").color(p.fg_muted).size(11.2));
                    studio_text_input(&mut cols[1], p, &mut self.bank_title, "简短好记的名称", false, f32::INFINITY);

                    cols[2].label(RichText::new("资产类别").color(p.fg_muted).size(11.2));
                    cols[2].horizontal_wrapped(|ui| {
                        for cat in BankCategory::all() {
                            let r = if self.bank_category == cat {
                                btn_primary(ui, p, cat.label())
                            } else {
                                btn_ghost(ui, p, cat.label())
                            };
                            if r.clicked() {
                                self.bank_category = cat;
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                studio_multiline_input(
                    ui,
                    p,
                    &mut self.bank_content,
                    "粘贴常用调试口令、报错现场或整段历史，点击右上角「抽丝剥茧提纯」可一键去噪瘦身...",
                    3,
                );
                if let Some(ref preview) = self.bank_distill_preview {
                    ui.add_space(4.0);
                    ui.label(RichText::new(preview).color(p.success_fg).size(11.2));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.bank_scope_repo, "仅当前仓库生效（取消勾选则全项目共享）");
                    ui.checkbox(&mut self.bank_pinned, "置顶优先推荐");
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let ready = !self.bank_content.trim().is_empty();
                        let save_lbl = if self.bank_editing_id.is_some() { "更新资产" } else { "存入上下文银行" };
                        if btn_primary(ui, p, save_lbl).clicked() && ready {
                            let eid = self.bank_editing_id.take();
                            match self.orch.save_bank_entry(
                                eid.as_deref(),
                                &self.bank_shortcut,
                                &self.bank_title,
                                self.bank_category,
                                &self.bank_content,
                                self.bank_scope_repo,
                                vec![],
                                self.bank_pinned,
                                0,
                            ) {
                                Ok(e) => {
                                    self.bank_shortcut.clear();
                                    self.bank_title.clear();
                                    self.bank_content.clear();
                                    self.bank_distill_preview = None;
                                    self.set_toast(format!("已存入上下文银行：#{}（对话框打 # 即可秒调）", e.shortcut));
                                }
                                Err(e) => self.set_toast(format!("保存失败: {}", e)),
                            }
                        }
                    });
                });
            });

            ui.add_space(10.0);

            // 3. Search + Category Filter + Reusable Asset Cards
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.bank_search, "检索 #触发码 / 标题 / 调试内容...", false, 240.0);
                    ui.add_space(6.0);
                    if (if self.bank_filter_cat.is_none() { btn_primary(ui, p, "全部") } else { btn_ghost(ui, p, "全部") }).clicked() {
                        self.bank_filter_cat = None;
                    }
                    for cat in BankCategory::all() {
                        let sel = self.bank_filter_cat == Some(cat);
                        if (if sel { btn_primary(ui, p, cat.label()) } else { btn_ghost(ui, p, cat.label()) }).clicked() {
                            self.bank_filter_cat = Some(cat);
                        }
                    }
                });
                ui.add_space(8.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);

                let filtered = self
                    .orch
                    .search_bank_entries(&self.bank_search, 60)
                    .into_iter()
                    .filter(|e| self.bank_filter_cat.map(|c| c == e.category).unwrap_or(true))
                    .collect::<Vec<_>>();

                if filtered.is_empty() {
                    ui.label(RichText::new("暂无匹配的上下文资产，可在上方存入或清空搜索词。").color(p.fg_subtle).size(12.0));
                } else {
                    for (idx, entry) in filtered.iter().enumerate() {
                        if idx > 0 {
                            hairline_divider(ui, p);
                            ui.add_space(6.0);
                        }
                        ui.horizontal(|ui| {
                            pill_badge(ui, p, &format!("#{}", entry.shortcut), Tone::Brand);
                            ui.label(RichText::new(&entry.title).color(p.fg).strong().size(12.8));
                            pill_badge(ui, p, entry.category.label(), Tone::Neutral);
                            if entry.scope_workspace.is_some() {
                                pill_badge(ui, p, "本仓", Tone::Warning);
                            } else {
                                pill_badge(ui, p, "全局", Tone::Success);
                            }
                            ui.label(
                                RichText::new(format!("支取 {} 次", entry.use_count))
                                    .monospace()
                                    .color(p.fg_subtle)
                                    .size(10.6),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.delete_bank_entry(&entry.id);
                                    self.set_toast(format!("已删除上下文 #{}", entry.shortcut));
                                }
                                if btn_ghost(ui, p, if entry.pinned { "★" } else { "☆" })
                                    .on_hover_text("置顶 / 取消置顶")
                                    .clicked()
                                {
                                    let _ = self.orch.toggle_bank_pin(&entry.id);
                                }
                                if btn_ghost(ui, p, "编辑").clicked() {
                                    self.bank_editing_id = Some(entry.id.clone());
                                    self.bank_shortcut = entry.shortcut.clone();
                                    self.bank_title = entry.title.clone();
                                    self.bank_category = entry.category;
                                    self.bank_content = entry.content.clone();
                                    self.bank_scope_repo = entry.scope_workspace.is_some();
                                    self.bank_pinned = entry.pinned;
                                }
                                if btn_secondary(ui, p, "注入派单")
                                    .on_hover_text("带入后台隔离 Worker 派单弹窗 (Ctrl+K)")
                                    .clicked()
                                {
                                    if let Some(w) = self.orch.withdraw_bank_entry(&entry.id) {
                                        if !self.d_prompt.trim().is_empty() {
                                            self.d_prompt.push_str("\n\n");
                                        }
                                        self.d_prompt.push_str(&w.content);
                                        self.show_dispatch_modal = true;
                                        self.set_toast(format!("已将 #{} 注入后台派单说明", w.shortcut));
                                    }
                                }
                                if btn_primary(ui, p, "支取到对话")
                                    .on_hover_text("插入主对话输入框并跳转")
                                    .clicked()
                                {
                                    if let Some(w) = self.orch.withdraw_bank_entry(&entry.id) {
                                        if !self.chat_input.trim().is_empty() {
                                            self.chat_input.push('\n');
                                        }
                                        self.chat_input.push_str(&w.content);
                                        self.tab = MainTab::Chat;
                                        self.set_toast(format!("已支取 #{} 到对话输入框", w.shortcut));
                                    }
                                }
                            });
                        });
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(truncate_chars(&entry.content, 180))
                                .color(p.fg_muted)
                                .size(11.4),
                        );
                        ui.add_space(6.0);
                    }
                }
            });
        });
    }
}
