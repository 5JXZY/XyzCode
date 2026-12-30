//! Split workspace container + Center-Left Chat <-> Raw Terminal dual-mode pane & XyzCode Composer.

use crate::i18n::tr;
use crate::state::{FocusDeckApp, LeftPaneMode, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary, chrome_pane_tab,
    hairline_divider, pill_badge, studio_text_input, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::types::{provider_presets, Task, COORDINATOR_SESSION_ID};

impl FocusDeckApp {
    /// Left ~52%: 36px Tab Strip + Borderless Chat Stream + XyzCode Composer
    /// Right ~48%: 36px Tab Strip ("All Changes") + Line-Numbered Diff + Inline Note Bubble
    pub(super) fn render_split_workspace(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        is_busy: bool,
        no_providers: bool,
        tasks: &[Task],
        l2_count: usize,
    ) {
        let total_w = ui.available_width();
        let total_h = ui.available_height();

        if !self.split_diff_open || total_w < 720.0 {
            self.render_chat_pane(ui, ctx, p, is_busy, no_providers, tasks, l2_count, total_w, total_h, false);
            return;
        }

        let seam_w = 5.0;
        let left_w = ((total_w - seam_w) * self.split_ratio.clamp(0.28, 0.76)).floor().max(280.0);
        let right_w = (total_w - left_w - seam_w).max(240.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // LEFT PANE: Chat <-> Raw Terminal Dual-Mode
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, total_h),
                egui::Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_size(Vec2::new(left_w, total_h));
                    ui.set_max_width(left_w);
                    self.render_chat_pane(ui, ctx, p, is_busy, no_providers, tasks, l2_count, left_w, total_h, true);
                },
            );

            // Draggable 5px Hit-Area Vertical Split Seam (renders crisp 1px hairline + ResizeHorizontal cursor!)
            let (seam_rect, seam_resp) = ui.allocate_exact_size(Vec2::new(seam_w, total_h), Sense::drag());
            if seam_resp.hovered() || seam_resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if seam_resp.dragged() && total_w > 400.0 {
                let dx = seam_resp.drag_delta().x;
                self.split_ratio = (self.split_ratio + dx / total_w).clamp(0.28, 0.76);
            }
            if seam_resp.drag_stopped() {
                self.save_ui_prefs();
            }
            let seam_col = if seam_resp.hovered() || seam_resp.dragged() {
                p.fg_subtle
            } else {
                p.divider
            };
            ui.painter().line_segment(
                [egui::pos2(seam_rect.center().x, seam_rect.top()), egui::pos2(seam_rect.center().x, seam_rect.bottom())],
                Stroke::new(if seam_resp.dragged() { 2.0_f32 } else { 1.0_f32 }, seam_col),
            );

            // RIGHT PANE: All Changes Diff Viewer
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, total_h),
                egui::Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_size(Vec2::new(right_w, total_h));
                    ui.set_max_width(right_w);
                    self.render_diff_pane(ui, ctx, p, right_w, total_h);
                },
            );
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_chat_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        is_busy: bool,
        no_providers: bool,
        tasks: &[Task],
        l2_count: usize,
        pane_w: f32,
        pane_h: f32,
        split_visible: bool,
    ) {
        // 36px Airy Pane Tab Strip (harmonized 14px outer radius matching Diff pane)
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 14, ne: if split_visible { 0 } else { 14 }, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.allocate_ui(Vec2::new((pane_w - 24.0).max(100.0), 26.0), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if !self.sidebar_open && btn_ghost(ui, p, "›").on_hover_text("展开侧栏").clicked() {
                            self.sidebar_open = true;
                            self.save_ui_prefs();
                        }
                        let lang = self.ui_lang;
                        if chrome_pane_tab(
                            ui,
                            p,
                            tr(lang, "tab.chat"),
                            Some(if is_busy { p.warning } else { p.success }),
                            self.left_pane_mode == LeftPaneMode::Chat,
                        ) {
                            self.left_pane_mode = LeftPaneMode::Chat;
                        }
                        if chrome_pane_tab(ui, p, tr(lang, "tab.term"), None, self.left_pane_mode == LeftPaneMode::Terminal) {
                            self.left_pane_mode = LeftPaneMode::Terminal;
                        }
                        if l2_count > 0
                            && chrome_pane_tab(ui, p, &format!("待拍板 ({})", l2_count), Some(p.orange), false)
                        {
                            self.tab = MainTab::Cockpit;
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if !self.inspector_open && btn_ghost(ui, p, "Git").on_hover_text("展开右侧 Git 与文件检查器").clicked() {
                                self.inspector_open = true;
                                self.save_ui_prefs();
                            }
                            if !split_visible && btn_ghost(ui, p, tr(lang, "tab.split")).on_hover_text("打开代码 Diff 与混合审阅分屏").clicked() {
                                self.split_diff_open = true;
                                self.save_ui_prefs();
                                if pane_w < 720.0 {
                                    self.set_toast("当前窗口宽度不足 720px，请拉宽窗口后查看右侧 Diff 与审阅分屏");
                                }
                            }
                            // Tactile macOS keycap badge for global Command Palette (`⌘P`)
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("⌘P").monospace().color(p.fg_muted).strong().size(10.2),
                                    )
                                    .fill(p.card)
                                    .stroke(Stroke::new(1.0_f32, p.border_strong))
                                    .corner_radius(CornerRadius::same(5)),
                                )
                                .on_hover_text("全局命令面板 (Ctrl+P · 快速检索所有功能)")
                                .clicked()
                            {
                                self.open_command_palette();
                            }
                            let tool_btn = if self.show_expert_strip {
                                ui.add(
                                    egui::Button::new(RichText::new(format!("{} ●", tr(lang, "tab.tools"))).color(p.accent_fg).strong().size(10.8))
                                        .fill(p.accent_surface)
                                        .stroke(Stroke::new(1.0_f32, p.accent_border))
                                        .corner_radius(CornerRadius::same(6)),
                                )
                            } else {
                                btn_ghost(ui, p, tr(lang, "tab.tools"))
                            };
                            if tool_btn
                                .on_hover_text("展开/收起专家工具栏（角色模式 / 规则 / 代码骨架）")
                                .clicked()
                            {
                                self.show_expert_strip = !self.show_expert_strip;
                            }
                            let side_resp = if self.show_side_drawer {
                                ui.add(
                                    egui::Button::new(
                                        RichText::new("关旁问")
                                            .color(Color32::WHITE)
                                            .strong()
                                            .size(11.0),
                                    )
                                    .fill(p.accent)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(6))
                                    .min_size(Vec2::new(0.0, 22.0)),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                            } else {
                                btn_ghost(ui, p, "/side")
                            };
                            if side_resp
                                .on_hover_text("临时旁白提问 (/side)：零污染不写入主会话历史")
                                .clicked()
                            {
                                self.show_side_drawer = !self.show_side_drawer;
                            }
                        });
                    });
                });
            });
        hairline_divider(ui, p);

        // P1-6: XyzCode Block Terminal inside the exact same Left Pane!
        if self.left_pane_mode == LeftPaneMode::Terminal {
            self.render_warp_terminal_pane(ui, ctx, p, pane_w, pane_h);
            return;
        }

        // Visible Desktop-Control Takeover Top Banner (cannot be missed when AI controls desktop!)
        let dt_active = self.orch.is_desktop_takeover_active();
        let dt_paused = self.orch.is_desktop_takeover_paused();
        let banner_h = if dt_active || dt_paused { 56.0 } else { 0.0 };
        if dt_active || dt_paused {
            Frame::NONE
                .fill(if dt_active { p.danger_surface } else { p.warning_surface })
                .inner_margin(Margin::symmetric(14, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let dot_col = if dt_active { p.danger } else { p.warning };
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 4.0, dot_col);
                        let msg = if dt_active {
                            "桌面接管运行中 · 密码库与系统安全中心已硬屏蔽"
                        } else {
                            "桌面接管已紧急暂停 · 所有键鼠与截屏调用已拦截"
                        };
                        ui.label(
                            RichText::new(msg)
                                .color(if dt_active { p.danger_fg } else { p.warning_fg })
                                .strong()
                                .size(11.4),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if dt_active {
                                let pause_btn = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("立即暂停接管")
                                                .color(Color32::WHITE)
                                                .strong()
                                                .size(11.2),
                                        )
                                        .fill(p.danger)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(7))
                                        .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if pause_btn.clicked() {
                                    self.orch.set_desktop_takeover_paused(true);
                                    self.set_toast("已立即暂停 AI 桌面接管");
                                }
                            } else {
                                let resume_btn = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("恢复桌面控制")
                                                .color(p.fg)
                                                .strong()
                                                .size(11.2),
                                        )
                                        .fill(p.card)
                                        .stroke(Stroke::new(1.0_f32, p.border_strong))
                                        .corner_radius(CornerRadius::same(7))
                                        .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if resume_btn.clicked() {
                                    self.orch.set_desktop_takeover_paused(false);
                                    self.set_toast("已恢复受保护桌面控制");
                                }
                            }
                        });
                    });
                });
            hairline_divider(ui, p);
        }

        // Inner padded chat stream + optional `/side` drawer + bottom-docked Minimalist Composer (zero SQLite per frame!)
        let active_msgs = self.frame_cache.active_msgs.clone();
        let all_msgs = self.frame_cache.all_msgs.clone();
        let archived_hidden_count = all_msgs.len().saturating_sub(active_msgs.len());
        let msgs = if self.show_archived_chat || active_msgs.is_empty() {
            all_msgs
        } else {
            active_msgs
        };
        let is_fresh_welcome = !is_busy && msgs.iter().all(|m| m.role != "user");

        let side_h = if self.show_side_drawer { 206.0 } else { 0.0 };
        let pii_h = if self.show_pii_popover { 74.0 } else { 0.0 };
        let pop_max = (pane_h - 320.0).clamp(180.0, 470.0);
        let pop_h = if self.show_composer_lenses {
            let extra: f32 = (if self.lens_popover_quick_compound { 38.0 } else { 0.0 })
                + (if self.lens_popover_ablation_line.is_some() { 26.0 } else { 0.0 });
            (436.0_f32 + extra).min(pop_max)
        } else if self.show_composer_vocab {
            let kit = self.orch.active_domain_vocab();
            let slot_cnt = kit.items_in_slot(self.vocab_active_slot).len();
            let rows = slot_cnt.div_ceil(2).max(1) as f32;
            let target_h: f32 = if kit.targets.is_empty() { 0.0 } else { 36.0 };
            (204.0_f32 + target_h + (rows * 62.0_f32).min(240.0)).min(pop_max)
        } else if self.show_composer_attach {
            38.0
        } else {
            0.0
        };
        let vocab_hint_h = if !self.show_composer_lenses
            && !self.show_composer_vocab
            && (self.vocab_undo_backup.is_some()
                || self.orch.detect_input_vernacular_upgrade(&self.chat_input).is_some())
        {
            46.0
        } else {
            0.0
        };
        let strip_h = if !self.show_composer_lenses && !self.show_composer_vocab && (!is_fresh_welcome || !self.chat_input.trim().is_empty()) {
            if self.chat_input.trim().chars().count() >= 6 { 64.0 } else { 40.0 }
        } else {
            0.0
        };
        let composer_h = 186.0 + pii_h + pop_h + strip_h + vocab_hint_h;
        let feed_h = (pane_h - 37.0 - banner_h - side_h - composer_h - 24.0).max(96.0);

        // Spacious centered editorial column when in single-pane focus mode (works at any resolution, 1080p -> 4K!)
        let pad_x: f32 = if !self.split_diff_open && pane_w > 800.0 {
            ((pane_w - 760.0) * 0.5).floor().max(18.0)
        } else {
            18.0
        };
        let col_w = (pane_w - pad_x * 2.0).max(200.0);

        let col_h = (pane_h - 37.0 - banner_h - 22.0).max(220.0);
        Frame::NONE
            .inner_margin(Margin { left: 0, right: 0, top: 12, bottom: 10 })
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(pane_w, col_h),
                    egui::Layout::left_to_right(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(pad_x);
                        ui.allocate_ui_with_layout(
                            Vec2::new(col_w, col_h),
                            egui::Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(col_w);
                                ui.set_max_width(col_w);

                let scroll_out = egui::ScrollArea::vertical()
                    .id_salt("xyz_chat_stream")
                    .auto_shrink([false, false])
                    .min_scrolled_height(feed_h)
                    .max_height(feed_h)
                    .stick_to_bottom(self.chat_scroll_pinned_bottom && (msgs.len() > 1 || is_busy))
                    .show(ui, |ui| {
                        // Progressive Disclosure: Expert Role/Rules/RepoMap Strip is hidden by default until user clicks `工具`!
                        if self.show_expert_strip || self.show_intent_launchpad {
                        let resolved_prof = self.orch.resolved_profession();
                        let is_eng_domain = resolved_prof.domain == focusdeck_core::professions::ProfessionDomain::Engineering;
                        let active_role = self.orch.active_role_mode();
                        let role_modes = self.orch.list_role_modes();
                        let active_slot_idx = self.orch.active_prof_role_slot_idx();
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let lp_btn = ui.add(
                                egui::Button::new(
                                    RichText::new(format!("✨ {}", resolved_prof.domain.short_tag()))
                                        .color(if self.show_intent_launchpad { Color32::WHITE } else { p.accent_fg })
                                        .strong()
                                        .size(10.6),
                                )
                                .fill(if self.show_intent_launchpad { p.accent } else { p.accent_surface })
                                .stroke(Stroke::new(1.0_f32, p.accent_border))
                                .corner_radius(CornerRadius::same(7)),
                            );
                            if lp_btn
                                .on_hover_text(format!("当前工作台：{} — 点击打开「你想做什么？」全职业读心启动台 (/intent)", resolved_prof.name))
                                .clicked()
                            {
                                self.show_intent_launchpad = !self.show_intent_launchpad;
                            }
                            Frame::NONE
                                .fill(p.tab_strip)
                                .corner_radius(CornerRadius::same(8))
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .inner_margin(Margin::symmetric(3, 2))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        if is_eng_domain {
                                            for rm in role_modes.iter().take(5) {
                                                let is_cur = rm.id == active_role.id;
                                                let btn = ui.add(
                                                    egui::Button::new(
                                                        RichText::new(&rm.short_tag)
                                                            .color(if is_cur { Color32::WHITE } else { p.fg_muted })
                                                            .strong()
                                                            .size(10.6),
                                                    )
                                                    .fill(if is_cur { p.accent } else { Color32::TRANSPARENT })
                                                    .stroke(Stroke::NONE)
                                                    .corner_radius(CornerRadius::same(6)),
                                                );
                                                if btn.on_hover_text(format!("{} — {}", rm.name, rm.tagline)).clicked() && !is_cur {
                                                    if let Ok(m) = self.orch.set_active_role_mode(&rm.id) {
                                                        self.set_toast(format!("已切换角色模式：{} ({})", m.name, m.tagline));
                                                    }
                                                }
                                            }
                                        } else {
                                            for (s_idx, (s_lbl, s_dir)) in resolved_prof.role_slots.iter().take(5).enumerate() {
                                                let is_cur = s_idx == active_slot_idx;
                                                let btn = ui.add(
                                                    egui::Button::new(
                                                        RichText::new(s_lbl)
                                                            .color(if is_cur { Color32::WHITE } else { p.fg_muted })
                                                            .strong()
                                                            .size(10.6),
                                                    )
                                                    .fill(if is_cur { p.accent } else { Color32::TRANSPARENT })
                                                    .stroke(Stroke::NONE)
                                                    .corner_radius(CornerRadius::same(6)),
                                                );
                                                if btn.on_hover_text(s_dir).clicked() && !is_cur {
                                                    self.orch.set_active_prof_role_slot_idx(s_idx);
                                                    self.set_toast(format!("{} · 已切换阶段焦点：{}", resolved_prof.name, s_lbl));
                                                }
                                            }
                                        }
                                    });
                                });

                            // P0-2 Project Rules live count pill
                            let rule_lbl = format!("规则 {}/{}", self.rules_report.active_count, self.rules_report.discovered.len());
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(&rule_lbl).color(p.fg_muted).size(10.6))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(6)),
                                )
                                .on_hover_text("自动兼容 AGENTS.md / .cursorrules / .xyzcode/rules，点击查看与配置")
                                .clicked()
                            {
                                self.rules_report = self.orch.evaluate_workspace_rules(&[]);
                                self.tab = MainTab::Gateway;
                            }

                            // P2-8 Pure-Rust RepoMap toggle
                            let rmap_on = self.orch.repo_map_attached();
                            let rmap_btn = ui.add(
                                egui::Button::new(
                                    RichText::new(if rmap_on { "骨架 ✓" } else { "骨架" })
                                        .color(if rmap_on { p.accent_fg } else { p.fg_muted })
                                        .size(10.6),
                                )
                                .fill(if rmap_on { p.accent_surface } else { Color32::TRANSPARENT })
                                .stroke(if rmap_on { Stroke::new(1.0_f32, p.accent_border) } else { Stroke::NONE })
                                .corner_radius(CornerRadius::same(6)),
                            );
                            if rmap_btn
                                .on_hover_text("P2-8 纯 Rust 零依赖 RepoMap 代码骨架：点击开启/关闭自动附带，/repomap 预览")
                                .clicked()
                            {
                                let next = !rmap_on;
                                self.orch.set_repo_map_attached(next);
                                if next {
                                    let rm = self.orch.build_workspace_repo_map();
                                    self.set_toast(format!(
                                        "已挂载 RepoMap 骨架：{} 文件 / {} 符号 (~{} tok)",
                                        rm.files_included, rm.symbols_extracted, rm.estimated_tokens
                                    ));
                                } else {
                                    self.set_toast("已取消自动附带 RepoMap 骨架");
                                }
                            }
                        });
                        ui.add_space(6.0);
                        } // end `show_expert_strip` progressive disclosure

                        // Active Boomerang Pipeline Step Strip (when a multi-stage handoff chain is running)
                        if let Some(boom) = self.orch.active_boomerang_pipeline() {
                            if !boom.is_finished() {
                                ui.add_space(4.0);
                                Frame::NONE
                                    .fill(p.card_elevated)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, p.accent))
                                    .inner_margin(Margin::symmetric(9, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            pill_badge(ui, p, "Boomerang", Tone::Brand);
                                            for (idx, st) in boom.steps.iter().enumerate() {
                                                let tone = if st.completed {
                                                    Tone::Success
                                                } else if idx == boom.current_idx {
                                                    Tone::Orange
                                                } else {
                                                    Tone::Neutral
                                                };
                                                pill_badge(ui, p, &format!("{}.{}", idx + 1, st.mode_id), tone);
                                            }
                                            if btn_primary(ui, p, "发送本棒").clicked() && !is_busy {
                                                if let Some(prompt) = boom.build_current_prompt() {
                                                    self.send_chat_async(prompt, ctx);
                                                }
                                            }
                                            if btn_secondary(ui, p, "交接下一棒").clicked() {
                                                let last_msg = self
                                                    .orch
                                                    .store
                                                    .list_messages(COORDINATOR_SESSION_ID, true, 4)
                                                    .into_iter()
                                                    .rev()
                                                    .find(|m| m.role == "assistant")
                                                    .map(|m| m.content)
                                                    .unwrap_or_else(|| "本棒已完成".into());
                                                if let Ok(Some(next_b)) = self.orch.advance_boomerang_pipeline(&last_msg) {
                                                    if next_b.is_finished() {
                                                        self.set_toast("Boomerang 接力流水线已全部圆满完成！");
                                                    } else if let Some(ns) = next_b.current_step() {
                                                        self.set_toast(format!("已交接至第 {} 棒：{}（权限锁已自动切换）", next_b.current_idx + 1, ns.label));
                                                    }
                                                }
                                            }
                                            if btn_ghost(ui, p, "×").clicked() {
                                                self.orch.clear_boomerang_pipeline();
                                            }
                                        });
                                    });
                            }
                        }
                        ui.add_space(8.0);

                        // Serene, Spacious Editorial Welcome Hero on fresh Turn 0 (zero visual bloat!)
                        if is_fresh_welcome {
                            let lang = self.ui_lang;
                            let top_pad = if self.show_composer_lenses || self.show_composer_vocab {
                                8.0
                            } else if no_providers && self.show_byok_quick_form {
                                14.0
                            } else {
                                ((feed_h - 330.0) * 0.36).clamp(18.0, 108.0)
                            };
                            ui.add_space(top_pad);
                            ui.vertical_centered(|ui| {
                                let active_logo = if self.dark_mode {
                                    self.logo_dark_tex.as_ref().or(self.logo_light_tex.as_ref())
                                } else {
                                    self.logo_light_tex.as_ref().or(self.logo_dark_tex.as_ref())
                                };
                                if let Some(tex) = active_logo {
                                    ui.add(
                                        egui::Image::new(tex)
                                            .fit_to_exact_size(Vec2::splat(44.0))
                                            .corner_radius(CornerRadius::same(12)),
                                    );
                                    ui.add_space(12.0);
                                }
                                ui.label(
                                    RichText::new(lang.time_greeting())
                                        .color(p.fg)
                                        .strong()
                                        .size(22.0),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(tr(lang, "hero.sub"))
                                        .color(p.fg_muted)
                                        .size(12.2),
                                );
                                ui.add_space(10.0);
                                // Quiet 1-line Steward, Profession & Appearance Status Pill
                                let cur_prof = self.orch.resolved_profession();
                                let mode_zh = if self.orch.mode() == focusdeck_core::types::InteractionMode::Steward {
                                    tr(lang, "comp.steward").trim_end_matches(" ▾")
                                } else {
                                    tr(lang, "comp.direct").trim_end_matches(" ▾")
                                };
                                ui.horizontal(|ui| {
                                    ui.add_space(((col_w - 340.0).max(0.0)) * 0.5);
                                    if btn_ghost(ui, p, &format!("{} · {}", mode_zh, cur_prof.name))
                                        .on_hover_text("点击切换 27 种职业场景与工作台")
                                        .clicked()
                                    {
                                        self.show_intent_launchpad = true;
                                    }
                                    if btn_ghost(
                                        ui,
                                        p,
                                        &format!("{} · {}", lang.short_badge(), self.theme_preset.name(lang)),
                                    )
                                    .on_hover_text("一键切换 5 国语言与 5 套精选配色")
                                    .clicked()
                                    {
                                        self.show_appearance_popover = !self.show_appearance_popover;
                                    }
                                    if l2_count > 0 {
                                        if btn_accent(ui, p, &format!("● {} 项待拍板 →", l2_count))
                                            .on_hover_text("前往专注拍板台集中验收交付")
                                            .clicked()
                                        {
                                            self.tab = MainTab::Cockpit;
                                        }
                                    } else {
                                        pill_badge(ui, p, tr(lang, "hero.zero_pending"), Tone::Success);
                                    }
                                });
                            });
                            ui.add_space(14.0);

                            // Pet SQLite Memory Soul Relay Card (shows on fresh session whenever SQLite remembers prior progress!)
                            let pet_relay = self.frame_cache.pet_relay.clone();
                            let pet_nick = self.frame_cache.comp_state.nickname.clone();
                            let pet_mode = self.frame_cache.pet_delegation;
                            if pet_relay.has_history && !self.pet_relay_dismissed {
                                Frame::NONE
                                    .fill(p.card)
                                    .corner_radius(CornerRadius::same(12))
                                    .stroke(Stroke::new(1.0_f32, p.accent_border))
                                    .inner_margin(Margin::symmetric(13, 9))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.allocate_ui(Vec2::new(ui.available_width(), 26.0), |ui| {
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                if btn_ghost(ui, p, "×")
                                                    .on_hover_text("暂收记忆接力条")
                                                    .clicked()
                                                {
                                                    self.pet_relay_dismissed = true;
                                                }
                                                if btn_ghost(ui, p, pet_mode.short_label())
                                                    .on_hover_text(format!("宠物拍板委托档位（点击前往拍板台切换）：{}", pet_mode.desc()))
                                                    .clicked()
                                                {
                                                    self.tab = MainTab::Cockpit;
                                                }
                                                if btn_primary(ui, p, "▶ 继续上次")
                                                    .on_hover_text("自动携带 SQLite 上次进度与个人红线继续推进")
                                                    .clicked()
                                                {
                                                    self.chat_input = pet_relay.continue_prompt.clone();
                                                }
                                                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    pill_badge(
                                                        ui,
                                                        p,
                                                        &format!("🐾 {} · SQLite", pet_nick),
                                                        Tone::Brand,
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&pet_relay.relay_summary_line)
                                                                .color(p.fg)
                                                                .strong()
                                                                .size(11.3),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(&pet_relay.relay_summary_line);
                                                });
                                            });
                                        });
                                        if !pet_relay.frequent_phrases.is_empty() {
                                            ui.add_space(6.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                                ui.label(
                                                    RichText::new("你常说：")
                                                        .color(p.fg_subtle)
                                                        .size(10.6),
                                                );
                                                for ph in &pet_relay.frequent_phrases {
                                                    let lbl = if ph.count >= 2 {
                                                        format!("{} ({})", ph.text, ph.count)
                                                    } else {
                                                        ph.text.clone()
                                                    };
                                                    let chip = ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new(&lbl)
                                                                    .color(p.fg_muted)
                                                                    .size(10.6),
                                                            )
                                                            .fill(p.tab_strip)
                                                            .stroke(Stroke::new(1.0_f32, p.border))
                                                            .corner_radius(CornerRadius::same(6)),
                                                        )
                                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                        .on_hover_text("点击填入；发出时宠物自动附带 SQLite 防失忆上下文");
                                                    if chip.clicked() {
                                                        self.chat_input = ph.text.clone();
                                                    }
                                                }
                                            });
                                        }
                                    });
                                ui.add_space(12.0);
                            }

                            // 3 Equal-Height Calm Starter Cards
                            let starters = [
                                (
                                    tr(lang, "starter.arch.t"),
                                    tr(lang, "starter.arch.d"),
                                    "starter_arch",
                                ),
                                (
                                    tr(lang, "starter.review.t"),
                                    tr(lang, "starter.review.d"),
                                    "starter_review",
                                ),
                                (
                                    tr(lang, "starter.intent.t"),
                                    tr(lang, "starter.intent.d"),
                                    "starter_intent",
                                ),
                            ];
                            ui.columns(3, |cols| {
                                for (idx, (title, desc, action)) in starters.iter().enumerate() {
                                    let card = Frame::NONE
                                        .fill(p.card)
                                        .corner_radius(CornerRadius::same(12))
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .inner_margin(Margin::symmetric(14, 12))
                                        .show(&mut cols[idx], |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.set_min_height(56.0);
                                            ui.label(RichText::new(*title).color(p.fg).strong().size(12.8));
                                            ui.add_space(5.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(*desc).color(p.fg_muted).size(11.1),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    let resp = card
                                        .response
                                        .interact(Sense::click())
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    let hov_t = cols[idx].ctx().animate_bool_with_time(resp.id.with("sh"), resp.hovered(), 0.14);
                                    if hov_t > 0.01 {
                                        cols[idx].painter().rect_stroke(
                                            card.response.rect,
                                            CornerRadius::same(12),
                                            Stroke::new(
                                                1.2_f32,
                                                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), (hov_t * 210.0) as u8),
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                        cols[idx].painter().text(
                                            egui::pos2(card.response.rect.right() - 12.0, card.response.rect.top() + 18.0),
                                            egui::Align2::RIGHT_CENTER,
                                            "→",
                                            egui::FontId::proportional(12.0),
                                            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), (hov_t * 235.0) as u8),
                                        );
                                    }
                                    if resp.clicked() {
                                        match *action {
                                            "starter_arch" => {
                                                self.chat_input = "请帮我快速梳理当前工作区的核心架构、关键模块职责与入口文件。".into();
                                            }
                                            "starter_review" => {
                                                self.split_diff_open = true;
                                                self.show_hybrid_review_pane = true;
                                                self.latest_review_snap = Some(self.orch.run_hybrid_workspace_review());
                                                self.save_ui_prefs();
                                                if pane_w < 720.0 {
                                                    self.set_toast("混合审阅已完成；当前窗口宽度不足 720px，请拉宽窗口查看右侧审阅台");
                                                }
                                            }
                                            _ => {
                                                self.show_intent_launchpad = true;
                                            }
                                        }
                                    }
                                }
                            });
                            ui.add_space(12.0);

                            // Gentle, dismissible 3-Step Quick-Start Guide Strip (disappears once completed or dismissed!)
                            let s1_done = !no_providers || !self.selected_cli.is_empty();
                            let s2_done = !self.chat_input.trim().is_empty() || self.orch.profession_id() != "fullstack";
                            let s3_done = self.visited_cockpit_once;
                            let all_done = s1_done && s2_done && s3_done;
                            if !self.guide_dismissed && !all_done {
                                Frame::NONE
                                    .fill(p.tab_strip)
                                    .corner_radius(CornerRadius::same(10))
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .inner_margin(Margin::symmetric(12, 7))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                            ui.label(
                                                RichText::new(tr(lang, "guide.title"))
                                                    .color(p.fg_subtle)
                                                    .strong()
                                                    .size(10.8),
                                            );
                                            let steps = [
                                                (s1_done, tr(lang, "guide.step1"), 1u8),
                                                (s2_done, tr(lang, "guide.step2"), 2u8),
                                                (s3_done, tr(lang, "guide.step3"), 3u8),
                                            ];
                                            for (done, label, idx) in steps {
                                                let prefix = if done { "✓ " } else { "○ " };
                                                let r = ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(format!("{}{}", prefix, label))
                                                                .color(if done { p.success_fg } else { p.fg_muted })
                                                                .size(10.8),
                                                        )
                                                        .fill(if done { p.success_surface } else { p.card })
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            if done { p.success.gamma_multiply(0.35) } else { p.border },
                                                        ))
                                                        .corner_radius(CornerRadius::same(6)),
                                                    )
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                if r.clicked() {
                                                    match idx {
                                                        1 => self.show_byok_quick_form = true,
                                                        2 => self.show_intent_launchpad = true,
                                                        _ => {
                                                            self.visited_cockpit_once = true;
                                                            self.tab = MainTab::Cockpit;
                                                        }
                                                    }
                                                }
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                if btn_ghost(ui, p, "×")
                                                    .on_hover_text("收起新手引导")
                                                    .clicked()
                                                {
                                                    self.guide_dismissed = true;
                                                    let _ = self.orch.store.set_meta("ui_guide_dismissed", "1");
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(10.0);
                            }
                        }

                        // Framed whisper BYOK / Auto-Detected Local Source bar (zero-friction TTFV!)
                        if no_providers && self.selected_cli.is_empty() {
                            let ready_first = self.startup_ready_sources.first().cloned();
                            if !self.show_byok_quick_form {
                                Frame::NONE
                                    .fill(if ready_first.is_some() { p.accent_surface } else { p.tab_strip })
                                    .corner_radius(CornerRadius::same(10))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if ready_first.is_some() { p.accent_border } else { p.border },
                                    ))
                                    .inner_margin(Margin::symmetric(12, 7))
                                    .show(ui, |ui| {
                                        ui.allocate_ui(Vec2::new(ui.available_width(), 24.0), |ui| {
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                if btn_ghost(ui, p, tr(self.ui_lang, "byok.more_models")).clicked() {
                                                    self.tab = MainTab::Providers;
                                                }
                                                if btn_secondary(ui, p, tr(self.ui_lang, "byok.quick_key")).clicked() {
                                                    self.show_byok_quick_form = true;
                                                }
                                                if let Some((ref src_kind, ref src_lbl)) = ready_first {
                                                    if btn_primary(ui, p, "一键启用").clicked() {
                                                        if src_kind == "env" {
                                                            match self.orch.import_env_providers() {
                                                                Ok(list) if !list.is_empty() => {
                                                                    self.set_toast(format!("已自动导入并启用：{}", list.join("、")));
                                                                    if let Some(pending) = self.pending_send_after_key.take() {
                                                                        self.send_chat_async(pending, ctx);
                                                                    }
                                                                }
                                                                Ok(_) => self.set_toast("未检测到有效环境变量 Key，请手动填入"),
                                                                Err(e) => self.set_toast(format!("自动导入失败: {}", e)),
                                                            }
                                                        } else if let Some(cli_id) = src_kind.strip_prefix("cli:") {
                                                            self.selected_cli = cli_id.to_string();
                                                            self.set_toast(format!("已一键启用本机 CLI 引擎：{}", src_lbl));
                                                            if let Some(pending) = self.pending_send_after_key.take() {
                                                                self.send_chat_async(pending, ctx);
                                                            }
                                                        }
                                                    }
                                                }
                                                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                                    ui.painter().circle_filled(
                                                        dr.center(),
                                                        3.0,
                                                        if ready_first.is_some() { p.success } else { p.warning },
                                                    );
                                                    let msg_txt = if let Some((_, ref lbl)) = ready_first {
                                                        format!("检测到本机已就绪：{} · 点右侧一键启用", lbl)
                                                    } else {
                                                        tr(self.ui_lang, "byok.no_key").into()
                                                    };
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&msg_txt)
                                                                .color(if ready_first.is_some() { p.fg } else { p.fg_muted })
                                                                .size(11.4),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(msg_txt);
                                                });
                                            });
                                        });
                                    });
                                ui.add_space(8.0);
                            } else {
                                Frame::NONE
                                    .fill(p.card)
                                    .corner_radius(CornerRadius::same(10))
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .inner_margin(Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                let title_lbl = if self.pending_send_after_key.is_some() {
                                                    "已暂存你的问题 · 连接模型后将自动发出"
                                                } else {
                                                    "快捷连接主力模型 (BYOK)"
                                                };
                                                ui.label(RichText::new(title_lbl).color(p.fg).strong().size(12.2));
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    if btn_ghost(ui, p, "收起").clicked() {
                                                        self.show_byok_quick_form = false;
                                                    }
                                                    if btn_ghost(ui, p, "更多模型 →").clicked() {
                                                        self.tab = MainTab::Providers;
                                                    }
                                                });
                                            });
                                            ui.add_space(6.0);
                                            let presets = provider_presets();
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                                                for (i, pr) in presets.iter().take(5).enumerate() {
                                                    let active = self.ob_preset_idx == i;
                                                    let short_name = match pr.name {
                                                        "Google Gemini" => "Gemini",
                                                        other => other,
                                                    };
                                                    let r = if active {
                                                        btn_primary(ui, p, short_name)
                                                    } else {
                                                        btn_secondary(ui, p, short_name)
                                                    };
                                                    if r.clicked() {
                                                        self.ob_preset_idx = i;
                                                    }
                                                }
                                            });
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                let pr = &presets[self.ob_preset_idx];
                                                let hint = if pr.requires_key { "粘贴 API Key (sk-...)" } else { "Ollama 离线可直接激活" };
                                                studio_text_input(ui, p, &mut self.ob_api_key, hint, true, (ui.available_width() - 82.0).max(120.0));
                                                let ok = !pr.requires_key || !self.ob_api_key.trim().is_empty();
                                                if btn_primary_kbd(ui, p, "激活", None, ok).clicked() && ok {
                                                    let _ = self.orch.save_provider(
                                                        pr.kind,
                                                        pr.name.into(),
                                                        pr.base_url.into(),
                                                        self.ob_api_key.clone(),
                                                        pr.default_model.into(),
                                                        pr.fast_model.into(),
                                                        true,
                                                    );
                                                    self.ob_api_key.clear();
                                                    self.show_byok_quick_form = false;
                                                    self.set_toast(format!("已激活 {} ({})", pr.name, pr.default_model));
                                                    if let Some(pending) = self.pending_send_after_key.take() {
                                                        self.chat_input.clear();
                                                        self.send_chat_async(pending, ctx);
                                                    }
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(12.0);
                            }
                        }

                        if !is_fresh_welcome {
                            self.render_chat_message_stream(ui, ctx, p, is_busy, &msgs, archived_hidden_count, tasks);
                        }
                    });

                // Smart Scroll-Lock & Quiet `↓ 回到最新` Jump Pill
                let max_scroll_y = (scroll_out.content_size.y - scroll_out.inner_rect.height()).max(0.0);
                let dist_from_bottom = max_scroll_y - scroll_out.state.offset.y;
                if max_scroll_y > 40.0 {
                    if dist_from_bottom > 56.0 {
                        self.chat_scroll_pinned_bottom = false;
                    } else if dist_from_bottom <= 16.0 {
                        self.chat_scroll_pinned_bottom = true;
                    }
                } else {
                    self.chat_scroll_pinned_bottom = true;
                }
                if !self.chat_scroll_pinned_bottom && !is_fresh_welcome {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_secondary(ui, p, "↓ 回到最新").clicked() {
                                self.chat_scroll_pinned_bottom = true;
                            }
                        });
                    });
                }

                ui.add_space(6.0);

                self.render_chat_composer_area(ui, ctx, p, is_busy, is_fresh_welcome);
                    });
                });
            });
    }

}
