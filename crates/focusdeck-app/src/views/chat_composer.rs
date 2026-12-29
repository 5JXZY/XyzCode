//! Floating Elevated Pill Composer, `@`/`/`/`#` Autocomplete Strips, Speculative Queue & `/side` Drawer.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_secondary, btn_stable_busy, hairline_divider, chrome_icon_action,
    chrome_send_circle_btn, pill_badge, studio_text_input, truncate_chars, NavIcon, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::oracle::{MoveCondition, MoveStatus};
use focusdeck_core::tools::{
    desktop::{paste_clipboard_image_attachment, run_desktop_screenshot},
    load_image_attachment,
};
use focusdeck_core::types::{ComputeProfile, ComputeSpec, InteractionMode};

impl FocusDeckApp {
    pub(super) fn render_chat_composer_area(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        is_busy: bool,
        is_fresh_welcome: bool,
    ) {
        // XyzCode live `@` File Mention Autocomplete & `/` Slash Command Hint Strip
        let trailing_at = self
            .chat_input
            .split_whitespace()
            .last()
            .and_then(|t| t.strip_prefix('@'))
            .filter(|_| !self.chat_input.ends_with(' '));
        if let Some(prefix) = trailing_at {
            let q = prefix.to_lowercase();
            let matches: Vec<String> = self
                .flat_files
                .iter()
                .filter(|f| q.is_empty() || f.to_lowercase().contains(&q))
                .take(5)
                .cloned()
                .collect();
            if !matches.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    ui.label(RichText::new("@FS-Direct:").color(p.fg_subtle).size(10.8));
                    for mfile in matches {
                        let short = mfile.rsplit('/').next().unwrap_or(&mfile);
                        if btn_secondary(ui, p, short).on_hover_text(&mfile).clicked() {
                            if let Some(pos) = self.chat_input.rfind('@') {
                                self.chat_input.truncate(pos);
                            }
                            self.chat_input.push_str(&format!("@{} ", mfile));
                        }
                    }
                });
                ui.add_space(4.0);
            }
        } else if self.chat_input.trim_start().starts_with('/') {
            let q = self.chat_input.trim().to_lowercase();
            let slash_cmds = [
                ("/side", "零污染旁问"),
                ("/lens", "9大思维法与复利"),
                ("/第一性", "复现找根因"),
                ("/费曼", "大白话讲透"),
                ("/奥卡姆", "极简去冗余"),
                ("/盲审", "独立交叉验证"),
                ("/brain", "活体认识论大脑"),
                ("/review", "混合审阅台"),
                ("/impact", "行为影响简报"),
                ("/archeology", "Git 隐性决策考古"),
                ("/reflect", "认识论综合反思"),
                ("/new-part", "开启新分节"),
                ("/role", "切换角色权限锁"),
                ("/rules", "项目规则体检"),
                ("/vocab", "当前职业行家积木与参考辞典"),
                ("/repomap", "仓库骨架索引"),
                ("/pr", "一键生成 PR"),
                ("/arena", "双模型赛马"),
                ("/fork", "原子分叉 Turn+FS"),
                ("/gc", "扁平快照 GC"),
                ("/compact", "0.6E 软压"),
                ("/digest", "零 Token 日报"),
                ("/evolve", "L5 自进化"),
                ("/mode", "切换 K≥3/K=1"),
                ("/steps", "调整步数上限"),
                ("/theme", "切换明暗主题"),
                ("/gateway", "安全与 MCP 网关"),
                ("/term", "切到块状终端"),
            ];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                for (sc, desc) in slash_cmds {
                    if sc.starts_with(&q) || q == "/" {
                        if btn_secondary(ui, p, &format!("{} {}", sc, desc)).clicked() {
                            self.chat_input.clear();
                            let _ = self.try_run_slash_command(sc, ctx);
                        }
                    }
                }
            });
            ui.add_space(4.0);
        }

        // Context Bank `#shortcut` instant autocomplete popup (sorted by habit use_count & recency!)
        let hash_query = self.chat_input.rsplit_once('#').and_then(|(prefix, tail)| {
            if !tail.contains(' ') && !tail.contains('\n') && (prefix.is_empty() || prefix.ends_with(char::is_whitespace)) {
                Some(tail.to_string())
            } else {
                None
            }
        });
        if let Some(hq) = hash_query {
            let bank_lim = if self.orch.has_companion_skill(focusdeck_core::pet_ecosystem::PetSkill::MemorySniffer) {
                8
            } else {
                5
            };
            let bank_hits = self.orch.search_bank_entries(&hq, bank_lim);
            if !bank_hits.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    ui.label(RichText::new("#上下文银行:").color(p.accent_fg).strong().size(10.8));
                    for entry in bank_hits {
                        let label = format!("#{} {}", entry.shortcut, truncate_chars(&entry.title, 10));
                        if btn_secondary(ui, p, &label)
                            .on_hover_text(&entry.content)
                            .clicked()
                        {
                            if let Some(pos) = self.chat_input.rfind('#') {
                                self.chat_input.truncate(pos);
                            }
                            if let Some(w) = self.orch.withdraw_bank_entry(&entry.id) {
                                self.chat_input.push_str(&w.content);
                                self.chat_input.push(' ');
                                self.set_toast(format!("已从上下文银行支取 #{}", w.shortcut));
                            }
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }

        // Live Main-Thread Speculative Next-Move Queue Strip (visible right above Composer!)
        let coord_moves: Vec<_> = self
            .orch
            .list_speculative_moves(Some("coordinator"))
            .into_iter()
            .filter(|m| matches!(m.status, MoveStatus::Pending | MoveStatus::Frozen))
            .take(2)
            .collect();
        if !coord_moves.is_empty() {
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(9, 5))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        for mv in &coord_moves {
                            ui.horizontal(|ui| {
                                pill_badge(ui, p, &format!("预排 +{}", mv.step_order), Tone::Brand);
                                pill_badge(
                                    ui,
                                    p,
                                    if mv.status == MoveStatus::Frozen { "冻结" } else { mv.condition.short_tag() },
                                    if mv.status == MoveStatus::Frozen { Tone::Danger } else { Tone::Success },
                                );
                                ui.label(RichText::new(truncate_chars(&mv.prompt, 30)).color(p.fg).size(11.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "×").on_hover_text("撤回预排招式").clicked() {
                                        let _ = self.orch.cancel_speculative_move(&mv.id);
                                    }
                                    if mv.status == MoveStatus::Frozen && btn_ghost(ui, p, "解冻").clicked() {
                                        let _ = self.orch.unfreeze_speculative_move(&mv.id);
                                    }
                                });
                            });
                        }
                    });
                });
            ui.add_space(4.0);
        }

        // v3.1 Causal Oracle 4.0: <5ms live historical Dead-End / Procedural Skill warning pill!
        if self.chat_input.trim().chars().count() >= 6 && !self.chat_input.trim_start().starts_with('/') {
            let advice = self.orch.epistemic_causal_oracle_for_draft(&self.chat_input);
            if let Some(ref warn) = advice.warning_summary {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    pill_badge(
                        ui,
                        p,
                        if advice.matched_dead_ends > 0 { "⚠ 因果预言机 4.0" } else { "⚡ 肌肉操作记忆" },
                        if advice.matched_dead_ends > 0 { Tone::Orange } else { Tone::Success },
                    );
                    ui.label(RichText::new(truncate_chars(warn, 64)).color(p.fg_muted).size(11.0));
                    if let Some((lbl, move_prompt)) = advice.defensive_move {
                        if btn_secondary(ui, p, &format!("+ {}", lbl)).clicked() {
                            self.chat_input.push_str(&format!("\n{}", move_prompt));
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }

        // Pending Vision Image Attachments strip (above Composer when user attaches image / screenshot)
        if !self.pending_images.is_empty() {
            let mut remove_idx = None;
            ui.horizontal_wrapped(|ui| {
                for (idx, img) in self.pending_images.iter().enumerate() {
                    pill_badge(
                        ui,
                        p,
                        &format!("[图] {} ({}x{})", truncate_chars(&img.label, 14), img.width, img.height),
                        Tone::Purple,
                    );
                    if btn_ghost(ui, p, "×").clicked() {
                        remove_idx = Some(idx);
                    }
                }
            });
            if let Some(i) = remove_idx {
                self.pending_images.remove(i);
            }
            ui.add_space(4.0);
        }

        // Ephemeral `/side` (`/btw`) Zero-Pollution Side-Chat Drawer (floats cleanly right above Composer)
        if self.show_side_drawer {
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(12))
                .stroke(Stroke::new(1.1_f32, p.accent))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            pill_badge(ui, p, "/side 临时旁白", Tone::Brand);
                            ui.add(
                                egui::Label::new(
                                    RichText::new("只读快照 · 问完即走 · 不写入主会话")
                                        .color(p.fg_subtle)
                                        .size(10.6),
                                )
                                .truncate(),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").clicked() {
                                    self.show_side_drawer = false;
                                }
                                if btn_ghost(ui, p, "清空").clicked() {
                                    if let Ok(mut list) = self.side_qa.lock() {
                                        list.clear();
                                    }
                                }
                            });
                        });
                        ui.add_space(4.0);
                        let qa_snap = self.side_qa.lock().map(|l| l.clone()).unwrap_or_default();
                        egui::ScrollArea::vertical()
                            .id_salt("xyzcode_side_qa_scroll")
                            .max_height(68.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                if qa_snap.is_empty() {
                                    ui.label(
                                        RichText::new("示例：主线跑长任务时，在这里速查某个函数或语法，零污染主上下文。")
                                            .color(p.fg_subtle)
                                            .size(11.0),
                                    );
                                }
                                for (q, a) in &qa_snap {
                                    ui.label(RichText::new(format!("Q: {}", q)).color(p.fg).strong().size(11.2));
                                    ui.label(RichText::new(a).color(p.fg_muted).size(11.0));
                                    ui.add_space(3.0);
                                }
                            });
                        ui.add_space(4.0);
                        let side_busy = self.side_busy.load(std::sync::atomic::Ordering::SeqCst);
                        ui.horizontal(|ui| {
                            let se = studio_text_input(
                                ui,
                                p,
                                &mut self.side_input,
                                "临时旁问 (/side)...",
                                false,
                                (ui.available_width() - 86.0).max(120.0),
                            );
                            let fire = (se.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)))
                                || btn_stable_busy(ui, p, "旁问", "思考中…", side_busy, 74.0).clicked();
                            if fire && !side_busy && !self.side_input.trim().is_empty() {
                                let q = std::mem::take(&mut self.side_input);
                                self.ask_side_async(q, ctx);
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }

        // Pre-evaluate L0 Cognitive Lens suggestion so at most 1 calm strip ever sits above the composer!
        let changed_files_n = self.diff_cache.2.len();
        let changed_lines_n: usize = self.diff_cache.2.iter().map(|d| d.additions + d.deletions).sum();
        let lens_guidance = self
            .orch
            .suggest_cognitive_lenses(&self.chat_input, changed_files_n, changed_lines_n);
        let lens_st_now = self.orch.active_cognitive_lenses();
        let unapplied_sugs: Vec<_> = lens_guidance
            .suggestions
            .iter()
            .filter(|s| {
                lens_st_now.turn_lens.as_deref() != Some(s.lens_id.as_str())
                    && lens_st_now.base_lens.as_deref() != Some(s.lens_id.as_str())
            })
            .collect();
        let hint_key = format!(
            "{}:{}:{}",
            lens_guidance.category_hint,
            unapplied_sugs.first().map(|s| s.lens_id.as_str()).unwrap_or(""),
            lens_guidance.compound_candidate.is_some()
        );
        let has_draft_text = !self.chat_input.trim().is_empty();
        let show_lens_strip = !self.show_composer_vocab
            && !self.show_composer_lenses
            && (!unapplied_sugs.is_empty() || lens_guidance.compound_candidate.is_some())
            && self.lens_hint_dismissed_key != hint_key
            && (has_draft_text || !is_fresh_welcome);

        // Progressive Disclosure: show Mind-Read "猜你下一招" ONLY when no popover/lens strip occupies the slot!
        if !self.show_composer_vocab && !self.show_composer_lenses && !show_lens_strip && (!is_fresh_welcome || has_draft_text) {
            self.render_live_mind_read_bar(ui, p, is_busy);
        }

        // Collapsible Attachment Popover Strip (toggled by `+ 附件`)
        if self.show_composer_attach {
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        if btn_ghost(ui, p, "本地图片").clicked() {
                            self.show_composer_attach = false;
                            if let Some(file) = rfd::FileDialog::new()
                                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                                .pick_file()
                            {
                                match load_image_attachment(&file, None) {
                                    Ok(att) => {
                                        self.set_toast(format!("已附加视觉图像：{} ({}x{})", att.label, att.width, att.height));
                                        self.pending_images.push(att);
                                    }
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        }
                        if btn_ghost(ui, p, "粘贴剪贴板截图").clicked() {
                            self.show_composer_attach = false;
                            match paste_clipboard_image_attachment(&self.orch.workspace_dir()) {
                                Ok(att) => {
                                    self.set_toast(format!("已从剪贴板贴图：{}x{}", att.width, att.height));
                                    self.pending_images.push(att);
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                        if btn_ghost(ui, p, "截取当前屏幕").clicked() {
                            self.show_composer_attach = false;
                            let out = run_desktop_screenshot(&self.orch.workspace_dir(), &serde_json::json!({}));
                            if out.ok {
                                for att in out.attached_images {
                                    self.set_toast(format!("已截屏并附加：{}x{}", att.width, att.height));
                                    self.pending_images.push(att);
                                }
                            } else {
                                self.set_toast(out.output_for_model);
                            }
                        }
                        if btn_ghost(ui, p, "+ 派发隔离任务 (Ctrl+K)").clicked() {
                            self.show_composer_attach = false;
                            self.show_dispatch_modal = true;
                        }
                    });
                });
            ui.add_space(4.0);
        }

        // 0-Token Vernacular-to-Pro Upgrade Whisper Strip & Upward 4-Slot Pro Vocabulary Popover
        self.render_vernacular_upgrade_strip(ui, p);
        self.render_domain_vocab_popover(ui, p);

        // Dedicated In-Composer Plain-Language Cognitive Lens Popover (`✦ 思维 ▾`)
        if self.show_composer_lenses {
            let lens_st = self.orch.active_cognitive_lenses();
            let custom_lenses = self.orch.list_custom_lenses();
            let scenarios = focusdeck_core::cognitive_lens::lens_scenario_presets();
            let active_sc_recs: &[&str] = self
                .lens_popover_scenario
                .as_deref()
                .and_then(|sid| scenarios.iter().find(|s| s.id == sid))
                .map(|s| s.recommended_ids)
                .unwrap_or(&[]);

            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(12))
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: if p.is_dark { 18 } else { 14 },
                    spread: 0,
                    color: if p.is_dark {
                        Color32::from_rgba_unmultiplied(0, 0, 0, 120)
                    } else {
                        Color32::from_rgba_unmultiplied(15, 23, 42, 18)
                    },
                })
                .inner_margin(Margin::symmetric(11, 7))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());

                        // Row 1: Plain-Language Scenario Quick-Filter ("想做什么？") + Auto-Suggest + Ablation + Close
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                            ui.label(RichText::new("想做什么？").color(p.fg).strong().size(11.4));
                            for sc in scenarios {
                                let sel = self.lens_popover_scenario.as_deref() == Some(sc.id);
                                let r = if sel {
                                    btn_accent(ui, p, sc.label)
                                } else {
                                    btn_ghost(ui, p, sc.label)
                                };
                                if r.clicked() {
                                    self.lens_popover_scenario = if sel { None } else { Some(sc.id.to_string()) };
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").on_hover_text("收起思维面板").clicked() {
                                    self.show_composer_lenses = false;
                                }
                                if btn_ghost(ui, p, "⚡ 消融")
                                    .on_hover_text("一键运行 0-Token 规则消融体检，检查冗余旧规与漏防红线")
                                    .clicked()
                                {
                                    let rep = self.orch.run_rule_ablation_audit();
                                    self.lens_popover_ablation_line = Some(format!(
                                        "消融体检：共审计 {} 条 · 保留 {} · 建议删减 {} · 建议转硬Hook {}（可省 ~{} tok）",
                                        rep.total_audited,
                                        rep.keep_count,
                                        rep.prune_count,
                                        rep.hook_upgrade_count,
                                        rep.estimated_tokens_reclaimable
                                    ));
                                }
                                let mut auto_on = lens_st.auto_suggest;
                                if ui
                                    .checkbox(&mut auto_on, RichText::new("智能推荐").size(10.8))
                                    .on_hover_text("打字命中报错/学习/批量场景时自动轻提示可用原理")
                                    .changed()
                                {
                                    let _ = self.orch.set_lens_auto_suggest(auto_on);
                                }
                            });
                        });

                        ui.add_space(4.0);
                        hairline_divider(ui, p);
                        ui.add_space(4.0);

                        // Row 2: 3-Column Plain-Language Grid (All 9 Principles Visible at a Glance, 0 Scrolling!)
                        let mut hovered_this_frame: Option<String> = None;
                        ui.columns(3, |cols| {
                            for (cidx, stage) in focusdeck_core::cognitive_lens::LensStage::all().iter().enumerate() {
                                let col = &mut cols[cidx];
                                col.label(
                                    RichText::new(stage.short_title())
                                        .color(p.fg_subtle)
                                        .strong()
                                        .size(10.8),
                                );
                                col.add_space(4.0);
                                for l in focusdeck_core::cognitive_lens::lenses_by_stage(*stage) {
                                    let is_turn = lens_st.turn_lens.as_deref() == Some(l.id);
                                    let is_base = lens_st.base_lens.as_deref() == Some(l.id);
                                    let is_rec = active_sc_recs.contains(&l.id);
                                    let card_fill = if is_turn || is_base {
                                        p.card_selected
                                    } else if is_rec {
                                        p.accent_surface
                                    } else {
                                        p.card_elevated
                                    };
                                    let card_stroke = if is_turn || is_base || is_rec {
                                        Stroke::new(1.1_f32, p.accent)
                                    } else {
                                        Stroke::new(1.0_f32, p.border)
                                    };
                                    let mut pin_clicked = false;
                                    let frame_out = Frame::NONE
                                        .fill(card_fill)
                                        .corner_radius(CornerRadius::same(7))
                                        .stroke(card_stroke)
                                        .inner_margin(Margin::symmetric(7, 4))
                                        .show(col, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    let dot_txt = if is_turn || is_base { "● " } else { "" };
                                                    ui.label(
                                                        RichText::new(format!("{}{}", dot_txt, l.name))
                                                            .color(if is_turn || is_base { p.accent_fg } else { p.fg })
                                                            .strong()
                                                            .size(11.6),
                                                    );
                                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                        let pin_lbl = if is_base { "常驻✓" } else { "常驻" };
                                                        let pin_btn = ui.add(
                                                            egui::Button::new(
                                                                RichText::new(pin_lbl)
                                                                    .color(if is_base { p.accent_fg } else { p.fg_subtle })
                                                                    .size(9.6),
                                                            )
                                                            .fill(if is_base { p.accent_surface } else { Color32::TRANSPARENT })
                                                            .stroke(Stroke::NONE)
                                                            .corner_radius(CornerRadius::same(4)),
                                                        );
                                                        if pin_btn
                                                            .on_hover_text("设为跨轮常驻底色（每轮自动生效）")
                                                            .clicked()
                                                        {
                                                            pin_clicked = true;
                                                        }
                                                    });
                                                });
                                                ui.label(
                                                    RichText::new(l.plain_tagline)
                                                        .color(p.fg_muted)
                                                        .size(10.3),
                                                );
                                            });
                                        });
                                    let resp = frame_out
                                        .response
                                        .interact(egui::Sense::click())
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if resp.hovered() {
                                        hovered_this_frame = Some(l.id.to_string());
                                    }
                                    if pin_clicked {
                                        let next = if is_base { None } else { Some(l.id) };
                                        let _ = self.orch.set_base_cognitive_lens(next);
                                        self.set_toast(if next.is_some() {
                                            format!("已设「{}」为常驻思维底色", l.name)
                                        } else {
                                            format!("已取消「{}」常驻底色", l.name)
                                        });
                                    } else if resp.clicked() {
                                        let next = if is_turn { None } else { Some(l.id) };
                                        let _ = self.orch.set_turn_cognitive_lens(next);
                                        self.show_composer_lenses = false;
                                        self.set_toast(if next.is_some() {
                                            format!("已选本轮思维：{} — {}", l.name, l.plain_tagline)
                                        } else {
                                            "已取消本轮思维透镜".into()
                                        });
                                    }
                                    col.add_space(3.0);
                                }
                            }
                        });
                        if hovered_this_frame.is_some() {
                            self.lens_popover_hover_id = hovered_this_frame;
                        }

                        // Row 3: Dynamic 1-Line Plain-Language Example Strip ("举个例子")
                        let preview_id = self
                            .lens_popover_hover_id
                            .as_deref()
                            .or(lens_st.turn_lens.as_deref())
                            .or(lens_st.base_lens.as_deref())
                            .or_else(|| active_sc_recs.first().copied());
                        let example_text = preview_id
                            .and_then(focusdeck_core::cognitive_lens::find_lens_by_id)
                            .map(|l| format!("举个例子（{}）：{}", l.name, l.example_zh))
                            .unwrap_or_else(|| {
                                "提示：鼠标移到任意原理上看真实举例；单击立即用于本轮，点「常驻」设为每轮默认底色。".into()
                            });
                        ui.add_space(3.0);
                        Frame::NONE
                            .fill(p.tab_strip)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(9, 5))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("✦").color(p.accent_fg).strong().size(10.8));
                                    ui.label(RichText::new(example_text).color(p.fg_muted).size(10.7));
                                });
                            });

                        // Optional 1-line inline Ablation audit result
                        if let Some(ref ab_line) = self.lens_popover_ablation_line.clone() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(ui, p, "消融体检", Tone::Warning);
                                ui.label(RichText::new(ab_line).color(p.fg_muted).size(10.6));
                                if btn_ghost(ui, p, "去处理 →").clicked() {
                                    self.show_composer_lenses = false;
                                    self.tab = MainTab::Bank;
                                    self.bank_show_lenses = true;
                                    self.bank_show_epistemic = false;
                                    crate::widgets::set_collapsible_sections_open(ctx, &["xyz_lens_ablation_lab"], true);
                                }
                            });
                        }

                        ui.add_space(5.0);

                        // Row 4: Golden 2-Lens Combos + Custom Lenses + Inline Quick Compound Add
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                            ui.label(RichText::new("黄金搭档:").color(p.fg_subtle).size(10.6));
                            for cb in focusdeck_core::cognitive_lens::lens_combo_presets() {
                                if btn_secondary(ui, p, cb.label)
                                    .on_hover_text(cb.desc)
                                    .clicked()
                                {
                                    let _ = self.orch.set_base_cognitive_lens(Some(cb.base_id));
                                    let _ = self.orch.set_turn_cognitive_lens(Some(cb.turn_id));
                                    self.show_composer_lenses = false;
                                    self.set_toast(format!("已套用{}：{}", cb.label, cb.desc));
                                }
                            }
                            for cl in &custom_lenses {
                                let sel = lens_st.turn_lens.as_deref() == Some(cl.id.as_str());
                                let r = if sel { btn_accent(ui, p, &cl.name) } else { btn_ghost(ui, p, &cl.name) };
                                if r.on_hover_text(&cl.motto).clicked() {
                                    let next = if sel { None } else { Some(cl.id.as_str()) };
                                    let _ = self.orch.set_turn_cognitive_lens(next);
                                    self.show_composer_lenses = false;
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "全部图鉴 →").clicked() {
                                    self.show_composer_lenses = false;
                                    self.tab = MainTab::Bank;
                                    self.bank_show_lenses = true;
                                    self.bank_show_epistemic = false;
                                }
                                if (if self.lens_popover_quick_compound {
                                    btn_accent(ui, p, "+ 记复利")
                                } else {
                                    btn_ghost(ui, p, "+ 记复利")
                                })
                                .on_hover_text("在对话框里直接记一条跨模型永久生效的复利原则")
                                .clicked()
                                {
                                    self.lens_popover_quick_compound = !self.lens_popover_quick_compound;
                                }
                                if (lens_st.turn_lens.is_some() || lens_st.base_lens.is_some())
                                    && btn_ghost(ui, p, "清空已选").clicked()
                                {
                                    let _ = self.orch.set_turn_cognitive_lens(None);
                                    let _ = self.orch.set_base_cognitive_lens(None);
                                    self.set_toast("已清空常驻与本轮思维透镜");
                                }
                            });
                        });

                        // Optional 1-line inline Quick Compound Handbook input (zero page switch!)
                        if self.lens_popover_quick_compound {
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                let te = studio_text_input(
                                    ui,
                                    p,
                                    &mut self.lens_popover_quick_input,
                                    "输入 40 字内个人复利原则（如：修 Bug 必须先给最小复现再改代码）...",
                                    false,
                                    (ui.available_width() - 88.0).max(120.0),
                                );
                                let enter = te.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter));
                                if (enter || btn_accent(ui, p, "存入复利").clicked())
                                    && !self.lens_popover_quick_input.trim().is_empty()
                                {
                                    let txt = std::mem::take(&mut self.lens_popover_quick_input);
                                    let title: String = txt.chars().take(10).collect();
                                    let _ = self.orch.add_compound_rule(title, "compound", txt);
                                    let _ = self.orch.sync_compound_handbook_to_workspace();
                                    self.lens_popover_quick_compound = false;
                                    self.set_toast("已写入个人复利手册并同步 .xyzcode/rules/compound-handbook.md（+4 XP）");
                                }
                            });
                        }
                    });
                });
            ui.add_space(4.0);
        }

        // L0 Zero-Token Real-Time Cognitive Lens Suggestion Strip (hidden while lens popover is already open!)
        if show_lens_strip && !self.show_composer_lenses {
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(9))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
                        if !unapplied_sugs.is_empty() {
                            ui.label(
                                RichText::new(format!("✦ {}:", lens_guidance.category_hint))
                                    .color(p.accent_fg)
                                    .strong()
                                    .size(10.8),
                            );
                            for sug in &unapplied_sugs {
                                if btn_secondary(ui, p, &format!("+ {}", sug.lens_name))
                                    .on_hover_text(&sug.reason)
                                    .clicked()
                                {
                                    let _ = self.orch.set_turn_cognitive_lens(Some(&sug.lens_id));
                                    self.set_toast(format!("已启用思维透镜：{}（{}）", sug.lens_name, sug.reason));
                                }
                            }
                        }
                        if let Some(ref cmp) = lens_guidance.compound_candidate {
                            if btn_accent(ui, p, &format!("复利沉淀 ({}次纠偏)", cmp.trigger_count))
                                .on_hover_text(&cmp.suggested_rule)
                                .clicked()
                            {
                                let _ = self.orch.add_compound_rule(
                                    &cmp.suggested_title,
                                    "compound",
                                    &cmp.suggested_rule,
                                );
                                self.lens_hint_dismissed_key = hint_key.clone();
                                self.set_toast("已一键沉淀至个人复利手册（跨模型生效）");
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "×").on_hover_text("暂不提示此类建议").clicked() {
                                self.lens_hint_dismissed_key = hint_key.clone();
                            }
                        });
                    });
                });
            ui.add_space(4.0);
        }

        // Apple/Linear-Grade Elevated Floating Pill Composer with Soft Ambient Shadow & Focus Ring
        let comp_id = ui.make_persistent_id("xyz_composer_input");
        let focused = ctx.memory(|m| m.has_focus(comp_id));
        let composer_shadow = egui::Shadow {
            offset: [0, 4],
            blur: if p.is_dark { 18 } else { 14 },
            spread: 0,
            color: if p.is_dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 110)
            } else {
                Color32::from_rgba_unmultiplied(15, 23, 42, 16)
            },
        };
        let comp_frame = Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(16))
            .shadow(composer_shadow)
            .stroke(Stroke::new(
                if focused { 1.4_f32 } else { 1.0_f32 },
                if focused { p.accent } else { p.border_strong },
            ))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    let hint = if self.orch.mode() == InteractionMode::Direct {
                        "Enter 发送 · Shift+Enter 换行 · @ 引用文件 · # 上下文银行 (K=1 直聊)"
                    } else {
                        "Enter 发送 · Shift+Enter 换行 · @ 引用文件 · # 上下文银行 · Ctrl+K 拆单"
                    };
                    // Intercept Enter (without Shift/Alt) BEFORE TextEdit consumes it, so Enter sends cleanly
                    // with zero stray trailing newline, while Shift+Enter naturally inserts a newline!
                    let can_enter_send = !self.chat_input.trim().is_empty() || !self.pending_images.is_empty();
                    let enter_send = focused
                        && can_enter_send
                        && ctx.input_mut(|i| {
                            i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                                || i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        });
                    let te = ui.add(
                        egui::TextEdit::multiline(&mut self.chat_input)
                            .id(comp_id)
                            .frame(false)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .hint_text(RichText::new(hint).color(p.fg_subtle)),
                    );
                    let ctrl_enter = enter_send
                        || (te.has_focus()
                            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)));

                    // XyzCode defense: auto-persist chat draft so switching tabs or restarting NEVER loses input!
                    if self.chat_input != self.last_saved_draft {
                        self.last_saved_draft = self.chat_input.clone();
                        let _ = self.orch.store.set_meta("ui_chat_draft", &self.last_saved_draft);
                    }

                    ui.add_space(5.0);
                    hairline_divider(ui, p);
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.spacing_mut().button_padding = Vec2::new(6.0, 3.0);

                        // 1. Familiar Bottom-Left: Compact `+` attach toggle
                        let att_btn = ui.add(
                            egui::Button::new(
                                RichText::new("+")
                                    .color(if self.show_composer_attach { p.accent_fg } else { p.fg_muted })
                                    .strong()
                                    .size(13.0),
                            )
                            .fill(if self.show_composer_attach { p.accent_surface } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(6)),
                        );
                        if att_btn.on_hover_text("附加图片、剪贴板截图、屏幕截屏或派发隔离任务").clicked() {
                            self.show_composer_attach = !self.show_composer_attach;
                            if self.show_composer_attach {
                                self.show_composer_lenses = false;
                                self.show_composer_vocab = false;
                            }
                        }

                        // 2. Familiar Bottom-Left Model Switcher (aligned with mainstream AI workbench muscle memory!)
                        let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                        let all_provs = self.orch.store.list_providers();
                        let active_prov = all_provs
                            .iter()
                            .find(|x| x.is_default)
                            .or_else(|| all_provs.first());
                        let active_model = active_prov
                            .map(|x| truncate_chars(&x.default_model, 14))
                            .unwrap_or_else(|| "选择模型".into());
                        let active_prov_id = active_prov.map(|x| x.id.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_salt("xyz_model_combo")
                            .width(108.0)
                            .selected_text(
                                RichText::new(if self.selected_cli.is_empty() {
                                    active_model
                                } else {
                                    format!("CLI:{}", self.selected_cli)
                                })
                                .color(p.fg)
                                .size(11.2),
                            )
                            .show_ui(ui, |ui| {
                                if all_provs.is_empty() {
                                    if ui.selectable_label(self.selected_cli.is_empty(), "去配置模型 API Key...").clicked() {
                                        self.selected_cli.clear();
                                        self.tab = MainTab::Providers;
                                    }
                                } else {
                                    for pr in &all_provs {
                                        let sel = self.selected_cli.is_empty() && pr.id == active_prov_id;
                                        let lbl = format!("{} · {}", pr.name, pr.default_model);
                                        if ui.selectable_label(sel, lbl).clicked() {
                                            self.selected_cli.clear();
                                            let _ = self.orch.set_default_provider(&pr.id);
                                            self.set_toast(format!("已切换主力模型：{} ({})", pr.name, pr.default_model));
                                        }
                                    }
                                }
                                for d in drivers.iter().filter(|d| d.installed) {
                                    ui.selectable_value(&mut self.selected_cli, d.id.clone(), format!("CLI: {}", d.name));
                                }
                                ui.separator();
                                if ui.button("⚙ 管理模型与本机 CLI...").clicked() {
                                    self.tab = MainTab::Providers;
                                }
                            });

                        // 3. Direct 1-Click Bottom Execution Parameters (visible at a glance, zero digging!)
                        let cur_effort = self.orch.reasoning_effort();
                        let eff_short = match cur_effort {
                            focusdeck_core::types::ReasoningEffort::Auto => "推理:自动",
                            focusdeck_core::types::ReasoningEffort::Low => "推理:低",
                            focusdeck_core::types::ReasoningEffort::Medium => "推理:中",
                            focusdeck_core::types::ReasoningEffort::High => "推理:高",
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(eff_short).color(p.fg_muted).size(10.6))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text("点击切换推理深度（自动 / 低 / 中 / 高）")
                            .clicked()
                        {
                            let next_eff = cur_effort.next();
                            let _ = self.orch.set_reasoning_effort(next_eff);
                            self.set_toast(format!("推理深度已切换为：{}", next_eff.label()));
                        }

                        let cur_spec = self.orch.default_compute_spec();
                        let prof_short = match cur_spec.profile {
                            ComputeProfile::FsDirect => "L0直连",
                            ComputeProfile::LocalShell => "L1终端",
                            ComputeProfile::IsolatedWorktree => "L2隔离",
                            ComputeProfile::RemoteSshGpu => "L3远端",
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(prof_short).color(p.fg_muted).size(10.6))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text("点击切换算力隔离档位（L0 文件直连 / L1 本机终端 / L2 Worktree 隔离 / L3 远端）")
                            .clicked()
                        {
                            let next_prof = match cur_spec.profile {
                                ComputeProfile::FsDirect => ComputeProfile::LocalShell,
                                ComputeProfile::LocalShell => ComputeProfile::IsolatedWorktree,
                                ComputeProfile::IsolatedWorktree => ComputeProfile::RemoteSshGpu,
                                ComputeProfile::RemoteSshGpu => ComputeProfile::FsDirect,
                            };
                            let next_spec = ComputeSpec {
                                profile: next_prof,
                                remote_target: cur_spec.remote_target,
                                ssh_jump_host: cur_spec.ssh_jump_host,
                                gpu_required: next_prof == ComputeProfile::RemoteSshGpu,
                            };
                            let _ = self.orch.set_default_compute_spec(&next_spec);
                            self.set_toast(format!("算力档位已切换为：{}", next_prof.label()));
                        }

                        let cur_steps = self.orch.max_agent_steps();
                        if ui
                            .add(
                                egui::Button::new(RichText::new(format!("{}步", cur_steps)).color(p.fg_muted).size(10.6))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text("点击切换每轮最大自主工具步数（15 / 25 / 40 / 60 步）")
                            .clicked()
                        {
                            let next_steps = match cur_steps {
                                0..=15 => 25,
                                16..=25 => 40,
                                26..=40 => 60,
                                _ => 15,
                            };
                            let _ = self.orch.set_max_agent_steps(next_steps);
                            self.set_toast(format!("每轮最大自主步数已设为：{} 步", next_steps));
                        }

                        let pii_on = self.orch.pii_shield_enabled();
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if pii_on { "脱敏●" } else { "脱敏" })
                                        .color(if pii_on { p.accent_fg } else { p.fg_subtle })
                                        .size(10.6),
                                )
                                .fill(if pii_on { p.accent_surface } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text("开关本地隐私脱敏护盾（发送前自动替换为占位符）")
                            .clicked()
                        {
                            self.show_pii_popover = !self.show_pii_popover;
                        }

                        // Bottom-Right: Send CTA + Mode + Dedicated `✦ 思维` Slot (always clean, zero duplication!)
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let has_text = !self.chat_input.trim().is_empty();
                            if is_busy {
                                // Crisp 28x28 Circular Stop Button (matches Send button geometry — zero crowding!)
                                let (stop_r, stop_resp) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                                if stop_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let pnt = ui.painter();
                                let stop_bg = if stop_resp.hovered() { p.danger } else { p.danger_surface };
                                let stop_fg = if stop_resp.hovered() { Color32::WHITE } else { p.danger_fg };
                                pnt.circle_filled(stop_r.center(), 14.0, stop_bg);
                                pnt.circle_stroke(stop_r.center(), 13.5, Stroke::new(1.0_f32, p.danger.gamma_multiply(0.55)));
                                pnt.rect_filled(
                                    egui::Rect::from_center_size(stop_r.center(), Vec2::splat(8.5)),
                                    CornerRadius::same(2),
                                    stop_fg,
                                );
                                if stop_resp
                                    .on_hover_text("立即安全中止当前生成（快捷键 Esc）")
                                    .clicked()
                                {
                                    self.orch.cancel_coordinator_turn();
                                    self.set_toast("已发送停止信号，正在安全收尾本轮生成…");
                                }
                                let steer_cnt = self.orch.pending_steer_count();
                                let steer_lbl = if steer_cnt > 0 {
                                    format!("插话({})", steer_cnt)
                                } else {
                                    "插话".into()
                                };
                                if btn_accent(ui, p, &steer_lbl)
                                    .on_hover_text("中途纠偏 (Enter-Steer)：不中断当前运行，在下一个工具边界立即注入你的修正指令！")
                                    .clicked()
                                    || (has_text && ctrl_enter)
                                {
                                    if has_text {
                                        let text = std::mem::take(&mut self.chat_input);
                                        let n = self.orch.push_steer(&text);
                                        self.set_toast(format!("已注入中途纠偏 (Steer #{})，将在下一工具步自动生效！", n));
                                    }
                                }
                                if has_text
                                    && btn_secondary(ui, p, "+1")
                                        .on_hover_text("不等本轮结束，挂入本轮绿灯后的自动连招队列")
                                        .clicked()
                                {
                                    let text = std::mem::take(&mut self.chat_input);
                                    match self.orch.enqueue_speculative_move("coordinator", MoveCondition::OnSuccess, &text) {
                                        Ok(mv) => self.set_toast(format!("已预排主线 Step +{}，本轮绿灯后 0 秒自动衔接！", mv.step_order)),
                                        Err(e) => self.set_toast(format!("预排失败: {}", e)),
                                    }
                                }
                            } else {
                                let can_send = has_text || !self.pending_images.is_empty();
                                let clicked = chrome_send_circle_btn(ui, p, can_send).clicked();
                                if can_send && (clicked || ctrl_enter) {
                                    let mut text = std::mem::take(&mut self.chat_input);
                                    if text.trim().is_empty() && !self.pending_images.is_empty() {
                                        text = "请分析这张图片的内容并指出关键问题或可执行建议。".into();
                                    }
                                    if !self.try_run_slash_command(&text, ctx) {
                                        self.send_chat_async(text, ctx);
                                    }
                                }
                            }

                            // Quiet Mode toggle (`管家 ▾` / `直聊 ▾`)
                            let cur_mode = self.orch.mode();
                            let mode_lbl = if cur_mode == InteractionMode::Steward {
                                "管家 ▾"
                            } else {
                                "直聊 ▾"
                            };
                            let mode_col = if cur_mode == InteractionMode::Steward { Some(p.warning_fg) } else { None };
                            if chrome_icon_action(ui, p, NavIcon::Shield, mode_lbl, mode_col)
                                .on_hover_text("切换：常驻管家（自动拆单隔离） / 单线直聊（零开销快答）")
                                .clicked()
                            {
                                let next = if cur_mode == InteractionMode::Steward {
                                    InteractionMode::Direct
                                } else {
                                    InteractionMode::Steward
                                };
                                let _ = self.orch.set_mode(next);
                                self.set_toast(if next == InteractionMode::Direct {
                                    "已切换：单线直聊（零开销直答）"
                                } else {
                                    "已切换：常驻管家（支持后台拆单隔离）"
                                });
                            }

                            // Dedicated 1-Slot In-Dialog Cognitive Lens Button (`✦ 思维 ▾` / `✦ 第一性 ▾` / `✦ 第一性 +1 ▾`)
                            let lens_st = self.orch.active_cognitive_lenses();
                            let custom_ls = self.orch.list_custom_lenses();
                            let turn_name = lens_st
                                .turn_lens
                                .as_deref()
                                .and_then(|id| focusdeck_core::cognitive_lens::resolve_any_lens(id, &custom_ls))
                                .map(|(_, n, _, _)| n);
                            let base_name = lens_st
                                .base_lens
                                .as_deref()
                                .and_then(|id| focusdeck_core::cognitive_lens::resolve_any_lens(id, &custom_ls))
                                .map(|(_, n, _, _)| n);
                            let has_any_lens = turn_name.is_some() || base_name.is_some();
                            let lens_btn_lbl = match (&turn_name, &base_name) {
                                (Some(t), Some(b)) if t != b => format!("✦ {} +1 ▾", truncate_chars(t, 4)),
                                (Some(t), _) => format!("✦ {} ▾", truncate_chars(t, 5)),
                                (None, Some(b)) => format!("✦ {} ▾", truncate_chars(b, 5)),
                                (None, None) => "✦ 思维 ▾".into(),
                            };
                            let lens_btn = ui.add(
                                egui::Button::new(
                                    RichText::new(lens_btn_lbl)
                                        .color(if self.show_composer_lenses || has_any_lens {
                                            p.accent_fg
                                        } else {
                                            p.fg_muted
                                        })
                                        .size(11.0),
                                )
                                .fill(if self.show_composer_lenses || has_any_lens {
                                    p.accent_surface
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            );
                            if lens_btn
                                .on_hover_text("直接在对话框选择 9 大经典思维法、黄金搭档、记复利或做消融体检")
                                .clicked()
                            {
                                self.show_composer_lenses = !self.show_composer_lenses;
                                if self.show_composer_lenses {
                                    self.show_composer_attach = false;
                                    self.show_composer_vocab = false;
                                }
                            }

                            // Dynamic Profession Pro-Vocabulary & Reference Button (`◈ 前端积木 ▾` / `◈ 镜头美学 ▾` / `◈ 法务条款 ▾`...)
                            let vocab_kit = self.orch.active_domain_vocab();
                            let v_sel_n = self.vocab_selected_ids.len();
                            let vocab_lbl = if v_sel_n > 0 {
                                format!("◈ {}({})", vocab_kit.button_label, v_sel_n)
                            } else {
                                format!("◈ {} ▾", vocab_kit.button_label)
                            };
                            let v_active = self.show_composer_vocab || v_sel_n > 0;
                            let vocab_btn = ui.add(
                                egui::Button::new(
                                    RichText::new(vocab_lbl)
                                        .color(if v_active { p.accent_fg } else { p.fg_muted })
                                        .size(11.0),
                                )
                                .fill(if v_active { p.accent_surface } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            );
                            if vocab_btn
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(format!("{}（随当前职业自动切换，附带线框图解与大白话说明）", vocab_kit.title))
                                .clicked()
                            {
                                self.show_composer_vocab = !self.show_composer_vocab;
                                if self.show_composer_vocab {
                                    self.show_composer_lenses = false;
                                    self.show_composer_attach = false;
                                }
                            }
                        });
                    });
                });
            });
        if focused {
            ui.painter().rect_stroke(
                comp_frame.response.rect.expand(2.0),
                CornerRadius::same(18),
                Stroke::new(2.5_f32, p.accent.gamma_multiply(0.18)),
                egui::StrokeKind::Outside,
            );
        }

        // Whisper-Clean Bottom Model Telemetry Strip: Live Output TPS · Exact Context Tokens · Cache · Output/Time
        ui.add_space(4.0);
        let spd = self.orch.model_speed_snapshot();
        let used_s = focusdeck_core::types::format_compact_tokens(spd.context_tokens);
        let win_s = focusdeck_core::types::format_compact_tokens(spd.context_window);
        let ctx_col = if spd.context_pct >= 85 {
            p.danger_fg
        } else if spd.context_pct >= 60 {
            p.warning_fg
        } else {
            p.fg_subtle
        };
        let tps_lbl = if spd.is_live && spd.tps > 0.0 {
            format!("⚡ 输出 {:.1} tok/s", spd.tps)
        } else if spd.tps > 0.0 {
            format!("输出 {:.1} tok/s", spd.tps)
        } else {
            "输出 -- tok/s".into()
        };
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.spacing_mut().item_spacing.x = 7.0;
            ui.label(
                RichText::new(tps_lbl)
                    .monospace()
                    .color(if spd.is_live { p.accent_fg } else { p.fg_subtle })
                    .size(10.4),
            );
            ui.label(RichText::new("·").color(p.border_strong).size(10.4));
            ui.label(
                RichText::new(format!("上下文 {} / {} ({}%)", used_s, win_s, spd.context_pct))
                    .monospace()
                    .color(ctx_col)
                    .size(10.4),
            )
            .on_hover_text(format!(
                "当前活跃上下文：约 {} Token / 有效窗口 {} Token（{} 条活跃消息）",
                spd.context_tokens, spd.context_window, spd.active_messages
            ));
            if spd.cache_hit_pct > 0 {
                ui.label(RichText::new("·").color(p.border_strong).size(10.4));
                ui.label(
                    RichText::new(format!("缓存 {}%", spd.cache_hit_pct))
                        .monospace()
                        .color(p.success_fg)
                        .size(10.4),
                );
            }
            if spd.last_completion_tokens > 0 && ui.available_width() > 140.0 {
                ui.label(RichText::new("·").color(p.border_strong).size(10.4));
                ui.label(
                    RichText::new(format!(
                        "产出 {} tok · {:.1}s",
                        focusdeck_core::types::format_compact_tokens(spd.last_completion_tokens),
                        spd.last_duration_ms as f64 / 1000.0
                    ))
                    .monospace()
                    .color(p.fg_subtle)
                    .size(10.4),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                if spd.context_pct >= 60 {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("压缩上下文").color(p.warning_fg).size(10.2))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        let n = self.orch.store.soft_compact(focusdeck_core::types::COORDINATOR_SESSION_ID, 10);
                        self.set_toast(format!("已执行上下文软压：折叠 {} 条早期消息", n));
                    }
                } else if ui.available_width() > 120.0 {
                    ui.label(
                        RichText::new(format!("{} 条活跃对话", spd.active_messages))
                            .color(p.fg_subtle)
                            .size(10.2),
                    );
                }
            });
        });
    }
}
