//! P1-6: XyzCode Block Terminal inside the Center-Left Dual-Mode Pane.

use crate::state::{FocusDeckApp, LeftPaneMode};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, pill_badge, studio_text_input,
    truncate_chars, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::context_bank::BankCategory;

impl FocusDeckApp {
    pub(super) fn render_warp_terminal_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        pane_w: f32,
        _pane_h: f32,
    ) {
        Frame::NONE
            .inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 12 })
            .show(ui, |ui| {
                ui.set_width((pane_w - 32.0).max(180.0));
                let cur_spec = self.orch.default_compute_spec();
                let port_alloc = self.orch.current_worktree_port_allocation();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    pill_badge(ui, p, cur_spec.profile.label(), Tone::Brand);
                    pill_badge(ui, p, &port_alloc.summary_badge(), Tone::Success);
                    for quick in ["git status", "cargo check", "cargo test"] {
                        let qbtn = ui
                            .add(
                                egui::Button::new(
                                    RichText::new(quick)
                                        .monospace()
                                        .color(p.fg_muted)
                                        .size(10.8),
                                )
                                .fill(p.card)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(0.0, 22.0)),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if qbtn.clicked() {
                            let cmd_s = quick.to_string();
                            self.spawn_bg_io(
                                ctx,
                                Some(format!("正在后台执行: {}", cmd_s)),
                                true,
                                move |orch| {
                                    let (code, _) = orch.run_terminal(&cmd_s);
                                    Some(format!("命令 `{}` 已完成 (exit {})", cmd_s, code))
                                },
                            );
                        }
                    }
                });
                ui.add_space(8.0);
                // Measure exact remaining height AFTER the wrapped header so the bottom command bar is never clipped.
                let term_scroll_h = (ui.available_height() - 46.0).max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("xyz_center_term")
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
                                RichText::new("XyzCode 块状终端已就绪：每条命令独立成块，支持折叠长输出、自动注入 Worktree 防撞车端口环境变量、一键「AI 排障」与「存银行」。")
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
                                                let cmd_s = blk.command.clone();
                                                self.spawn_bg_io(
                                                    ctx,
                                                    Some(format!("正在后台重跑: {}", truncate_chars(&cmd_s, 28))),
                                                    true,
                                                    move |orch| {
                                                        let (code, _) = orch.run_terminal(&cmd_s);
                                                        Some(format!("重跑完成 (exit {})", code))
                                                    },
                                                );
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
                        self.spawn_bg_io(
                            ctx,
                            Some(format!("正在后台执行: {}", truncate_chars(&cmd, 28))),
                            true,
                            move |orch| {
                                let (code, _) = orch.run_terminal(&cmd);
                                Some(format!("命令已完成 (exit {})", code))
                            },
                        );
                    }
                });
            });
    }
}
