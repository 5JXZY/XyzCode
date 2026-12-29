//! XyzCode v3.1 Bank 3.0 — Epistemic Brain 4-Zone Workspace:
//! - KPI Summary (5-Layer Units / Observations / Canonical Entities / Dead-End Intercepts)
//! - Action Toolbar (Git Archeology / Read-Only MD Mirror / Knowledge Bank Toggle / `.xyzbrain` Export-Import / MCP Connect)
//! - Zone A: Retain Input + 45-Rule Memory Defense Dry-Run Preview
//! - Zone B: Hard Directives (Highest Priority Non-Overridable Rules)
//! - Zone C: 0-LLM Living Wiki Pages (Profession-Tailored + Hard Token Budget + Refresh)
//! - Zone D: Evidence-Backed Observations (`proof_count`) & Entity Alias Merge

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_accent, btn_ghost, btn_primary, btn_secondary, hairline_divider, kpi_tile,
    pill_badge, studio_multiline_input, studio_text_input, surface_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, RichText, Vec2};
use focusdeck_core::epistemic_memory::MemoryFactType;
use focusdeck_core::living_pages::EMPTY_PAGE_NOTICE;
use focusdeck_core::local_gateway::DEFAULT_GATEWAY_PORT;
use std::sync::atomic::Ordering;

const FACT_TYPES: [MemoryFactType; 5] = [
    MemoryFactType::World,
    MemoryFactType::Experience,
    MemoryFactType::Constraint,
    MemoryFactType::DeadEnd,
    MemoryFactType::Procedural,
];

