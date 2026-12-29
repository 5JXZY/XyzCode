//! Context Bank View (「上下文银行 · 跨会话复用资产 & 抽丝剥茧提纯工坊」).
//! Dedicated modular view matching the Amber Atelier warm design system.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_accent, btn_ghost, btn_primary, btn_secondary, collapsible_section,
    hairline_divider, kpi_tile, page_header, pill_badge, set_collapsible_sections_open,
    studio_multiline_input, studio_text_input, truncate_chars, Tone,
};
use eframe::egui::{self, Align, RichText};
use focusdeck_core::context_bank::{
    builtin_domain_packs, compose_context_bundle, distill_context_l0, extract_template_vars,
    render_template_vars, BankCategory,
};

impl FocusDeckApp {
    pub(super) fn render_bank_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let stats = self.orch.bank_stats();
        let habits = self.orch.list_habit_candidates();

        let bank_sections: &[&str] = &["xyz_bank_workshop", "xyz_bank_packs", "xyz_bank_assets"];
        let header_title = if self.bank_show_lenses {
            "思维法与复利手册"
        } else if self.bank_show_epistemic {
            "长期记忆大脑"
        } else {
            "上下文银行"
        };
        let header_sub = if self.bank_show_lenses {
            "9 大经典认知与排查原理（3 阶段折叠）· 个人跨模型复利手册 · 对话中 L0 零成本智能提醒".to_string()
        } else if self.bank_show_epistemic {
            "5 层记忆单元 · 4 路召回 X 光透视 · 0-LLM 活体知识页 · .xyzbrain 无密便携导出".to_string()
        } else {
            format!(
                "{} 条资产 · 累计复用 {} 次 · 约节省 {} Token · 支持 #快捷词 与 {{{{变量}}}} 插槽",
                stats.total_entries, stats.total_uses, stats.estimated_tokens_saved
            )
        };

