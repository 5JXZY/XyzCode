//! Split workspace container + Center-Left Chat <-> Raw Terminal dual-mode pane & Orca Composer.

use crate::state::{FocusDeckApp, InspectorTab, LeftPaneMode, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary, btn_stable_busy,
    extract_file_line_refs, hairline_divider, orca_icon_action, orca_pane_tab,
    orca_send_circle_btn, orca_user_bubble, orca_worker_update_card, paint_orca_spinner,
    pill_badge, rich_markdown_block, studio_text_input, truncate_chars, NavIcon, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::context_bank::BankCategory;
use focusdeck_core::oracle::{MoveCondition, MoveStatus};
use focusdeck_core::tools::{
    desktop::{paste_clipboard_image_attachment, reveal_in_file_manager, run_desktop_screenshot},
    load_image_attachment,
};
use focusdeck_core::types::{
    provider_presets, ComputeProfile, ComputeSpec, InteractionMode, PlanStep, Task, TaskStatus,
    COORDINATOR_SESSION_ID,
};

impl FocusDeckApp {    /// Left ~52%: 36px Tab Strip + Borderless Chat Stream + Orca Composer
    /// Right ~48%: 36px Tab Strip ("All Changes") + Line-Numbered Diff + Inline Note Bubble
    pub(super) fn render_orca_split_workspace(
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
            self.render_orca_chat_pane(ui, ctx, p, is_busy, no_providers, tasks, l2_count, total_w, total_h);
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
                    self.render_orca_chat_pane(ui, ctx, p, is_busy, no_providers, tasks, l2_count, left_w, total_h);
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
                    self.render_orca_diff_pane(ui, ctx, p, right_w, total_h);
                },
            );
        });
    }

    pub(super) fn render_orca_chat_pane(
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
    ) {
        // 36px Airy Pane Tab Strip (harmonized 14px outer radius matching Diff pane)
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 14, ne: if self.split_diff_open { 0 } else { 14 }, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.allocate_ui(Vec2::new((pane_w - 20.0).max(100.0), 26.0), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if !self.sidebar_open && btn_ghost(ui, p, "›").on_hover_text("展开侧栏").clicked() {
                            self.sidebar_open = true;
                        }
                        if orca_pane_tab(
                            ui,
                            p,
                            "常驻管家",
                            Some(if is_busy { p.warning } else { p.success }),
                            self.left_pane_mode == LeftPaneMode::Chat,
                        ) {
                            self.left_pane_mode = LeftPaneMode::Chat;
                        }
                        if orca_pane_tab(ui, p, ">_ 终端", None, self.left_pane_mode == LeftPaneMode::Terminal) {
                            self.left_pane_mode = LeftPaneMode::Terminal;
                        }
                        let l2_tab = if l2_count > 0 { format!("待拍板 ({})", l2_count) } else { "拍板台".into() };
                        if orca_pane_tab(ui, p, &l2_tab, if l2_count > 0 { Some(p.orange) } else { None }, false) {
                            self.tab = MainTab::Cockpit;
                        }
                        let (sep_r, _) = ui.allocate_exact_size(Vec2::new(1.0, 14.0), Sense::hover());
                        ui.painter().line_segment(
                            [egui::pos2(sep_r.center().x, sep_r.top()), egui::pos2(sep_r.center().x, sep_r.bottom())],
                            Stroke::new(1.0_f32, p.divider),
                        );
                        if btn_ghost(ui, p, "+").on_hover_text("派发后台隔离 Worker (Ctrl+K)").clicked() {
                            self.show_dispatch_modal = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if !self.split_diff_open && btn_ghost(ui, p, "Diff").on_hover_text("打开 All Changes 分屏").clicked() {
                                self.split_diff_open = true;
                            }
                            if !self.inspector_open && btn_ghost(ui, p, "‹").on_hover_text("展开右侧检查器").clicked() {
                                self.inspector_open = true;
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
                                .on_hover_text("全局命令面板 (Ctrl+P · 含日报/软压/分叉)")
                                .clicked()
                            {
                                self.show_cmd_palette = true;
                                self.cmd_palette_query.clear();
                            }
                            if btn_ghost(ui, p, "新分节").on_hover_text("开启新分节 (/new-part)：清空窗口噪音，保留 FTS5 原文与 70/30 长期记忆").clicked() {
                                match self.orch.start_new_conversation_part(None) {
                                    Ok(_) => self.set_toast("已开启新分节 (/new-part)，长期记忆与 FTS5 完整保留"),
                                    Err(e) => self.set_toast(format!("新分节失败: {}", e)),
                                }
                            }
                            let side_lbl = if self.show_side_drawer { "关旁问" } else { "/side" };
                            if (if self.show_side_drawer { btn_accent(ui, p, side_lbl) } else { btn_ghost(ui, p, side_lbl) })
                                .on_hover_text("临时旁白提问 (/side 或 /btw)：零污染不写入主会话历史")
                                .clicked()
                            {
                                self.show_side_drawer = !self.show_side_drawer;
                            }
                        });
                    });
                });
            });
        hairline_divider(ui, p);

        // P1-6: Warp-Style Block Terminal inside the exact same Left Pane!
        if self.left_pane_mode == LeftPaneMode::Terminal {
            let term_scroll_h = (pane_h - 152.0).max(160.0);
            Frame::NONE
                .inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 12 })
                .show(ui, |ui| {
                    ui.set_width((pane_w - 32.0).max(180.0));
                    let cur_spec = self.orch.default_compute_spec();
                    let port_alloc = self.orch.current_worktree_port_allocation();
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, p, cur_spec.profile.label(), Tone::Brand);
                        pill_badge(ui, p, &port_alloc.summary_badge(), Tone::Success);
                        for quick in ["git status", "cargo check", "cargo test"] {
                            if btn_secondary(ui, p, quick).clicked() {
                                let _ = self.orch.run_terminal(quick);
                                self.refresh_workspace_views();
                            }
                        }
                    });
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("orca_center_term")
                        .auto_shrink([false, false])
                        .min_scrolled_height(term_scroll_h)
                        .max_height(term_scroll_h)
                        .show(ui, |ui| {
                            let blocks = self
                                .orch
                                .terminal_blocks
                                .lock()
                                .map(|h| h.clone())
                                .unwrap_or_default();
                            if blocks.is_empty() {
                                ui.label(
                                    RichText::new("Warp 级 Block 块状终端已就绪：每条命令独立成块，支持折叠长输出、自动注入 Worktree 防撞车端口环境变量、一键「AI 排障」与「存银行」。")
                                        .color(p.fg_subtle)
                                        .size(12.0),
                                );
                            }
                            for blk in blocks {
                                let line_count = blk.output.lines().count();
                                let is_expanded = self.expanded_term_blocks.contains(&blk.id) || line_count <= 14;
                                let border_c = if blk.exit_code != 0 { p.danger } else { p.border };
                                Frame::NONE
                                    .fill(p.card)
                                    .corner_radius(CornerRadius::same(10))
                                    .stroke(Stroke::new(1.0_f32, border_c))
                                    .inner_margin(Margin::symmetric(11, 8))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            // Block Header: $ cmd  |  time · ms · exit pill
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("$ {}", truncate_chars(&blk.command, 42)))
                                                        .monospace()
                                                        .color(p.fg)
                                                        .strong()
                                                        .size(11.6),
                                                );
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    pill_badge(
                                                        ui,
                                                        p,
                                                        &format!("exit {}", blk.exit_code),
                                                        if blk.exit_code == 0 { Tone::Success } else { Tone::Danger },
                                                    );
                                                    ui.label(
                                                        RichText::new(format!("{} · {}ms", blk.created_at, blk.duration_ms))
                                                            .monospace()
                                                            .color(p.fg_subtle)
                                                            .size(10.2),
                                                    );
                                                });
                                            });
                                            if !blk.output.is_empty() {
                                                ui.add_space(4.0);
                                                let shown = if is_expanded {
                                                    blk.output.clone()
                                                } else {
                                                    let head: Vec<&str> = blk.output.lines().take(10).collect();
                                                    format!("{}\n... (已折叠 {} 行，点击下方「展开」查看全文)", head.join("\n"), line_count.saturating_sub(10))
                                                };
                                                ui.label(RichText::new(shown).monospace().color(p.fg_muted).size(10.8));
                                            }
                                            ui.add_space(5.0);
                                            // Block Footer Actions: ▶ 重跑 · 📋 复制 · ✨ AI 排障 · 🏦 存银行 · 展开/折叠
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing.x = 5.0;
                                                if btn_ghost(ui, p, "▶ 重跑").clicked() {
                                                    let _ = self.orch.run_terminal(&blk.command);
                                                    self.refresh_workspace_views();
                                                }
                                                if btn_ghost(ui, p, "复制").clicked() {
                                                    ctx.copy_text(blk.output.clone());
                                                    self.set_toast("已复制命令输出到剪贴板");
                                                }
                                                let ai_lbl = if blk.exit_code != 0 { "AI 排障" } else { "AI 解读" };
                                                let ai_btn = if blk.exit_code != 0 {
                                                    btn_accent(ui, p, ai_lbl)
                                                } else {
                                                    btn_ghost(ui, p, ai_lbl)
                                                };
                                                if ai_btn
                                                    .on_hover_text("携带命令与报错输出送入 /side 零污染旁白排障")
                                                    .clicked()
                                                {
                                                    let tail: String = blk.output.chars().rev().take(1200).collect::<String>().chars().rev().collect();
                                                    let q = format!(
                                                        "命令 `{}` 退出码 {}，请快速定位根因并给出最小修复方案：\n```\n{}\n```",
                                                        blk.command, blk.exit_code, tail
                                                    );
                                                    self.left_pane_mode = LeftPaneMode::Chat;
                                                    self.show_side_drawer = true;
                                                    self.ask_side_async(q, ctx);
                                                }
                                                if btn_ghost(ui, p, "存银行")
                                                    .on_hover_text("将此高频命令存入上下文银行，供全会话 `#` 秒调")
                                                    .clicked()
                                                {
                                                    let title = format!("终端命令: {}", truncate_chars(&blk.command, 16));
                                                    match self.orch.distill_and_save_to_bank(&title, &blk.command, BankCategory::Snippet, false) {
                                                        Ok((e, _)) => self.set_toast(format!("已将命令存入上下文银行 #{}", e.shortcut)),
                                                        Err(e) => self.set_toast(format!("存入失败: {}", e)),
                                                    }
                                                }
                                                if line_count > 14 {
                                                    if btn_ghost(ui, p, if is_expanded { "折叠" } else { "展开全文" }).clicked() {
                                                        if is_expanded {
                                                            self.expanded_term_blocks.remove(&blk.id);
                                                        } else {
                                                            self.expanded_term_blocks.insert(blk.id.clone());
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(6.0);
                            }
                        });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let te = studio_text_input(
                            ui,
                            p,
                            &mut self.term_cmd,
                            "输入命令回车执行 (自动注入 Worktree 防撞车端口环境变量)...",
                            false,
                            (ui.available_width() - 74.0).max(160.0),
                        );
                        let run_now = (te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                            || btn_primary(ui, p, "运行").clicked();
                        if run_now && !self.term_cmd.trim().is_empty() {
                            let cmd = std::mem::take(&mut self.term_cmd);
                            let _ = self.orch.run_terminal(&cmd);
                            self.refresh_workspace_views();
                        }
                    });
                });
            return;
        }

        // Visible Desktop-Control Takeover Top Banner (cannot be missed when AI controls desktop!)
        let dt_active = self.orch.is_desktop_takeover_active();
        let dt_paused = self.orch.is_desktop_takeover_paused();
        let banner_h = if dt_active || dt_paused { 34.0 } else { 0.0 };
        if dt_active || dt_paused {
            Frame::NONE
                .fill(if dt_active { p.danger_surface } else { p.warning_surface })
                .inner_margin(Margin::symmetric(14, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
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
                                if btn_primary(ui, p, "立即暂停接管").clicked() {
                                    self.orch.set_desktop_takeover_paused(true);
                                    self.set_toast("已立即暂停 AI 桌面接管");
                                }
                            } else if btn_secondary(ui, p, "恢复桌面控制").clicked() {
                                self.orch.set_desktop_takeover_paused(false);
                                self.set_toast("已恢复受保护桌面控制");
                            }
                        });
                    });
                });
            hairline_divider(ui, p);
        }

        // Inner padded chat stream + optional `/side` drawer + bottom-docked Orca Composer
        let side_h = if self.show_side_drawer { 206.0 } else { 0.0 };
        let composer_h = 132.0;
        let feed_h = (pane_h - 37.0 - banner_h - side_h - composer_h - 28.0).max(96.0);
        // DS-Bot `#4715` fix: default to showing ONLY active-part messages (`!show_archived_chat`),
        // so `/new-part` genuinely clears visual clutter while keeping 1-click history expand!
        let active_msgs = self.orch.store.list_messages(COORDINATOR_SESSION_ID, true, 120);
        let all_msgs = self.orch.store.list_messages(COORDINATOR_SESSION_ID, false, 160);
        let archived_hidden_count = all_msgs.len().saturating_sub(active_msgs.len());
        let msgs = if self.show_archived_chat || active_msgs.is_empty() {
            all_msgs
        } else {
            active_msgs
        };

        Frame::NONE
            .inner_margin(Margin { left: 18, right: 18, top: 12, bottom: 10 })
            .show(ui, |ui| {
                ui.set_width((pane_w - 36.0).max(180.0));

                egui::ScrollArea::vertical()
                    .id_salt("orca_chat_stream")
                    .auto_shrink([false, false])
                    .min_scrolled_height(feed_h)
                    .max_height(feed_h)
                    .stick_to_bottom(msgs.len() > 1 || is_busy)
                    .show(ui, |ui| {
                        // Sleek Single-Row Segmented Role Control (`Code | Arch | Debug | Review | TDD`) + Rules + RepoMap
                        let active_role = self.orch.active_role_mode();
                        let role_modes = self.orch.list_role_modes();
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            Frame::NONE
                                .fill(p.tab_strip)
                                .corner_radius(CornerRadius::same(8))
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .inner_margin(Margin::symmetric(3, 2))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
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

                        // Quiet monochrome inline API Key setup (clean single-row 5 presets + 更多 link)
                        if no_providers && !self.onboarding_dismissed {
                            Frame::NONE
                                .fill(p.card)
                                .corner_radius(CornerRadius::same(10))
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .inner_margin(Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new("连接主力模型 (BYOK)").color(p.fg).strong().size(12.2));
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                if btn_ghost(ui, p, "×").clicked() {
                                                    self.onboarding_dismissed = true;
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
                                                self.onboarding_dismissed = true;
                                                self.set_toast(format!("已激活 {} ({})", pr.name, pr.default_model));
                                            }
                                        });
                                    });
                                });
                            ui.add_space(12.0);
                        }

                        // Editorial centered hairline section separator for compacted/archived history turns
                        if archived_hidden_count > 0 {
                            ui.add_space(6.0);
                            let hist_lbl = if self.show_archived_chat {
                                format!("收起前序 {} 条历史", archived_hidden_count)
                            } else {
                                format!("已折叠 {} 条前序历史 · 点击展开", archived_hidden_count)
                            };
                            let avail_w = ui.available_width().max(120.0);
                            let (row_r, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
                            let mid_y = row_r.center().y;
                            ui.painter().line_segment(
                                [egui::pos2(row_r.left(), mid_y), egui::pos2(row_r.right(), mid_y)],
                                Stroke::new(1.0_f32, p.divider),
                            );
                            let pill_w = 186.0_f32.min(avail_w - 24.0);
                            let pill_r = egui::Rect::from_center_size(row_r.center(), Vec2::new(pill_w, 20.0));
                            let resp = ui.interact(pill_r, ui.id().with("archived_hist_pill"), Sense::click());
                            ui.painter().rect_filled(
                                pill_r,
                                CornerRadius::same(10),
                                if resp.hovered() { p.hover_bg } else { p.canvas },
                            );
                            ui.painter().rect_stroke(
                                pill_r,
                                CornerRadius::same(10),
                                Stroke::new(1.0_f32, p.border),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                pill_r.center(),
                                egui::Align2::CENTER_CENTER,
                                hist_lbl,
                                egui::FontId::proportional(10.6),
                                if resp.hovered() { p.fg } else { p.fg_subtle },
                            );
                            if resp.clicked() {
                                self.show_archived_chat = !self.show_archived_chat;
                            }
                            ui.add_space(4.0);
                        }

                        // Borderless Orca Message Stream + AGY Collapsible Thinking Drawer + Expandable Tool Cards!
                        for m in &msgs {
                            if m.role == "user" {
                                orca_user_bubble(ui, p, &m.content);
                                ui.add_space(12.0);
                            } else {
                                // Subtle Assistant Turn Identity Eyebrow (`● XyzCode · Model`)
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    ui.painter().circle_filled(dot_r.center(), 3.2, p.accent);
                                    ui.label(RichText::new("XyzCode").color(p.fg).strong().size(11.6));
                                    if let Some(ref ml) = m.model_label {
                                        if !ml.trim().is_empty() {
                                            ui.label(RichText::new(format!("· {}", ml)).color(p.fg_subtle).size(10.6));
                                        }
                                    }
                                });
                                ui.add_space(5.0);

                                // AGY-Style Collapsible Thinking Process Drawer (`reasoning_summary`)
                                if let Some(ref think_txt) = m.reasoning_summary {
                                    if !think_txt.trim().is_empty() {
                                        let is_open = self.expanded_thinking_msgs.contains(&m.id);
                                        let chars = think_txt.chars().count();
                                        let caret = if is_open { "▾" } else { "▸" };
                                        let drawer = Frame::NONE
                                            .fill(p.card_elevated)
                                            .corner_radius(CornerRadius::same(9))
                                            .stroke(Stroke::new(1.0_f32, if is_open { p.accent_border } else { p.border }))
                                            .inner_margin(Margin { left: 12, right: 10, top: 6, bottom: 6 })
                                            .show(ui, |ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    if ui
                                                        .add(
                                                            egui::Label::new(
                                                                RichText::new(format!("{} 思考过程 · {} 字", caret, chars))
                                                                    .color(if is_open { p.fg } else { p.fg_muted })
                                                                    .strong()
                                                                    .size(11.0),
                                                            )
                                                            .sense(Sense::click()),
                                                        )
                                                        .on_hover_text("点击展开/收起模型完整推理思考过程")
                                                        .clicked()
                                                    {
                                                        if is_open {
                                                            self.expanded_thinking_msgs.remove(&m.id);
                                                        } else {
                                                            self.expanded_thinking_msgs.insert(m.id.clone());
                                                        }
                                                    }
                                                    if is_open {
                                                        ui.add_space(4.0);
                                                        ui.label(
                                                            RichText::new(think_txt)
                                                                .color(p.fg_subtle)
                                                                .size(11.0),
                                                        );
                                                    }
                                                });
                                            });
                                        let dr = drawer.response.rect;
                                        ui.painter().rect_filled(
                                            egui::Rect::from_min_size(
                                                egui::pos2(dr.left() + 1.0, dr.top() + 5.0),
                                                Vec2::new(2.5, (dr.height() - 10.0).max(8.0)),
                                            ),
                                            CornerRadius::same(2),
                                            if is_open { p.accent } else { p.accent_border },
                                        );
                                        ui.add_space(6.0);
                                    }
                                }

                                // AGY-Style Persisted Plan Steps Checklist Card (when agent invoked `update_steps`)
                                if !m.plan_steps.is_empty() {
                                    render_plan_steps_card(ui, p, &m.plan_steps, false);
                                    ui.add_space(6.0);
                                }

                                rich_markdown_block(ui, p, &m.content);

                                // AGY-Style Structured Artifact Cards (`create_artifact` -> 1-click Document Reader!)
                                if !m.artifacts.is_empty() {
                                    ui.add_space(6.0);
                                    for art in &m.artifacts {
                                        Frame::NONE
                                            .fill(p.card)
                                            .corner_radius(CornerRadius::same(10))
                                            .stroke(Stroke::new(1.0_f32, p.accent_border))
                                            .inner_margin(Margin::symmetric(11, 8))
                                            .show(ui, |ui| {
                                                let total_w = ui.available_width();
                                                ui.vertical(|ui| {
                                                    ui.set_width(total_w);
                                                    ui.horizontal(|ui| {
                                                        pill_badge(ui, p, "文档产物", Tone::Brand);
                                                        let title_w = (total_w - 204.0).max(80.0);
                                                        ui.allocate_ui_with_layout(
                                                            Vec2::new(title_w, 22.0),
                                                            egui::Layout::left_to_right(Align::Center),
                                                            |ui| {
                                                                ui.add(
                                                                    egui::Label::new(
                                                                        RichText::new(&art.title)
                                                                            .color(p.fg)
                                                                            .strong()
                                                                            .size(12.2),
                                                                    )
                                                                    .truncate(),
                                                                );
                                                            },
                                                        );
                                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                            if btn_ghost(ui, p, "定位").clicked() {
                                                                let full = self.orch.workspace_dir().join(&art.path);
                                                                match reveal_in_file_manager(&full) {
                                                                    Ok(msg) => self.set_toast(msg),
                                                                    Err(e) => self.set_toast(e),
                                                                }
                                                            }
                                                            if btn_accent(ui, p, "打开阅读").clicked() {
                                                                let full = self.orch.workspace_dir().join(&art.path);
                                                                let md = std::fs::read_to_string(&full)
                                                                    .unwrap_or_else(|e| format!("无法读取文档 `{}`: {}", art.path, e));
                                                                self.artifact_reader_modal = Some((art.title.clone(), art.path.clone(), md));
                                                            }
                                                        });
                                                    });
                                                    if !art.summary.is_empty() {
                                                        ui.add_space(3.0);
                                                        ui.label(
                                                            RichText::new(&art.summary)
                                                                .color(p.fg_muted)
                                                                .size(10.8),
                                                        );
                                                    }
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }

                                // Clickable File:Line Jump Chips for workspace files mentioned inside assistant reply
                                let mentioned_refs = extract_file_line_refs(&m.content, &self.flat_files, 4);
                                if !mentioned_refs.is_empty() {
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                                        for (mf, line_opt) in mentioned_refs {
                                            let short = mf.rsplit('/').next().unwrap_or(&mf);
                                            let chip_lbl = match line_opt {
                                                Some(ln) => format!("↗ {}:{}", short, ln),
                                                None => format!("↗ {}", short),
                                            };
                                            if btn_ghost(ui, p, &chip_lbl)
                                                .on_hover_text(format!("点击在右侧检查器预览 {}", mf))
                                                .clicked()
                                            {
                                                if let Ok(txt) = std::fs::read_to_string(self.orch.workspace_dir().join(&mf)) {
                                                    let snippet = if let Some(target_ln) = line_opt {
                                                        let start = target_ln.saturating_sub(12).max(1);
                                                        txt.lines()
                                                            .enumerate()
                                                            .skip(start - 1)
                                                            .take(60)
                                                            .map(|(i, l)| {
                                                                let ln = i + 1;
                                                                if ln == target_ln {
                                                                    format!(">>> {:>4} | {}", ln, l)
                                                                } else {
                                                                    format!("    {:>4} | {}", ln, l)
                                                                }
                                                            })
                                                            .collect::<Vec<_>>()
                                                            .join("\n")
                                                    } else {
                                                        txt.chars().take(6000).collect()
                                                    };
                                                    self.preview_file = Some((mf, snippet));
                                                    self.inspector_open = true;
                                                    self.inspector_tab = InspectorTab::FilesAndCkpt;
                                                }
                                            }
                                        }
                                    });
                                }

                                // AGY-Style Expandable Tool Call Micro-Cards (sleek single-row frosted capsule, expands on click!)
                                if !m.tool_calls.is_empty() {
                                    ui.add_space(6.0);
                                    for (t_idx, tc) in m.tool_calls.iter().enumerate() {
                                        let tc_key = format!("{}_{}_{}", m.id, t_idx, tc.id);
                                        let is_open = self.expanded_tool_calls.contains(&tc_key);
                                        let saved = tc.raw_output_chars.saturating_sub(tc.compressed_chars);
                                        let dot_col = match tc.status.as_str() {
                                            "done" => p.success,
                                            "blocked" => p.orange,
                                            "error" => p.danger,
                                            _ => p.warning,
                                        };
                                        Frame::NONE
                                            .fill(if is_open { p.card_elevated } else { p.card })
                                            .corner_radius(CornerRadius::same(8))
                                            .stroke(Stroke::new(1.0_f32, if is_open { p.border_strong } else { p.border }))
                                            .inner_margin(Margin::symmetric(9, 5))
                                            .show(ui, |ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    let hdr_resp = ui
                                                        .horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 6.0;
                                                            let (dr, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                                                            ui.painter().circle_filled(dr.center(), 3.0, dot_col);
                                                            let arrow = if is_open { "▾" } else { "›" };
                                                            let lbl = ui
                                                                .add(
                                                                    egui::Label::new(
                                                                        RichText::new(format!("{} {}", arrow, tc.name))
                                                                            .monospace()
                                                                            .color(p.fg)
                                                                            .strong()
                                                                            .size(11.2),
                                                                    )
                                                                    .sense(Sense::click()),
                                                                )
                                                                .on_hover_text("点击展开/收起工具入参与输出详情");
                                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                                if saved > 0 {
                                                                    ui.label(
                                                                        RichText::new(format!("ACI -{} chars", saved))
                                                                            .monospace()
                                                                            .color(p.success_fg)
                                                                            .size(10.0),
                                                                    );
                                                                    ui.label(RichText::new("·").color(p.fg_subtle).size(10.0));
                                                                }
                                                                ui.label(
                                                                    RichText::new(format!("{}ms · {}", tc.duration_ms, tc.status))
                                                                        .monospace()
                                                                        .color(p.fg_subtle)
                                                                        .size(10.0),
                                                                );
                                                            });
                                                            lbl
                                                        })
                                                        .inner;
                                                    if hdr_resp.clicked() {
                                                        if is_open {
                                                            self.expanded_tool_calls.remove(&tc_key);
                                                        } else {
                                                            self.expanded_tool_calls.insert(tc_key.clone());
                                                        }
                                                    }
                                                    if is_open {
                                                        ui.add_space(5.0);
                                                        hairline_divider(ui, p);
                                                        ui.add_space(4.0);
                                                        if !tc.args_summary.is_empty() {
                                                            ui.label(
                                                                RichText::new(format!("入参: {}", tc.args_summary))
                                                                    .monospace()
                                                                    .color(p.fg_muted)
                                                                    .size(10.4),
                                                            );
                                                        }
                                                        if !tc.result_summary.is_empty() {
                                                            ui.label(
                                                                RichText::new(format!("输出: {}", tc.result_summary))
                                                                    .monospace()
                                                                    .color(p.fg_subtle)
                                                                    .size(10.4),
                                                            );
                                                        }
                                                    }
                                                });
                                            });
                                        ui.add_space(3.0);
                                    }
                                }
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                    if orca_icon_action(ui, p, NavIcon::Copy, "复制", None).clicked() {
                                        ctx.copy_text(m.content.clone());
                                        self.set_toast("已复制到剪贴板");
                                    }
                                    if orca_icon_action(ui, p, NavIcon::GitBranch, "分叉 Turn+FS", None)
                                        .on_hover_text("F1 原子状态分叉：同步分叉此轮对话、70/30 账本与 W@Turn 文件视图")
                                        .clicked()
                                    {
                                        match self.orch.atomic_fork_at_turn(m.turn) {
                                            Ok(res) => {
                                                self.set_toast(res.summary);
                                                self.refresh_workspace_views();
                                            }
                                            Err(e) => self.set_toast(format!("原子分叉失败: {}", e)),
                                        }
                                    }
                                    if orca_icon_action(ui, p, NavIcon::Brain, "存银行", None)
                                        .on_hover_text("L0 抽丝剥茧提纯并存入上下文银行，供其他会话 `#` 秒调")
                                        .clicked()
                                    {
                                        let title = format!("Turn #{} 提纯上下文", m.turn);
                                        match self.orch.distill_and_save_to_bank(&title, &m.content, BankCategory::SessionPattern, false) {
                                            Ok((entry, rpt)) => {
                                                self.set_toast(format!(
                                                    "已抽丝剥茧存入银行 #{}（压缩 {}%，省约 {} Token）",
                                                    entry.shortcut, rpt.saved_pct, rpt.estimated_tokens_saved
                                                ));
                                            }
                                            Err(e) => self.set_toast(format!("存入银行失败: {}", e)),
                                        }
                                    }
                                    if !is_busy && btn_ghost(ui, p, "↻ 重答")
                                        .on_hover_text("基于上一条用户指令重新生成本轮回答")
                                        .clicked()
                                    {
                                        if let Some(prev_q) = self.orch.last_user_prompt() {
                                            self.send_chat_async(prev_q, ctx);
                                        }
                                    }
                                    let hit_limit = m.turn_metrics.as_ref().map(|tm| tm.hit_step_limit).unwrap_or(false)
                                        || m.content.contains("手动停止生成")
                                        || m.content.contains("步数上限");
                                    if !is_busy && hit_limit && btn_accent(ui, p, "▸ 继续")
                                        .on_hover_text("从当前进度无缝继续执行剩余步骤")
                                        .clicked()
                                    {
                                        self.send_chat_async("请从刚才中止/达到步数上限的位置无缝继续完成剩余任务。".into(), ctx);
                                    }
                                    let metrics_note = if let Some(ref tm) = m.turn_metrics {
                                        let sec = tm.duration_ms as f64 / 1000.0;
                                        let k_tau = tm.weighted_tau as f64 / 1000.0;
                                        if tm.cached_tokens > 0 {
                                            format!(" · {:.1}k τ (缓存 {}%) · {:.1}s", k_tau, tm.cache_hit_pct(), sec)
                                        } else if tm.weighted_tau > 0 {
                                            format!(" · {:.1}k τ · {:.1}s", k_tau, sec)
                                        } else {
                                            format!(" · {:.1}s", sec)
                                        }
                                    } else {
                                        String::new()
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · Turn #{}{}",
                                            m.model_label.as_deref().unwrap_or("Pure Rust"),
                                            m.turn,
                                            metrics_note
                                        ))
                                        .color(p.fg_subtle)
                                        .size(10.6),
                                    );
                                    if m.compacted {
                                        pill_badge(ui, p, "0.6E 软压", Tone::Neutral);
                                    }
                                });
                                ui.add_space(16.0);
                            }
                        }

                        // Orca `Update from worker` quiet cards for recent background tasks
                        for t in tasks.iter().take(2) {
                            let st_col = match t.status {
                                TaskStatus::Done => p.success,
                                TaskStatus::Stalled | TaskStatus::Failed => p.danger,
                                _ => p.warning,
                            };
                            orca_worker_update_card(
                                ui,
                                p,
                                &t.title,
                                &format!("{} · {}τ", t.routed_model, t.token_ledger.weighted_tau),
                                if t.last_summary.is_empty() { "后台隔离 Worktree 执行中..." } else { &t.last_summary },
                                st_col,
                            );
                            ui.add_space(10.0);
                        }

                        if is_busy {
                            let preview = self.orch.streaming_preview.lock().map(|s| s.clone()).unwrap_or_default();
                            let live_reason = self.orch.streaming_reasoning.lock().map(|s| s.clone()).unwrap_or_default();
                            let live_steps = self.orch.live_plan_steps.lock().map(|s| s.clone()).unwrap_or_default();
                            let live_tools = self.orch.live_tool_calls.lock().map(|s| s.clone()).unwrap_or_default();
                            let beat = self.orch.live_heartbeat.lock().map(|s| s.clone()).unwrap_or_default();
                            let t_now = ui.input(|i| i.time);

                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                paint_orca_spinner(ui.painter(), r.center(), 5.0, p.accent, t_now);
                                ui.label(RichText::new(if beat.is_empty() { "Working..." } else { &beat }).color(p.fg).strong().size(12.0));
                            });
                            if !live_steps.is_empty() {
                                ui.add_space(5.0);
                                render_plan_steps_card(ui, p, &live_steps, true);
                            }
                            if !live_reason.is_empty() {
                                ui.add_space(4.0);
                                Frame::NONE
                                    .fill(p.card_elevated)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .inner_margin(Margin::symmetric(9, 5))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("深度思考中…").color(p.fg_subtle).strong().size(10.6));
                                        let tail: String = live_reason.chars().rev().take(360).collect::<String>().chars().rev().collect();
                                        ui.label(RichText::new(tail).color(p.fg_subtle).size(10.6));
                                    });
                            }
                            if !live_tools.is_empty() {
                                ui.add_space(4.0);
                                for lt in live_tools.iter().rev().take(5).rev() {
                                    ui.horizontal(|ui| {
                                        if lt.status == "running" {
                                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                                            paint_orca_spinner(ui.painter(), r.center(), 3.6, p.warning, t_now);
                                            ui.label(RichText::new(format!("{} (执行中…)", lt.name)).monospace().color(p.fg).size(11.0));
                                        } else {
                                            let c = if lt.status == "done" { p.success } else { p.danger };
                                            let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                            ui.painter().circle_filled(r.center(), 3.0, c);
                                            ui.label(
                                                RichText::new(format!("{} · {}ms", lt.name, lt.duration_ms))
                                                    .monospace()
                                                    .color(p.fg_muted)
                                                    .size(10.8),
                                            );
                                        }
                                    });
                                }
                            }
                            if !preview.is_empty() {
                                ui.add_space(6.0);
                                rich_markdown_block(ui, p, &preview);
                            }
                        }
                    });

                ui.add_space(6.0);

                // Orca live `@` File Mention Autocomplete & `/` Slash Command Hint Strip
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
                                    pill_badge(ui, p, "/side 临时旁白", Tone::Brand);
                                    ui.label(
                                        RichText::new("仅读取只读快照，问完即走 · 绝不写入主会话历史")
                                            .color(p.fg_subtle)
                                            .size(10.8),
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

                // Apple/Linear-Grade Elevated Floating Pill Composer with Soft Ambient Shadow & Focus Ring
                let comp_id = ui.make_persistent_id("orca_composer_input");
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
                                "Ask anything (K=1 直聊), @ 引用文件, # 支取上下文银行..."
                            } else {
                                "Ask anything, @ 引用文件, # 支取上下文银行, Ctrl+K 拆单并行..."
                            };
                            let te = ui.add(
                                egui::TextEdit::multiline(&mut self.chat_input)
                                    .id(comp_id)
                                    .frame(false)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .hint_text(RichText::new(hint).color(p.fg_subtle)),
                            );
                            let ctrl_enter = te.has_focus()
                                && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));

                            // Orca `#86900` defense: auto-persist chat draft so switching tabs or restarting NEVER loses input!
                            if self.chat_input != self.last_saved_draft {
                                self.last_saved_draft = self.chat_input.clone();
                                let _ = self.orch.store.set_meta("ui_chat_draft", &self.last_saved_draft);
                            }

                            ui.add_space(5.0);
                            hairline_divider(ui, p);
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                ui.spacing_mut().button_padding = Vec2::new(3.0, 2.0);
                                let mini_btn = |ui: &mut egui::Ui, label: &str| {
                                    ui.add(
                                        egui::Button::new(RichText::new(label).color(p.fg_muted).size(10.8))
                                            .fill(Color32::TRANSPARENT)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::same(5)),
                                    )
                                };
                                if mini_btn(ui, "+").on_hover_text("派发隔离 Worker 任务 (Ctrl+K)").clicked() {
                                    self.show_dispatch_modal = true;
                                }
                                if mini_btn(ui, "图")
                                    .on_hover_text("附加本地图片供多模态视觉模型识图（PNG/JPEG/WebP）")
                                    .clicked()
                                {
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
                                if mini_btn(ui, "贴图")
                                    .on_hover_text("一键粘贴系统剪贴板中的截图进入多模态视觉上下文")
                                    .clicked()
                                {
                                    match paste_clipboard_image_attachment(&self.orch.workspace_dir()) {
                                        Ok(att) => {
                                            self.set_toast(format!("已从剪贴板贴图：{}x{}", att.width, att.height));
                                            self.pending_images.push(att);
                                        }
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                                if mini_btn(ui, "屏")
                                    .on_hover_text("一键截取当前桌面画面并附加到视觉识图上下文")
                                    .clicked()
                                {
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

                                // Orca `🛡 Full access v` style Mode/Guardrail toggle with crisp vector Shield icon!
                                let cur_mode = self.orch.mode();
                                let mode_lbl = if cur_mode == InteractionMode::Steward {
                                    "管家▾"
                                } else {
                                    "直聊▾"
                                };
                                let mode_col = if cur_mode == InteractionMode::Steward { Some(p.warning_fg) } else { None };
                                if orca_icon_action(ui, p, NavIcon::Shield, mode_lbl, mode_col)
                                    .on_hover_text("一键切换：常驻管家 K≥3 / 单线直聊 K=1")
                                    .clicked()
                                {
                                    let next = if cur_mode == InteractionMode::Steward {
                                        InteractionMode::Direct
                                    } else {
                                        InteractionMode::Steward
                                    };
                                    let _ = self.orch.set_mode(next);
                                    self.set_toast(if next == InteractionMode::Direct {
                                        "已切换：单线直聊 K=1（零协调税）"
                                    } else {
                                        "已切换：常驻管家 K≥3（并发拆单隔离）"
                                    });
                                }

                                // F3: Explicit ComputeProfile cycle toggle (ultra-compact chip so all controls fit cleanly!)
                                let cur_spec = self.orch.default_compute_spec();
                                let compact_prof = match cur_spec.profile {
                                    ComputeProfile::FsDirect => "L0",
                                    ComputeProfile::LocalShell => "L1",
                                    ComputeProfile::IsolatedWorktree => "L2",
                                    ComputeProfile::RemoteSshGpu => "L3",
                                };
                                if ui.add(
                                    egui::Button::new(RichText::new(format!("{}▾", compact_prof)).color(p.fg_muted).size(10.8))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                ).on_hover_text(format!("显式算力附着档位（当前：{}），点击轮换 L0/L1/L2/L3", cur_spec.profile.label())).clicked() {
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
                                    self.set_toast(format!("显式算力档位已切换为：{}", next_prof.label()));
                                }

                                // Orca Reasoning Effort quick cycle (compact pill so zero overlap with Model ComboBox!)
                                let cur_effort = self.orch.reasoning_effort();
                                let eff_short = match cur_effort {
                                    focusdeck_core::types::ReasoningEffort::Auto => "推理▾",
                                    focusdeck_core::types::ReasoningEffort::Low => "低推▾",
                                    focusdeck_core::types::ReasoningEffort::Medium => "中推▾",
                                    focusdeck_core::types::ReasoningEffort::High => "高推▾",
                                };
                                if ui.add(
                                    egui::Button::new(RichText::new(eff_short).color(p.fg_muted).size(10.6))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                ).on_hover_text(format!("点击切换推理深度档位（当前：{}）", cur_effort.label())).clicked() {
                                    let next_eff = cur_effort.next();
                                    let _ = self.orch.set_reasoning_effort(next_eff);
                                    self.set_toast(format!("推理深度已切换为：{}", next_eff.label()));
                                }

                                // v2.2 AGY Output: Configurable Max Autonomous Steps cycle (`15 / 25 / 40 / 60` steps)
                                let cur_steps = self.orch.max_agent_steps();
                                if ui.add(
                                    egui::Button::new(RichText::new(format!("{}步▾", cur_steps)).color(p.fg_muted).size(10.4))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                ).on_hover_text("每轮最大自主工具步数（点击轮换 15 / 25 / 40 / 60 步）").clicked() {
                                    let next_steps = match cur_steps {
                                        0..=15 => 25,
                                        16..=25 => 40,
                                        26..=40 => 60,
                                        _ => 15,
                                    };
                                    let _ = self.orch.set_max_agent_steps(next_steps);
                                    self.set_toast(format!("每轮最大自主工具步数已调整为：{} 步", next_steps));
                                }

                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    let has_text = !self.chat_input.trim().is_empty();
                                    if is_busy {
                                        // v2.1: Explicit Instant Abort / Stop Generation Button (AGY Parity!)
                                        if btn_secondary(ui, p, "■ 停止")
                                            .on_hover_text("立即安全中止当前流式生成与工具循环，保留已输出内容")
                                            .clicked()
                                        {
                                            self.orch.cancel_coordinator_turn();
                                            self.set_toast("已发送停止信号，正在安全收尾本轮生成…");
                                        }
                                        // Mid-Flight Enter-Steer: steer running agent at next tool boundary without aborting!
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
                                        // Zero-Friction Speculative Pre-Queue while model is thinking!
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
                                        let clicked = orca_send_circle_btn(ui, p, has_text).clicked();
                                        if has_text && (clicked || ctrl_enter) {
                                            let text = std::mem::take(&mut self.chat_input);
                                            if !self.try_run_slash_command(&text, ctx) {
                                                self.send_chat_async(text, ctx);
                                            }
                                        }
                                    }

                                    let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                                    let all_provs = self.orch.store.list_providers();
                                    let active_prov = all_provs
                                        .iter()
                                        .find(|x| x.is_default)
                                        .or_else(|| all_provs.first());
                                    let active_model = active_prov
                                        .map(|x| truncate_chars(&x.default_model, 11))
                                        .unwrap_or_else(|| "BYOK".into());
                                    let active_prov_id = active_prov.map(|x| x.id.clone()).unwrap_or_default();
                                    egui::ComboBox::from_id_salt("orca_model_combo")
                                        .width(68.0)
                                        .selected_text(
                                            RichText::new(if self.selected_cli.is_empty() {
                                                active_model
                                            } else {
                                                format!("CLI:{}", self.selected_cli)
                                            })
                                            .color(p.fg_muted)
                                            .size(11.2),
                                        )
                                        .show_ui(ui, |ui| {
                                            if all_provs.is_empty() {
                                                if ui.selectable_label(self.selected_cli.is_empty(), "去配置 BYOK 模型...").clicked() {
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
                                            if ui.button("⚙ 管理模型与 CLI...").clicked() {
                                                self.tab = MainTab::Providers;
                                            }
                                        });
                                });
                            });
                        });
                    });
            });
    }

}