impl FocusDeckApp {
    pub(super) fn render_epistemic_brain_panel(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let meta = self.orch.ensure_active_memory_bank();
        let units = self.orch.store.list_memory_units(&meta.bank_id, 200);
        let observations = self.orch.store.list_observations(&meta.bank_id);
        let entities = self.orch.store.list_entities(&meta.bank_id);
        let directives = self.orch.store.list_directives(&meta.bank_id);
        let pages = self.orch.store.list_living_pages(&meta.bank_id);
        let dead_intercepts = self.orch.total_dead_end_intercepts.load(Ordering::Relaxed);

        // Top 4 Epistemic Brain KPIs
        ui.columns(4, |cols| {
            kpi_tile(
                &mut cols[0],
                p,
                "5 层记忆单元",
                if meta.read_only { "只读标准库" } else { "活体读写库" },
                &units.len().to_string(),
                "客观/经验/硬约束/墓碑/肌肉操作",
                (units.len() as f32 / 30.0).min(1.0),
                Tone::Brand,
            );
            kpi_tile(
                &mut cols[1],
                p,
                "证据化观察",
                &format!("硬指令 {} 条", directives.iter().filter(|d| d.enabled).count()),
                &observations.len().to_string(),
                "只精炼不静默覆盖 · 附原文证据",
                (observations.len() as f32 / 15.0).min(1.0),
                Tone::Success,
            );
            kpi_tile(
                &mut cols[2],
                p,
                "规范实体图谱",
                "中英原字保留",
                &entities.len().to_string(),
                "2跳扩散激活 · 支持别名一键归并",
                (entities.len() as f32 / 20.0).min(1.0),
                Tone::Purple,
            );
            kpi_tile(
                &mut cols[3],
                p,
                "提前拦截雷区",
                &format!("活体页 {} 张", pages.len()),
                &dead_intercepts.to_string(),
                "Turn 1 零延迟防返工战功",
                if dead_intercepts > 0 { 0.85 } else { 0.12 },
                if dead_intercepts > 0 { Tone::Orange } else { Tone::Neutral },
            );
        });
        ui.add_space(10.0);

        // Action Toolbar + Bank Disposition Pill
        surface_card(ui, p, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                pill_badge(
                    ui,
                    p,
                    &format!("◆ {}", meta.name),
                    if meta.read_only { Tone::Purple } else { Tone::Brand },
                );
                pill_badge(
                    ui,
                    p,
                    &format!(
                        "怀疑{}/5 · 字面{}/5 · 共情{}/5",
                        meta.disposition.skepticism,
                        meta.disposition.literalism,
                        meta.disposition.empathy
                    ),
                    Tone::Neutral,
                );
                if btn_primary(ui, p, "Git 历史考古")
                    .on_hover_text("0-Token 扫描最近 100 条 Git 提交，自动提炼隐性工程约定与踩坑记录")
                    .clicked()
                {
                    let n = self.orch.epistemic_run_git_archeology(Some(&meta.bank_id));
                    self.set_toast(if n > 0 {
                        format!("Git 历史考古完成：新增沉淀 {} 条约定与踩坑记录，活体知识页已刷新！", n)
                    } else {
                        "Git 历史考古完成：当前最新提交均已收录，无新增条目".into()
                    });
                }
                if btn_secondary(ui, p, "同步只读 MD 镜像")
                    .on_hover_text("将活体页原子镜像到 .xyzcode/memory-pages/ 供 Obsidian / IDE 查阅")
                    .clicked()
                {
                    match self.orch.epistemic_sync_mirror(Some(&meta.bank_id), None, true) {
                        Ok(rep) => self.set_toast(format!(
                            "已同步 {} 张只读活体页至 {}（写入 {} / 纠偏漂移 {}）",
                            rep.total_pages, rep.dir, rep.written, rep.reverted_drift
                        )),
                        Err(e) => self.set_toast(format!("同步失败: {}", e)),
                    }
                }
                let ro_lbl = if meta.read_only { "解除只读标准库" } else { "设为只读标准库" };
                if btn_secondary(ui, p, ro_lbl)
                    .on_hover_text("只读标准知识库禁止 Agent 改写污染，适合存放法规/架构规范/临床手册")
                    .clicked()
                {
                    let next = !meta.read_only;
                    if self.orch.store.set_memory_bank_read_only(&meta.bank_id, next).is_ok() {
                        self.set_toast(if next {
                            "已锁定为只读标准知识库（MCP 写工具已自动隐藏）"
                        } else {
                            "已恢复为活体读写记忆库"
                        });
                    }
                }
                if btn_secondary(ui, p, "导出 .xyzbrain")
                    .on_hover_text("导出无 API Key、经 45 条脱敏防线洗净的便携大脑包")
                    .clicked()
                {
                    if let Ok(bundle) = self.orch.export_active_xyzbrain(Some(&meta.bank_id)) {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("my-expert.xyzbrain.json")
                            .add_filter("XyzBrain", &["json", "xyzbrain"])
                            .save_file()
                        {
                            if let Ok(raw) = serde_json::to_string_pretty(&bundle) {
                                if std::fs::write(&path, raw).is_ok() {
                                    self.set_toast(format!("已导出无凭证便携大脑：{}", path.display()));
                                }
                            }
                        }
                    }
                }
                if btn_ghost(ui, p, "导入 .xyzbrain").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("XyzBrain", &["json", "xyzbrain"])
                        .pick_file()
                    {
                        match std::fs::read_to_string(&path)
                            .map_err(|e| anyhow::anyhow!(e))
                            .and_then(|raw| self.orch.import_xyzbrain_json(&raw, Some(&meta.bank_id)))
                        {
                            Ok(m) => self.set_toast(format!("已导入便携大脑「{}」至当前库！", m.name)),
                            Err(e) => self.set_toast(format!("导入失败: {}", e)),
                        }
                    }
                }
                if btn_ghost(ui, p, "接入外部 Agent (MCP)")
                    .on_hover_text("生成标准 MCP 客户端零 Docker 接入命令")
                    .clicked()
                {
                    if self.ep_mcp_snippet.is_some() {
                        self.ep_mcp_snippet = None;
                    } else {
                        self.ep_mcp_snippet = Some(format!(
                            "{}\n\n{}",
                            self.orch.generate_mcp_connect_snippet("claude-code", DEFAULT_GATEWAY_PORT),
                            self.orch.generate_mcp_connect_snippet("cursor", DEFAULT_GATEWAY_PORT)
                        ));
                    }
                }
            });

            if let Some(ref snip) = self.ep_mcp_snippet.clone() {
                ui.add_space(6.0);
                accent_card(ui, p, Tone::Brand, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("纯 Rust 零 Docker 本地 MCP 记忆脑接入命令（先在「安全网关」开启本地网关）")
                                .color(p.fg)
                                .strong()
                                .size(11.4),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "复制").clicked() {
                                ui.ctx().copy_text(snip.clone());
                                self.set_toast("已复制 MCP 接入命令！");
                            }
                        });
                    });
                    ui.add_space(3.0);
                    ui.label(RichText::new(snip).monospace().color(p.fg_muted).size(10.8));
                });
            }
        });
        ui.add_space(10.0);

        // Zone A & Zone B side by side: Retain + Dry-Run Preview | Hard Directives
        ui.columns(2, |cols| {
            // Left: Retain & Dry-Run Preview
            surface_card(&mut cols[0], p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✦ 写入长期记忆 · 45 条防线护航").color(p.fg).strong().size(12.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        pill_badge(ui, p, "Luhn+Secret防线", Tone::Success);
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    for (idx, ft) in FACT_TYPES.iter().enumerate() {
                        let active = self.ep_retain_type_idx == idx;
                        let clicked = if active {
                            btn_accent(ui, p, ft.zh_label()).clicked()
                        } else {
                            btn_ghost(ui, p, ft.zh_label()).clicked()
                        };
                        if clicked {
                            self.ep_retain_type_idx = idx;
                        }
                    }
                });
                ui.add_space(6.0);
                studio_multiline_input(
                    ui,
                    p,
                    &mut self.ep_retain_input,
                    "输入一条项目约定、踩坑墓碑、案情事实或本机肌肉操作经验（支持干跑预览脱敏与实体抽取）...",
                    3,
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if btn_secondary(ui, p, "干跑预览 (Dry-Run)").clicked() {
                        if !self.ep_retain_input.trim().is_empty() {
                            self.ep_dry_run_preview =
                                Some(self.orch.epistemic_dry_run(Some(&meta.bank_id), &self.ep_retain_input));
                        }
                    }
                    if btn_primary(ui, p, "✓ 写入活体大脑").clicked() {
                        let txt = self.ep_retain_input.trim().to_string();
                        if !txt.is_empty() {
                            let ft = FACT_TYPES[self.ep_retain_type_idx.min(FACT_TYPES.len() - 1)];
                            match self.orch.epistemic_retain(
                                Some(&meta.bank_id),
                                ft,
                                &txt,
                                "ui_manual",
                                vec!["scope:main".into(), "source:ui".into()],
                                None,
                                None,
                                None,
                            ) {
                                Ok((Some(u), def, _)) => {
                                    self.ep_retain_input.clear();
                                    self.ep_dry_run_preview = None;
                                    self.set_toast(format!(
                                        "已写入 [{}] {}（防线脱敏 {} 处）",
                                        u.fact_type.zh_label(),
                                        u.id,
                                        def.hit_count
                                    ));
                                }
                                Ok((None, def, _)) => {
                                    self.set_toast(format!(
                                        "未入库：被 0-Token Triage 过滤或防线拦截（命中 {} 处）",
                                        def.hit_count
                                    ));
                                }
                                Err(e) => self.set_toast(format!("写入失败: {}", e)),
                            }
                        }
                    }
                });
                if let Some(ref pre) = self.ep_dry_run_preview {
                    ui.add_space(6.0);
                    accent_card(ui, p, if pre.defense_hits > 0 { Tone::Orange } else { Tone::Success }, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "干跑预览：防线命中 {} 处 {:?} · 识别实体 {} 个 · 将刷新 {} 张活体页",
                                pre.defense_hits,
                                pre.defense_matched_types,
                                pre.extracted_entities.len(),
                                pre.affected_pages.len()
                            ))
                            .color(p.fg)
                            .strong()
                            .size(11.2),
                        );
                        if !pre.extracted_entities.is_empty() {
                            let ents = pre
                                .extracted_entities
                                .iter()
                                .map(|(n, l)| format!("{}({})", n, l))
                                .collect::<Vec<_>>()
                                .join(" · ");
                            ui.label(RichText::new(format!("实体: {}", ents)).color(p.fg_muted).size(10.8));
                        }
                        ui.label(
                            RichText::new(format!("脱敏后预览: {}", truncate_chars(&pre.sample_sanitized_preview, 110)))
                                .color(p.fg_subtle)
                                .size(10.6),
                        );
                    });
                }
            });

            // Right: Hard Directives (2-row unclipped form + wrapped list)
            surface_card(&mut cols[1], p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("★ 硬指令 Directives（永不被压缩冲掉）").color(p.fg).strong().size(12.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        pill_badge(ui, p, &format!("{} 条", directives.len()), Tone::Warning);
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let input_w = (ui.available_width() - 74.0).max(120.0);
                    studio_text_input(ui, p, &mut self.ep_directive_title, "指令标题（如：SQL 铁律）", false, input_w);
                    if btn_primary(ui, p, "+ 添加").clicked() {
                        if !self.ep_directive_rule.trim().is_empty() {
                            let t = if self.ep_directive_title.trim().is_empty() {
                                "核心铁律"
                            } else {
                                self.ep_directive_title.trim()
                            };
                            if self
                                .orch
                                .add_bank_directive(Some(&meta.bank_id), t, &self.ep_directive_rule, 9)
                                .is_ok()
                            {
                                self.ep_directive_title.clear();
                                self.ep_directive_rule.clear();
                                self.set_toast("已添加最高优先级硬指令！");
                            }
                        }
                    }
                });
                ui.add_space(5.0);
                studio_text_input(ui, p, &mut self.ep_directive_rule, "不可违背的具体规则内容...", false, f32::INFINITY);
                ui.add_space(8.0);
                if directives.is_empty() {
                    ui.label(
                        RichText::new("暂无硬指令。添加后每轮对话与外部 MCP 反思均强制注入，绝不被长上下文稀释。")
                            .color(p.fg_subtle)
                            .size(11.2),
                    );
                } else {
                    for d in directives.iter().take(6) {
                        ui.horizontal(|ui| {
                            pill_badge(ui, p, &format!("P{}", d.priority), Tone::Warning);
                            ui.label(RichText::new(&d.title).color(p.fg).strong().size(11.4));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").clicked() {
                                    let _ = self.orch.store.delete_directive(&d.id);
                                }
                            });
                        });
                        ui.label(RichText::new(&d.rule).color(p.fg_muted).size(11.0));
                        ui.add_space(4.0);
                    }
                }
            });
        });
        ui.add_space(10.0);

        // Zone C: 0-LLM Living Wiki Pages (naturally matches KPI tiles & Action Toolbar width!)
        surface_card(ui, p, |ui| {
            ui.label(RichText::new("◈ 常驻活体知识页 (Living Pages · 0-LLM 直读)").color(p.fg).strong().size(12.8));
            ui.add_space(6.0);
            if !pages.is_empty() {
                let valid_sel = self
                    .ep_selected_page_slug
                    .as_deref()
                    .map(|slug| pages.iter().any(|pg| pg.slug == slug))
                    .unwrap_or(false);
                if !valid_sel {
                    self.ep_selected_page_slug = Some(pages[0].slug.clone());
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    for pg in &pages {
                        let sel = self.ep_selected_page_slug.as_deref() == Some(pg.slug.as_str());
                        let lbl = format!("{}.md · v{}", pg.slug, pg.version);
                        let clicked = if sel {
                            btn_accent(ui, p, &lbl).on_hover_text(&pg.title).clicked()
                        } else {
                            btn_secondary(ui, p, &lbl).on_hover_text(&pg.title).clicked()
                        };
                        if clicked {
                            self.ep_selected_page_slug = Some(pg.slug.clone());
                        }
                    }
                    if btn_ghost(ui, p, "↻ 刷新活体页").clicked() {
                        match self.orch.store.refresh_living_pages(&meta.bank_id, "手动触发刷新") {
                            Ok(n) => self.set_toast(format!("已更新 {} 张活体知识页（硬 Token 预算护栏生效）", n)),
                            Err(e) => self.set_toast(format!("刷新失败: {}", e)),
                        }
                    }
                });
                ui.add_space(6.0);
                if let Some(cur) = pages
                    .iter()
                    .find(|pg| self.ep_selected_page_slug.as_deref() == Some(pg.slug.as_str()))
                {
                    accent_card(ui, p, Tone::Neutral, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, p, &format!("type:{}", cur.page_type), Tone::Brand);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "预算上限 {} tok · 接地引用 {} 条 · {}",
                                        cur.max_tokens,
                                        cur.based_on.len(),
                                        cur.source_query
                                    ))
                                    .color(p.fg_subtle)
                                    .size(10.8),
                                )
                                .wrap(),
                            );
                        });
                        ui.add_space(4.0);
                        let body = if cur.content.trim().is_empty() {
                            EMPTY_PAGE_NOTICE
                        } else {
                            cur.content.as_str()
                        };
                        ui.add(egui::Label::new(RichText::new(body).color(p.fg).size(11.6)).wrap());
                    });
                }
            }
        });
        ui.add_space(10.0);

        // Zone D: Observations Evidence & Entity Alias Merge
        ui.columns(2, |cols| {
            surface_card(&mut cols[0], p, |ui| {
                ui.label(RichText::new("● 证据化观察 (Observations · 附佐证计数)").color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                if observations.is_empty() {
                    ui.label(RichText::new("随着对话与考古推进，重复佐证的认知会自动沉淀到这里。").color(p.fg_subtle).size(11.2));
                } else {
                    for obs in observations.iter().take(6) {
                        ui.horizontal(|ui| {
                            pill_badge(ui, p, &format!("×{}", obs.proof_count), Tone::Success);
                            pill_badge(ui, p, &format!("{:.0}%", obs.confidence * 100.0), Tone::Neutral);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(truncate_chars(&obs.claim, 48))
                                        .color(p.fg)
                                        .size(11.4),
                                )
                                .truncate(),
                            );
                        });
                        ui.add_space(3.0);
                    }
                }
            });

            surface_card(&mut cols[1], p, |ui| {
                ui.label(RichText::new("◎ 规范实体与别名一键合并 (Anti-Fragmentation)").color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                if entities.is_empty() {
                    ui.label(
                        RichText::new(format!("受控实体词表：{}", meta.entity_labels.join(" · ")))
                            .color(p.fg_subtle)
                            .size(11.2),
                    );
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                        for e in entities.iter().take(12) {
                            let tag = format!("{} [{}·×{}]", e.canonical_name, e.label, e.mention_count);
                            let picked_src = self.ep_merge_src_id == e.id;
                            let clicked = if picked_src {
                                btn_accent(ui, p, &tag).clicked()
                            } else {
                                btn_secondary(ui, p, &tag).clicked()
                            };
                            if clicked {
                                if self.ep_merge_src_id.is_empty() {
                                    self.ep_merge_src_id = e.id.clone();
                                    self.set_toast(format!("已选中源实体「{}」，再点另一个目标实体即可合并别名", e.canonical_name));
                                } else if self.ep_merge_src_id == e.id {
                                    self.ep_merge_src_id.clear();
                                } else {
                                    let src = std::mem::take(&mut self.ep_merge_src_id);
                                    if self.orch.store.merge_entities(&meta.bank_id, &src, &e.id).is_ok() {
                                        self.set_toast(format!("已合并碎片实体并归入规范实体「{}」", e.canonical_name));
                                    }
                                }
                            }
                        }
                    });
                }
            });
        });
        ui.add_space(6.0);
        hairline_divider(ui, p);
    }
}