        page_header(
            ui,
            p,
            header_title,
            &header_sub,
            |ui| {
                if !self.bank_show_lenses && !self.bank_show_epistemic {
                    if btn_ghost(ui, p, "全部收起").clicked() {
                        set_collapsible_sections_open(ui.ctx(), bank_sections, false);
                    }
                    if btn_ghost(ui, p, "全部展开").clicked() {
                        set_collapsible_sections_open(ui.ctx(), bank_sections, true);
                    }
                    if btn_secondary(ui, p, "导出 JSON")
                        .on_hover_text("选择路径导出上下文银行供团队共享")
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("xyzcode-context-bank.json")
                            .add_filter("JSON", &["json"])
                            .save_file()
                        {
                            match self.orch.export_bank_json(Some(&path)) {
                                Ok(saved) => self.set_toast(format!("已导出上下文银行: {}", saved.display())),
                                Err(e) => self.set_toast(format!("导出失败: {}", e)),
                            }
                        }
                    }
                    if btn_ghost(ui, p, "导入 JSON").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                        {
                            match self.orch.import_bank_json(Some(&path)) {
                                Ok(n) => self.set_toast(format!("已导入 {} 条上下文银行资产", n)),
                                Err(e) => self.set_toast(format!("导入失败: {}", e)),
                            }
                        }
                    }
                }
            },
        );

        egui::ScrollArea::vertical().id_salt("amber_bank_scroll").show(ui, |ui| {
            if self.bank_show_lenses {
                self.render_cognitive_lenses_panel(ui, p);
                return;
            }
            if self.bank_show_epistemic {
                self.render_epistemic_brain_panel(ui, p);
                return;
            }
            // Top 4 Bank ROI KPIs
            ui.columns(4, |cols| {
                kpi_tile(
                    &mut cols[0],
                    p,
                    "沉淀资产数",
                    &format!("置顶 {} 条", stats.pinned_count),
                    &stats.total_entries.to_string(),
                    "跨会话随时 #快捷词 支取",
                    (stats.total_entries as f32 / 20.0).min(1.0),
                    Tone::Brand,
                );
                kpi_tile(
                    &mut cols[1],
                    p,
                    "累计复用次数",
                    &format!("本仓专属 {}", stats.repo_scoped_count),
                    &stats.total_uses.to_string(),
                    "告别反复手打高频提示词",
                    (stats.total_uses as f32 / 30.0).min(1.0),
                    Tone::Success,
                );
                kpi_tile(
                    &mut cols[2],
                    p,
                    "预计节省 Token",
                    "L0 抽丝剥茧",
                    &format!("~{}", stats.estimated_tokens_saved),
                    "零 Token 规则提纯叠加复用收益",
                    if stats.estimated_tokens_saved > 0 { 0.85 } else { 0.12 },
                    Tone::Purple,
                );
                kpi_tile(
                    &mut cols[3],
                    p,
                    "待收编习惯句式",
                    "≥3 次自动捕获",
                    &habits.len().to_string(),
                    if habits.is_empty() { "当前无重复积压" } else { "下方可一键收入银行" },
                    (habits.len() as f32 / 5.0).min(1.0),
                    if habits.is_empty() { Tone::Neutral } else { Tone::Orange },
                );
            });
            ui.add_space(10.0);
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

            // 2. Deposit & L0 "抽丝剥茧" Surgical Distill Workshop (Collapsible — folded unless editing!)
            let workshop_title = if self.bank_editing_id.is_some() {
                "编辑上下文资产"
            } else {
                "一、新建与抽丝剥茧提纯工坊"
            };
            let workshop_open = self.bank_editing_id.is_some();
            collapsible_section(ui, p, bank_sections[0], workshop_title, "L0 零 Token 提纯", Tone::Brand, workshop_open, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("粘贴常用调试指令或抽取主会话精华，一键提纯入库").color(p.fg_muted).size(11.4));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if self.bank_editing_id.is_some() && btn_ghost(ui, p, "取消编辑").clicked() {
                            self.bank_editing_id = None;
                            self.bank_shortcut.clear();
                            self.bank_title.clear();
                            self.bank_content.clear();
                            self.bank_distill_preview = None;
                        }
                        if btn_accent(ui, p, "从主会话提取提纯")
                            .on_hover_text("直接抓取主会话最近 6 轮精华并运行 0-Token 抽丝剥茧，一键预填到工坊")
                            .clicked()
                        {
                            let rpt = self.orch.extract_recent_session_for_bank();
                            if rpt.distilled_text.trim().is_empty() {
                                self.set_toast("主会话暂无可提纯的新对话内容");
                            } else {
                                self.bank_content = rpt.distilled_text.clone();
                                if self.bank_title.trim().is_empty() {
                                    self.bank_title = "主会话精华沉淀".into();
                                }
                                let msg = format!(
                                    "已从主会话抽丝剥茧：{} → {} 字符（省 {}%，约省 {} Token）",
                                    rpt.original_chars, rpt.distilled_chars, rpt.saved_pct, rpt.estimated_tokens_saved
                                );
                                self.bank_distill_preview = Some(msg.clone());
                                self.set_toast(msg);
                            }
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

                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("快捷触发码 (#shortcut)").color(p.fg_muted).size(11.2));
                    studio_text_input(&mut cols[0], p, &mut self.bank_shortcut, "如 min-diff / dbg-auth", false, f32::INFINITY);

                    cols[1].label(RichText::new("资产标题").color(p.fg_muted).size(11.2));
                    studio_text_input(&mut cols[1], p, &mut self.bank_title, "简短好记的名称", false, f32::INFINITY);
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("资产类别:").color(p.fg_muted).size(11.2));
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
                            let eid = self.bank_editing_id.clone();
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
                                    self.bank_editing_id = None;
                                    self.bank_shortcut.clear();
                                    self.bank_title.clear();
                                    self.bank_content.clear();
                                    self.bank_distill_preview = None;
                                    self.set_toast(format!("已存入上下文银行：#{}（对话框打 # 即可秒调）", e.shortcut));
                                }
                                Err(e) => self.set_toast(format!("保存失败: {}", e)),
                            }
                        }
                        if self.bank_editing_id.is_some() && btn_ghost(ui, p, "取消编辑").clicked() {
                            self.bank_editing_id = None;
                            self.bank_shortcut.clear();
                            self.bank_title.clear();
                            self.bank_content.clear();
                            self.bank_distill_preview = None;
                        }
                    });
                });
            });

            ui.add_space(10.0);

            // 2.5 Built-in 4 Domain Asset Packs + 0-Token Duplicate Detection Banner (Collapsible)
            let dup_pairs = self.orch.find_bank_duplicates();
            let pack_badge = if dup_pairs.is_empty() {
                "4 套行业包".into()
            } else {
                format!("4 套包 · {} 组相似可合并", dup_pairs.len())
            };
            collapsible_section(
                ui,
                p,
                bank_sections[1],
                "二、精选行业资产包与去重体检",
                &pack_badge,
                if dup_pairs.is_empty() { Tone::Neutral } else { Tone::Warning },
                !dup_pairs.is_empty(),
                |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("自动跳过已有触发词，零门槛开箱复用").color(p.fg_subtle).size(11.2));
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for pack in builtin_domain_packs() {
                        if btn_secondary(ui, p, &format!("+ {} ({}条)", pack.name, pack.entries.len()))
                            .on_hover_text(pack.tagline)
                            .clicked()
                        {
                            match self.orch.install_bank_domain_pack(pack.id) {
                                Ok(0) => self.set_toast(format!("「{}」中的资产已全部在库中", pack.name)),
                                Ok(n) => self.set_toast(format!("已一键导入「{}」{} 条高频资产", pack.name, n)),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });

                if !dup_pairs.is_empty() {
                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    let first = &dup_pairs[0];
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, p, &format!("0-Token 去重体检 · {} 组相似", dup_pairs.len()), Tone::Warning);
                        ui.label(
                            RichText::new(format!(
                                "#{} 与 #{} 相似度 {}%",
                                first.keep_shortcut, first.drop_shortcut, first.similarity_pct
                            ))
                            .color(p.fg_muted)
                            .size(11.4),
                        );
                        if btn_accent(ui, p, "一键合并保留高复用").clicked() {
                            match self.orch.merge_duplicate_bank_entries(&first.keep_id, &first.drop_id) {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                }
            });

            ui.add_space(10.0);

            // 3. Search + Category Filter + Multi-Select Bundle Bar + Reusable Asset Cards (Open by default)
            collapsible_section(
                ui,
                p,
                bank_sections[2],
                "三、可复用资产清单（支持 #快捷词 与多选套餐）",
                &format!("{} 条", stats.total_entries),
                Tone::Success,
                true,
                |ui| {
                ui.horizontal_wrapped(|ui| {
                    studio_text_input(ui, p, &mut self.bank_search, "检索 #触发码 / 标题 / 调试内容...", false, 230.0);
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

                let all_entries = self.orch.list_bank_entries();
                self.bank_selected_bundle.retain(|id| all_entries.iter().any(|e| &e.id == id));
                if !self.bank_selected_bundle.is_empty() {
                    let (_, est_tok) = compose_context_bundle(&all_entries, &self.bank_selected_bundle);
                    ui.add_space(6.0);
                    accent_card(ui, p, Tone::Brand, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(
                                ui,
                                p,
                                &format!("组合套餐 · 已选 {} 项 (~{} tok)", self.bank_selected_bundle.len(), est_tok),
                                Tone::Brand,
                            );
                            if btn_accent(ui, p, "组合注入对话").clicked() {
                                let ids = std::mem::take(&mut self.bank_selected_bundle);
                                let (bundle_txt, _) = self.orch.compose_bank_bundle(&ids);
                                let rendered = render_template_vars(&bundle_txt, &self.bank_var_values);
                                if !self.chat_input.trim().is_empty() {
                                    self.chat_input.push_str("\n\n");
                                }
                                self.chat_input.push_str(&rendered);
                                self.tab = MainTab::Chat;
                                self.set_toast(format!("已组合注入 {} 条上下文资产到主对话", ids.len()));
                            }
                            if btn_secondary(ui, p, "另存为套餐").clicked() {
                                let ids = self.bank_selected_bundle.clone();
                                let (bundle_txt, _) = compose_context_bundle(&all_entries, &ids);
                                let title = format!("组合套餐 ({}项)", ids.len());
                                match self.orch.save_bank_entry(
                                    None,
                                    "combo",
                                    &title,
                                    BankCategory::SessionPattern,
                                    &bundle_txt,
                                    false,
                                    vec!["combo".into()],
                                    false,
                                    bundle_txt.chars().count(),
                                ) {
                                    Ok(e) => {
                                        self.bank_selected_bundle.clear();
                                        self.set_toast(format!("已另存组合套餐 #{}", e.shortcut));
                                    }
                                    Err(e) => self.set_toast(format!("保存套餐失败: {}", e)),
                                }
                            }
                            if btn_ghost(ui, p, "清空勾选").clicked() {
                                self.bank_selected_bundle.clear();
                            }
                        });
                    });
                }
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
                        let mut in_bundle = self.bank_selected_bundle.iter().any(|x| x == &entry.id);
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut in_bundle, "").on_hover_text("勾选加入多条目组合套餐").changed() {
                                if in_bundle {
                                    self.bank_selected_bundle.push(entry.id.clone());
                                } else {
                                    self.bank_selected_bundle.retain(|x| x != &entry.id);
                                }
                            }
                            ui.label(RichText::new(format!("#{}", entry.shortcut)).monospace().color(p.accent_fg).strong().size(11.8));
                            ui.label(RichText::new(&entry.title).color(p.fg).strong().size(12.8));
                            let scope = if entry.scope_workspace.is_some() { "本仓" } else { "全局" };
                            ui.label(
                                RichText::new(format!("· {} · {} · 用过 {} 次", entry.category.label(), scope, entry.use_count))
                                    .color(p.fg_subtle)
                                    .size(10.8),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "删除").clicked() {
                                    let _ = self.orch.delete_bank_entry(&entry.id);
                                    if self.bank_editing_id.as_deref() == Some(entry.id.as_str()) {
                                        self.bank_editing_id = None;
                                        self.bank_shortcut.clear();
                                        self.bank_title.clear();
                                        self.bank_content.clear();
                                        self.bank_distill_preview = None;
                                    }
                                    if self.bank_rev_open_id.as_deref() == Some(entry.id.as_str()) {
                                        self.bank_rev_open_id = None;
                                    }
                                    self.bank_selected_bundle.retain(|x| x != &entry.id);
                                    self.set_toast(format!("已删除 #{}", entry.shortcut));
                                }
                                if btn_ghost(ui, p, if entry.pinned { "★" } else { "☆" })
                                    .on_hover_text("置顶 / 取消置顶")
                                    .clicked()
                                {
                                    let _ = self.orch.toggle_bank_pin(&entry.id);
                                }
                                if !entry.revisions.is_empty() {
                                    let rev_open = self.bank_rev_open_id.as_deref() == Some(entry.id.as_str());
                                    if btn_ghost(ui, p, &format!("历史({})", entry.revisions.len()))
                                        .on_hover_text("查看与一键回滚历史版本快照")
                                        .clicked()
                                    {
                                        self.bank_rev_open_id = if rev_open { None } else { Some(entry.id.clone()) };
                                    }
                                }
                                if btn_ghost(ui, p, "编辑").clicked() {
                                    self.bank_editing_id = Some(entry.id.clone());
                                    self.bank_shortcut = entry.shortcut.clone();
                                    self.bank_title = entry.title.clone();
                                    self.bank_category = entry.category;
                                    self.bank_content = entry.content.clone();
                                    self.bank_scope_repo = entry.scope_workspace.is_some();
                                    self.bank_pinned = entry.pinned;
                                    set_collapsible_sections_open(ui.ctx(), &[bank_sections[0]], true);
                                    self.set_toast(format!("已载入 #{} 到上方提纯工坊进行编辑", entry.shortcut));
                                }
                                if btn_ghost(ui, p, "派单")
                                    .on_hover_text("带入后台任务派单弹窗 (Ctrl+K)")
                                    .clicked()
                                {
                                    if let Some(w) = self.orch.withdraw_bank_entry(&entry.id) {
                                        if !self.d_prompt.trim().is_empty() {
                                            self.d_prompt.push_str("\n\n");
                                        }
                                        self.d_prompt.push_str(&w.content);
                                        self.show_dispatch_modal = true;
                                        self.set_toast(format!("已注入派单说明：#{}", w.shortcut));
                                    }
                                }
                                if btn_ghost(ui, p, "复制")
                                    .on_hover_text("复制渲染后的文本到剪贴板")
                                    .clicked()
                                {
                                    let rendered = render_template_vars(&entry.content, &self.bank_var_values);
                                    ui.ctx().copy_text(rendered);
                                    self.set_toast(format!("已复制 #{} 内容到剪贴板", entry.shortcut));
                                }
                                if btn_ghost(ui, p, "使用")
                                    .on_hover_text("填充模板变量后插入主对话输入框并跳转")
                                    .clicked()
                                {
                                    if let Some(w) = self.orch.withdraw_bank_entry(&entry.id) {
                                        let rendered = render_template_vars(&w.content, &self.bank_var_values);
                                        if !self.chat_input.trim().is_empty() {
                                            self.chat_input.push('\n');
                                        }
                                        self.chat_input.push_str(&rendered);
                                        self.tab = MainTab::Chat;
                                        self.set_toast(format!("已插入对话栏：#{}", w.shortcut));
                                    }
                                }
                            });
                        });
                        // Dynamic `{{var}}` Template Slot Inline Inputs (only shown when entry uses `{{...}}`!)
                        let tpl_vars = extract_template_vars(&entry.content);
                        if !tpl_vars.is_empty() {
                            ui.add_space(3.0);
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(ui, p, "模板变量", Tone::Brand);
                                for v in &tpl_vars {
                                    let slot = self.bank_var_values.entry(v.clone()).or_default();
                                    studio_text_input(ui, p, slot, &format!("{{{{{}}}}}", v), false, 118.0);
                                }
                            });
                        }
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(truncate_chars(&entry.content, 180))
                                .color(p.fg_muted)
                                .size(11.4),
                        );
                        // v2.3: Expandable Historical Revision Snapshots with 1-Click Rollback
                        if self.bank_rev_open_id.as_deref() == Some(entry.id.as_str()) && !entry.revisions.is_empty() {
                            ui.add_space(4.0);
                            accent_card(ui, p, Tone::Neutral, |ui| {
                                ui.label(RichText::new("历史版本快照（最近 5 版 · 一键回滚）").color(p.fg).strong().size(11.0));
                                for (r_idx, rev) in entry.revisions.iter().enumerate() {
                                    ui.add_space(3.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&rev.saved_at).monospace().color(p.fg_subtle).size(10.2));
                                        ui.label(RichText::new(format!("· {} · {}", rev.note, truncate_chars(&rev.content, 48))).color(p.fg_muted).size(10.6));
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            if btn_ghost(ui, p, "回滚到此版").clicked() {
                                                match self.orch.restore_bank_entry_revision(&entry.id, r_idx) {
                                                    Ok(e) => {
                                                        self.bank_rev_open_id = None;
                                                        self.set_toast(format!("已将 #{} 回滚至 {} 快照", e.shortcut, rev.saved_at));
                                                    }
                                                    Err(e) => self.set_toast(e),
                                                }
                                            }
                                        });
                                    });
                                }
                            });
                        }
                        ui.add_space(6.0);
                    }
                }
            });
            ui.add_space(24.0);
        });
    }
}
