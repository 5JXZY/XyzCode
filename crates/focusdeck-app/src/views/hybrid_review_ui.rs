//! XyzCode v3.2 Right-Pane Hybrid Precision Review & Behavior Impact Console:
//! - 4-Tier Affinity Review Groups + Pre-Run Honest Token Floor Estimate
//! - Cross-Run 4-Quadrant Rework Strip (`Resolved / Persisting / New / NotReviewed`)
//! - `Scenario | Before | After` Behavior Impact Brief + 3-Bucket Maintainer Decisions
//! - Protected-Subject Veto Line-Anchored Findings with Fuzzy-Align LCS Suggested Patch,
//!   1-Click Fix Dispatch, and 1-Click Epistemic Memory False-Positive Suppression!

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    accent_card, btn_ghost, btn_primary, btn_secondary, hairline_divider, pill_badge,
    surface_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::hybrid_review::{
    compute_suggested_patch_diff, format_human_tokens, DecisionBucket, FindingSeverity,
    SuggestDiffLineKind,
};

impl FocusDeckApp {
    pub(super) fn render_hybrid_review_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        pane_w: f32,
    ) {
        if self.latest_review_snap.is_none() {
            self.latest_review_snap = self.orch.latest_review_session();
        }
        let cmp_opt = self.orch.compare_latest_two_reviews();
        let content_w = (pane_w - 52.0).max(200.0);
        let card_inner_w = (content_w - 38.0).max(160.0);

        // Compact Top Action Strip (strictly bounded to `content_w` so pills wrap cleanly!)
        Frame::NONE
            .fill(p.canvas)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_max_width(content_w);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                    if btn_primary(ui, p, "↻ 运行混合审阅")
                        .on_hover_text("0-Token 执行 4 档亲和分包 + 机密硬围栏 + L0 静态预筛 + 保护性一票否决过滤")
                        .clicked()
                    {
                        let snap = self.orch.run_hybrid_workspace_review();
                        self.set_toast(format!(
                            "混合审阅完成：{} 亲和组 · {} 条发现 · 预估 ~{} tok",
                            snap.groups.len(),
                            snap.findings.len(),
                            format_human_tokens(snap.estimate.total_tokens)
                        ));
                        self.latest_review_snap = Some(snap);
                    }
                    if btn_secondary(ui, p, "复制委托流")
                        .on_hover_text("生成 0 额外 Key 委托审阅指令，可直接发给任意宿主 Agent")
                        .clicked()
                    {
                        let bundle = self.orch.build_delegate_review_bundle();
                        ui.ctx().copy_text(bundle);
                        self.set_toast("已复制 XyzCode 委托审阅流水线（含亲和分组与 L0 发现）！");
                    }
                    if let Some(ref snap) = self.latest_review_snap {
                        pill_badge(
                            ui,
                            p,
                            &format!("~{} tok", format_human_tokens(snap.estimate.total_tokens)),
                            Tone::Brand,
                        );
                        pill_badge(
                            ui,
                            p,
                            &format!("#{}", &snap.rule_config_sha256[..6.min(snap.rule_config_sha256.len())]),
                            Tone::Neutral,
                        );
                        if !snap.skipped_secrets.is_empty() {
                            pill_badge(
                                ui,
                                p,
                                &format!("机密拦截 {}", snap.skipped_secrets.len()),
                                Tone::Warning,
                            );
                        }
                    }
                });
            });
        hairline_divider(ui, p);

        let Some(snap) = self.latest_review_snap.clone() else {
            Frame::NONE
                .fill(p.canvas)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_max_width(content_w);
                    surface_card(ui, p, |ui| {
                        ui.label(RichText::new("◆ 确定性混合审阅台 (v3.2)").color(p.fg).strong().size(13.0));
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new("点击上方「运行混合审阅」即可毫秒级完成 4 档亲和图分包、机密路径围栏扫描、L0 静态预筛、全职业保护性一票否决过滤与 Before→After 行为影响简报。")
                                    .color(p.fg_muted)
                                    .size(11.4),
                            )
                            .wrap(),
                        );
                    });
                });
            return;
        };

        egui::ScrollArea::vertical()
            .id_salt("xyzcode_hybrid_review_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::NONE
                    .fill(p.canvas)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(content_w);
                        ui.set_max_width(content_w);
                        ui.vertical(|ui| {
                            ui.set_width(content_w);
                            ui.set_max_width(content_w);

                            // 1. Cross-Run 4-Quadrant Rework Strip (if >= 2 sessions exist)
                            if let Some(ref cmp) = cmp_opt {
                                accent_card(ui, p, Tone::Brand, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                                        ui.label(RichText::new("返工四象限：").color(p.fg).strong().size(11.2));
                                        pill_badge(ui, p, &format!("✓ 已修 {}", cmp.resolved.len()), Tone::Success);
                                        pill_badge(
                                            ui,
                                            p,
                                            &format!("● 仍存 {}", cmp.persisting.len()),
                                            if cmp.persisting.is_empty() { Tone::Neutral } else { Tone::Orange },
                                        );
                                        pill_badge(
                                            ui,
                                            p,
                                            &format!("+ 新增 {}", cmp.new.len()),
                                            if cmp.new.is_empty() { Tone::Neutral } else { Tone::Warning },
                                        );
                                        pill_badge(ui, p, &format!("○ 未复查 {}", cmp.not_reviewed.len()), Tone::Neutral);
                                    });
                                });
                                ui.add_space(8.0);
                            }

                            // 2. Behavior Impact Brief (`Scenario | Before | After` + 3-Bucket Decisions)
                            surface_card(ui, p, |ui| {
                                ui.set_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("◈ 行为影响简报 (Before → After)").color(p.fg).strong().size(12.0));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        pill_badge(ui, p, &format!("{} 亲和组", snap.groups.len()), Tone::Brand);
                                    });
                                });
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(RichText::new(&snap.brief.summary_line).color(p.fg_muted).size(11.0))
                                        .wrap(),
                                );
                                if !snap.brief.scenarios.is_empty() {
                                    ui.add_space(6.0);
                                    for sc in &snap.brief.scenarios {
                                        let short_sc = sc
                                            .scenario
                                            .rsplit('/')
                                            .next()
                                            .unwrap_or(&sc.scenario);
                                        Frame::NONE
                                            .fill(p.input_bg)
                                            .corner_radius(CornerRadius::same(7))
                                            .stroke(Stroke::new(1.0_f32, p.border))
                                            .inner_margin(Margin::symmetric(8, 6))
                                            .show(ui, |ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(truncate_chars(short_sc, 32))
                                                                    .color(p.fg)
                                                                    .strong()
                                                                    .size(10.8),
                                                            )
                                                            .truncate(),
                                                        );
                                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                            ui.label(
                                                                RichText::new(format!("[[{}]]", sc.observation_id))
                                                                    .monospace()
                                                                    .color(p.accent_fg)
                                                                    .size(9.8),
                                                            );
                                                        });
                                                    });
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(format!("前: {}  →  后: {}", sc.before, sc.after))
                                                                .color(p.fg_muted)
                                                                .size(10.4),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }
                                if !snap.brief.decisions.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(RichText::new("合并前维护者拍板清单：").color(p.fg).strong().size(11.0));
                                    ui.add_space(2.0);
                                    for dec in &snap.brief.decisions {
                                        let tone = match dec.bucket {
                                            DecisionBucket::RequiredFix => Tone::Orange,
                                            DecisionBucket::MaintainerChoice => Tone::Warning,
                                            DecisionBucket::AcceptanceCheck => Tone::Success,
                                        };
                                        ui.horizontal_wrapped(|ui| {
                                            pill_badge(ui, p, dec.bucket.zh_label(), tone);
                                            ui.add(
                                                egui::Label::new(RichText::new(&dec.action).color(p.fg_muted).size(10.8))
                                                    .wrap(),
                                            );
                                        });
                                    }
                                }
                            });
                            ui.add_space(8.0);

                            // 3. 4-Tier Affinity Review Groups
                            surface_card(ui, p, |ui| {
                                ui.set_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.label(RichText::new("✦ 4 档序数亲和图分包 (Anti-Drift)").color(p.fg).strong().size(12.0));
                                ui.add_space(5.0);
                                if snap.groups.is_empty() {
                                    ui.label(RichText::new("当前工作区暂无未提交变更。").color(p.fg_subtle).size(11.0));
                                } else {
                                    for g in &snap.groups {
                                        let short_files: String = g
                                            .files
                                            .iter()
                                            .map(|f| f.rsplit('/').next().unwrap_or(f.as_str()))
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
                                            pill_badge(ui, p, &g.group_id, Tone::Brand);
                                            pill_badge(
                                                ui,
                                                p,
                                                g.dominant_affinity.map(|a| a.zh_label()).unwrap_or("独立文件"),
                                                Tone::Neutral,
                                            );
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "{} (~{} tok)",
                                                        truncate_chars(&short_files, 42),
                                                        format_human_tokens(g.est_tokens)
                                                    ))
                                                    .color(p.fg_muted)
                                                    .size(10.8),
                                                )
                                                .wrap(),
                                            );
                                        });
                                        ui.add_space(3.0);
                                    }
                                }
                            });
                            ui.add_space(8.0);

                            // 4. Protected-Subject Veto Line-Anchored Findings (with 1-Click Fix + Suppress!)
                            surface_card(ui, p, |ui| {
                                ui.set_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("★ 行级审阅发现 ({})", snap.findings.len()))
                                            .color(p.fg)
                                            .strong()
                                            .size(12.0),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if snap.findings.len() >= 2
                                            && btn_secondary(ui, p, "→ 全部派修")
                                                .on_hover_text("将本轮所有行级审阅发现打包发给主控一次修完并跑单测")
                                                .clicked()
                                        {
                                            let items: Vec<String> = snap
                                                .findings
                                                .iter()
                                                .take(8)
                                                .enumerate()
                                                .map(|(i, f)| {
                                                    format!(
                                                        "{}. `{}:{}` [{}] {} — {}",
                                                        i + 1,
                                                        f.path,
                                                        f.line,
                                                        f.category,
                                                        f.title,
                                                        f.content
                                                    )
                                                })
                                                .collect();
                                            let batch = format!(
                                                "[混合审阅台 · 批量精准修复]\n请依次修复以下 {} 条已核验缺陷并运行测试验证 0 回归：\n{}",
                                                items.len(),
                                                items.join("\n")
                                            );
                                            self.send_chat_async(batch, ctx);
                                            self.set_toast(format!("已批量派修 {} 条审阅发现！", items.len()));
                                        }
                                        pill_badge(ui, p, "Protected Veto", Tone::Success);
                                    });
                                });
                                ui.add_space(6.0);
                                if snap.findings.is_empty() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new("✓ L0 确定性静态预筛 + 受保护一票否决过滤：当前变更 0 阻断、0 高危缺陷！")
                                                .color(p.success_fg)
                                                .size(11.2),
                                        )
                                        .wrap(),
                                    );
                                } else {
                                    for f in &snap.findings {
                                        let sev_tone = match f.severity {
                                            FindingSeverity::Blocking => Tone::Orange,
                                            FindingSeverity::Warning => Tone::Warning,
                                            FindingSeverity::Info => Tone::Neutral,
                                        };
                                        Frame::NONE
                                            .fill(p.input_bg)
                                            .corner_radius(CornerRadius::same(8))
                                            .stroke(Stroke::new(1.0_f32, p.border))
                                            .inner_margin(Margin::same(8))
                                            .show(ui, |ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
                                                        pill_badge(ui, p, f.severity.zh_label(), sev_tone);
                                                        if f.protected_subject {
                                                            pill_badge(ui, p, "受保护", Tone::Purple);
                                                        }
                                                        ui.label(
                                                            RichText::new(format!("{}:{}", f.path, f.line))
                                                                .monospace()
                                                                .color(p.accent_fg)
                                                                .size(10.6),
                                                        );
                                                    });
                                                    ui.add_space(3.0);
                                                    ui.add(egui::Label::new(RichText::new(&f.title).color(p.fg).strong().size(11.2)).wrap());
                                                    ui.add(egui::Label::new(RichText::new(&f.content).color(p.fg_muted).size(10.8)).wrap());

                                                    // Inline LCS Suggested Patch Diff preview when available
                                                    if let Some(ref sug) = f.suggestion_code {
                                                        ui.add_space(4.0);
                                                        for dl in compute_suggested_patch_diff(&f.existing_code, sug).iter().take(4) {
                                                            let (pfx, col) = match dl.kind {
                                                                SuggestDiffLineKind::Deleted => ("- ", p.danger_fg),
                                                                SuggestDiffLineKind::Added => ("+ ", p.success_fg),
                                                                SuggestDiffLineKind::Context => ("  ", p.fg_subtle),
                                                            };
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(format!("{}{}", pfx, truncate_chars(&dl.content, 54)))
                                                                        .monospace()
                                                                        .color(col)
                                                                        .size(10.2),
                                                                )
                                                                .wrap(),
                                                            );
                                                        }
                                                    }

                                                    ui.add_space(5.0);
                                                    ui.horizontal(|ui| {
                                                        if btn_primary(ui, p, "→ 一键派修").clicked() {
                                                            let prompt = self.orch.build_fix_prompt_for_finding(f);
                                                            self.send_chat_async(prompt, ctx);
                                                            self.set_toast(format!("已派发精准修复：{}:{}", f.path, f.line));
                                                        }
                                                        if btn_ghost(ui, p, "× 误报记住")
                                                            .on_hover_text("写入 v3.1 认识论大脑，永久降噪同类误报")
                                                            .clicked()
                                                        {
                                                            if self.orch.suppress_review_finding_in_memory(f).is_ok() {
                                                                let next = self.orch.run_hybrid_workspace_review();
                                                                self.latest_review_snap = Some(next);
                                                                self.set_toast("已写入认识论大脑永久降噪，并刷新审阅结果！");
                                                            }
                                                        }
                                                    });
                                                });
                                            });
                                        ui.add_space(6.0);
                                    }
                                }
                            });
                        });
                    });
            });
    }
}