/// Renders an AGY-style Live/Persisted Plan Execution Checklist Card cleanly inside the chat stream.
fn render_plan_steps_card(ui: &mut egui::Ui, p: &Palette, steps: &[PlanStep], is_live: bool) {
    let done_cnt = steps.iter().filter(|s| s.status == "done").count();
    let ratio = if steps.is_empty() {
        0.0_f32
    } else {
        (done_cnt as f32 / steps.len() as f32).clamp(0.0, 1.0)
    };
    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0_f32, if is_live { p.accent } else { p.border }))
        .inner_margin(Margin::symmetric(11, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                pill_badge(ui, p, if is_live { "执行清单 · 进行中" } else { "执行清单" }, if is_live { Tone::Brand } else { Tone::Neutral });
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} / {} 完成", done_cnt, steps.len()))
                            .color(if done_cnt == steps.len() { p.success_fg } else { p.fg_muted })
                            .strong()
                            .size(10.8),
                    );
                });
            });
            ui.add_space(5.0);
            let bar_w = ui.available_width().max(40.0);
            let (bar_r, _) = ui.allocate_exact_size(Vec2::new(bar_w, 3.5), Sense::hover());
            ui.painter().rect_filled(bar_r, CornerRadius::same(2), p.tab_strip);
            if ratio > 0.0 {
                let fill_r = egui::Rect::from_min_size(bar_r.min, Vec2::new((bar_w * ratio).max(6.0), 3.5));
                ui.painter().rect_filled(
                    fill_r,
                    CornerRadius::same(2),
                    if done_cnt == steps.len() { p.success } else { p.accent },
                );
            }
            ui.add_space(6.0);
            for st in steps {
                let (mark, col) = match st.status.as_str() {
                    "done" => ("✓", p.success_fg),
                    "in_progress" => ("●", p.accent_fg),
                    "failed" => ("×", p.danger_fg),
                    _ => ("○", p.fg_subtle),
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(mark).color(col).strong().size(11.6));
                    let txt = if st.status == "in_progress" {
                        RichText::new(&st.title).color(p.fg).strong().size(11.6)
                    } else if st.status == "done" {
                        RichText::new(&st.title).color(p.fg_muted).size(11.4)
                    } else {
                        RichText::new(&st.title).color(p.fg_subtle).size(11.4)
                    };
                    ui.label(txt);
                });
            }
        });
}
