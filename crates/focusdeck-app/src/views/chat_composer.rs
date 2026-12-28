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
        let show_lens_strip = (!unapplied_sugs.is_empty() || lens_guidance.compound_candidate.is_some())
            && self.lens_hint_dismissed_key != hint_key
            && (has_draft_text || !is_fresh_welcome);

        // Progressive Disclosure: show Mind-Read "猜你下一招" ONLY when lens strip isn't occupying the single slot!
        if !show_lens_strip && (!is_fresh_welcome || has_draft_text) {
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

        // Collapsible Execution Tuning Popover Strip (toggled by `调参 ▾`)
        if self.show_composer_params {
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                        let cur_spec = self.orch.default_compute_spec();
                        let compact_prof = match cur_spec.profile {
                            ComputeProfile::FsDirect => "算力: L0 直连",
                            ComputeProfile::LocalShell => "算力: L1 终端",
                            ComputeProfile::IsolatedWorktree => "算力: L2 隔离",
                            ComputeProfile::RemoteSshGpu => "算力: L3 远端",
                        };
                        if btn_ghost(ui, p, &format!("{} ▾", compact_prof)).clicked() {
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

                        let cur_effort = self.orch.reasoning_effort();
                        if btn_ghost(ui, p, &format!("推理: {} ▾", cur_effort.label())).clicked() {
                            let next_eff = cur_effort.next();
                            let _ = self.orch.set_reasoning_effort(next_eff);
                            self.set_toast(format!("推理深度已切换为：{}", next_eff.label()));
                        }

                        let pii_on = self.orch.pii_shield_enabled();
                        if btn_ghost(ui, p, if pii_on { "隐私脱敏: 开 ●" } else { "隐私脱敏: 关" }).clicked() {
                            self.show_pii_popover = !self.show_pii_popover;
                        }

                        let cur_steps = self.orch.max_agent_steps();
                        if btn_ghost(ui, p, &format!("最大步数: {} ▾", cur_steps)).clicked() {
                            let next_steps = match cur_steps {
                                0..=15 => 25,
                                16..=25 => 40,
                                26..=40 => 60,
                                _ => 15,
                            };
                            let _ = self.orch.set_max_agent_steps(next_steps);
                            self.set_toast(format!("每轮最大自主步数已设为：{} 步", next_steps));
                        }
                    });
                    ui.add_space(5.0);
                    hairline_divider(ui, p);
                    ui.add_space(5.0);
                    let lens_st = self.orch.active_cognitive_lenses();
                    let custom_lenses = self.orch.list_custom_lenses();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        ui.label(RichText::new("思维透镜:").color(p.fg_subtle).size(10.8));
                        for l in focusdeck_core::cognitive_lens::builtin_cognitive_lenses() {
                            let is_active = lens_st.turn_lens.as_deref() == Some(l.id)
                                || lens_st.base_lens.as_deref() == Some(l.id);
                            let r = if is_active {
                                btn_accent(ui, p, l.name)
                            } else {
                                btn_ghost(ui, p, l.name)
                            };
                            if r.on_hover_text(format!("{} — {}", l.motto, l.when_to_use)).clicked() {
                                let next = if lens_st.turn_lens.as_deref() == Some(l.id) {
                                    None
                                } else {
                                    Some(l.id)
                                };
                                let _ = self.orch.set_turn_cognitive_lens(next);
                                self.set_toast(if next.is_some() {
                                    format!("已启用本轮思维透镜：{}（{}）", l.name, l.motto)
                                } else {
                                    "已取消本轮思维透镜".into()
                                });
                            }
                        }
                        for cl in &custom_lenses {
                            let is_active = lens_st.turn_lens.as_deref() == Some(cl.id.as_str())
                                || lens_st.base_lens.as_deref() == Some(cl.id.as_str());
                            let r = if is_active {
                                btn_accent(ui, p, &cl.name)
                            } else {
                                btn_ghost(ui, p, &cl.name)
                            };
                            if r.on_hover_text(&cl.motto).clicked() {
                                let next = if lens_st.turn_lens.as_deref() == Some(cl.id.as_str()) {
                                    None
                                } else {
                                    Some(cl.id.as_str())
                                };
                                let _ = self.orch.set_turn_cognitive_lens(next);
                                self.set_toast(if next.is_some() {
                                    format!("已启用自定义透镜：{}", cl.name)
                                } else {
                                    "已取消本轮思维透镜".into()
                                });
                            }
                        }
                        if btn_ghost(ui, p, "图鉴与消融 →").clicked() {
                            self.show_composer_params = false;
                            self.tab = MainTab::Bank;
                            self.bank_show_lenses = true;
                            self.bank_show_epistemic = false;
                        }
                    });
                });
            ui.add_space(4.0);
        }

        // L0 Zero-Token Real-Time Cognitive Lens Suggestion Strip (single slot above composer!)
        if show_lens_strip {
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
        Frame::NONE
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
                                self.show_composer_params = false;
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
                            .map(|x| truncate_chars(&x.default_model, 16))
                            .unwrap_or_else(|| "选择模型".into());
                        let active_prov_id = active_prov.map(|x| x.id.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_salt("xyz_model_combo")
                            .width(118.0)
                            .selected_text(
                                RichText::new(if self.selected_cli.is_empty() {
                                    active_model
                                } else {
                                    format!("CLI:{}", self.selected_cli)
                                })
                                .color(p.fg)
                                .size(11.4),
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

                        // 3. Real-Time / Last-Turn TPS & Context Telemetry right beside the Model Switcher!
                        let spd = self.orch.model_speed_snapshot();
                        let tps_text = if spd.is_live && spd.tps > 0.0 {
                            format!("⚡ {:.1} tok/s · {}%", spd.tps, spd.context_pct)
                        } else if spd.tps > 0.0 {
                            format!("{:.1} tok/s · {}%", spd.tps, spd.context_pct)
                        } else {
                            format!("-- tok/s · {}%", spd.context_pct)
                        };
                        let tps_color = if spd.is_live { p.accent_fg } else { p.fg_subtle };
                        ui.label(RichText::new(tps_text).monospace().color(tps_color).size(10.6))
                            .on_hover_text(format!(
                                "实时模型吞吐 (TPS) 与上下文水位\n输出速度: {:.1} tok/s · 上轮产出: {} tok · 耗时: {:.2}s\n提示词缓存命中: {}% · 上下文水位: {}%",
                                spd.tps,
                                spd.last_completion_tokens,
                                spd.last_duration_ms as f64 / 1000.0,
                                spd.cache_hit_pct,
                                spd.context_pct
                            ));

                        // Quiet active cognitive lens badge (ONLY visible when active!)
                        let active_lens = self.orch.active_cognitive_lenses();
                        let custom_ls = self.orch.list_custom_lenses();
                        if let Some(ref tid) = active_lens.turn_lens {
                            if let Some((_, name, motto, _)) =
                                focusdeck_core::cognitive_lens::resolve_any_lens(tid, &custom_ls)
                            {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!("✦ {} ×", name))
                                                .color(p.accent_fg)
                                                .size(10.6),
                                        )
                                        .fill(p.accent_surface)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(6)),
                                    )
                                    .on_hover_text(format!("本轮思维透镜：{}（点击取消）", motto))
                                    .clicked()
                                {
                                    let _ = self.orch.set_turn_cognitive_lens(None);
                                    self.set_toast("已取消本轮思维透镜");
                                }
                            }
                        }

                        // Bottom-Right: Send CTA + quiet Params + Mode toggle
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let has_text = !self.chat_input.trim().is_empty();
                            if is_busy {
                                if btn_secondary(ui, p, "■ 停止")
                                    .on_hover_text("立即安全中止当前流式生成与工具循环，保留已输出内容")
                                    .clicked()
                                {
                                    self.orch.cancel_coordinator_turn();
                                    self.set_toast("已发送停止信号，正在安全收尾本轮生成…");
                                }
                                let steer_cnt = self.orch.pending_steer_count();
                                let steer_lbl = if steer_cnt > 0 {
                                    format!("插话 ({})", steer_cnt)
                                } else {
                                    "插话 Steer".into()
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
                                if btn_secondary(ui, p, "预排 +1")
                                    .on_hover_text("不等本轮结束，挂入本轮绿灯后的自动连招队列")
                                    .clicked()
                                    && has_text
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

                            // Quiet `调参 ▾` toggle
                            let pii_on = self.orch.pii_shield_enabled();
                            let params_lbl = if pii_on { "调参 ●" } else { "调参 ▾" };
                            let params_btn = ui.add(
                                egui::Button::new(
                                    RichText::new(params_lbl)
                                        .color(if self.show_composer_params || pii_on { p.accent_fg } else { p.fg_muted })
                                        .size(11.0),
                                )
                                .fill(if self.show_composer_params { p.accent_surface } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            );
                            if params_btn
                                .on_hover_text("展开执行参数与 9 大思维透镜（算力 / 推理 / 脱敏 / 步数 / 思维法）")
                                .clicked()
                            {
                                self.show_composer_params = !self.show_composer_params;
                                if self.show_composer_params {
                                    self.show_composer_attach = false;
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
                        });
                    });
                });
            });
    }
}
