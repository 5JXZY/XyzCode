//! Column 4 Far-Right Inspector: Git Changes (Commit/Push/PR), Project Tree & Checkpoints, Terminal & FTS5 Memory.

use crate::state::{FocusDeckApp, InspectorTab, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_ghost, btn_primary_kbd, btn_secondary, btn_tone, hairline_divider, chrome_sub_row,
    paint_icon, studio_text_input, truncate_chars, NavIcon, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::git::{create_hidden_checkpoint, git_commit_all, git_push_current};
use focusdeck_core::tools::{desktop::reveal_in_file_manager, load_image_attachment};
use std::fs;
use std::sync::Arc;

impl FocusDeckApp {
    /// XyzCode Far-Right Compact Inspector (Changes FILES list, Project Tree, Terminal, FTS5 Memory).
    pub(super) fn render_inspector(&mut self, ui: &mut egui::Ui, p: &Palette) {
        match self.inspector_tab {
            InspectorTab::Changes => {
                let branch = if !self.diff_cache.0 {
                    "未初始化 Git".to_string()
                } else if self.diff_cache.1.is_empty() {
                    "main".to_string()
                } else {
                    self.diff_cache.1.clone()
                };
                let total_add: usize = self.diff_cache.2.iter().map(|f| f.additions).sum();
                let total_del: usize = self.diff_cache.2.iter().map(|f| f.deletions).sum();

                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    paint_icon(ui.painter(), r.center(), NavIcon::GitBranch, p.fg_muted);
                    ui.label(RichText::new(&branch).color(p.fg).strong().size(12.2));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("-{}", total_del)).monospace().color(p.danger_fg).size(11.2));
                        ui.label(RichText::new(format!("+{}", total_add)).monospace().color(p.success_fg).size(11.2));
                    });
                });
                ui.add_space(6.0);
                if !self.diff_cache.0 {
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(10))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("当前工作目录还不是 Git 仓库，初始化后可解锁 Diff 对比、无痕快照与隔离 Worktree。")
                                    .color(p.fg_muted)
                                    .size(11.0),
                            );
                            ui.add_space(6.0);
                            if btn_secondary(ui, p, "一键初始化 Git (git init)").clicked() {
                                let ctx = ui.ctx().clone();
                                self.spawn_bg_io(
                                    &ctx,
                                    Some("正在后台初始化 Git 仓库...".into()),
                                    true,
                                    move |orch| {
                                        let cwd = orch.workspace_dir();
                                        Some(match std::process::Command::new("git").arg("init").current_dir(&cwd).output() {
                                            Ok(o) if o.status.success() => {
                                                "已成功初始化 Git 仓库，Diff 与无痕检查点已就绪！".into()
                                            }
                                            Ok(o) => format!(
                                                "git init 失败: {}",
                                                String::from_utf8_lossy(&o.stderr).trim()
                                            ),
                                            Err(e) => format!("未检测到 git 命令: {}", e),
                                        })
                                    },
                                );
                            }
                        });
                    ui.add_space(6.0);
                } else {
                    ui.horizontal(|ui| {
                        if btn_secondary(ui, p, "+ 隐式检查点").on_hover_text("Hidden Git Ref 无痕快照").clicked() {
                            let ctx = ui.ctx().clone();
                            self.spawn_bg_io(
                                &ctx,
                                Some("正在后台创建隐式快照...".into()),
                                false,
                                move |orch| {
                                    let cwd = orch.workspace_dir();
                                    Some(match create_hidden_checkpoint(&cwd, "manual", 0, "手动隐式检查点") {
                                        Some(cp) => {
                                            let short = cp.commit_hash.chars().take(7).collect::<String>();
                                            let _ = orch.store.add_checkpoint(&cp);
                                            format!("已创建隐式快照 {}", short)
                                        }
                                        None => "快照失败：请先提交一次初始 Commit 后再建无痕检查点".into(),
                                    })
                                },
                            );
                        }
                        if btn_ghost(ui, p, "↻").clicked() {
                            self.refresh_workspace_views();
                        }
                    });
                }
                // XyzCode Inline Git Commit / Push / PR Action Strip
                if self.diff_cache.0 {
                    ui.add_space(6.0);
                    Frame::NONE
                        .fill(p.input_bg)
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(9, 5))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.git_commit_msg)
                                    .hint_text(RichText::new("Commit 说明 / PR 标题...").color(p.fg_subtle).size(11.0))
                                    .font(egui::FontId::proportional(11.2))
                                    .text_color(p.fg)
                                    .frame(false)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let can_commit = !self.diff_cache.2.is_empty() && !self.git_commit_msg.trim().is_empty();
                        if btn_primary_kbd(ui, p, "Commit", None, can_commit)
                            .on_hover_text("暂存全部改动并提交到本地 Git 分支")
                            .clicked()
                            && can_commit
                        {
                            let msg = std::mem::take(&mut self.git_commit_msg);
                            let ctx = ui.ctx().clone();
                            self.spawn_bg_io(
                                &ctx,
                                Some("正在后台暂存并提交 Git Commit...".into()),
                                true,
                                move |orch| {
                                    Some(match git_commit_all(&orch.workspace_dir(), &msg) {
                                        Ok(out) => out,
                                        Err(e) => format!("提交失败: {}", e),
                                    })
                                },
                            );
                        }
                        if btn_secondary(ui, p, "Push").on_hover_text("推送当前分支到 origin").clicked() {
                            let ctx = ui.ctx().clone();
                            self.spawn_bg_io(
                                &ctx,
                                Some("正在后台推送当前分支到 origin...".into()),
                                false,
                                move |orch| {
                                    Some(match git_push_current(&orch.workspace_dir()) {
                                        Ok(out) => out,
                                        Err(e) => format!("Push 失败: {}", e),
                                    })
                                },
                            );
                        }
                        if btn_secondary(ui, p, "PR").on_hover_text("生成结构化 PR 摘要并预览提交").clicked() {
                            let ctx = ui.ctx().clone();
                            let pr_slot = Arc::clone(&self.bg_pr_draft_ready);
                            self.spawn_bg_io(
                                &ctx,
                                Some("正在后台汇总 Diff 生成 PR 摘要...".into()),
                                false,
                                move |orch| {
                                    let draft = orch.generate_workspace_pr_draft();
                                    if let Ok(mut slot) = pr_slot.lock() {
                                        *slot = Some(draft);
                                    }
                                    None
                                },
                            );
                        }
                    });
                }
                ui.add_space(10.0);

                // XyzCode `FILES N        View all` header
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("FILES  {}", self.diff_cache.2.len())).color(p.fg_subtle).strong().size(10.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "View all").clicked() {
                            self.selected_diff_file = None;
                            self.tab = MainTab::Chat;
                            self.split_diff_open = true;
                            self.show_hybrid_review_pane = false;
                            self.right_canvas_mode = focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff;
                            self.save_ui_prefs();
                        }
                    });
                });
                ui.add_space(4.0);

                egui::ScrollArea::vertical().id_salt("xyz_insp_files").show(ui, |ui| {
                    if self.diff_cache.2.is_empty() {
                        ui.label(RichText::new("暂无未提交变更").color(p.fg_subtle).size(11.8));
                    } else {
                        let files = self.diff_cache.2.clone();
                        for f in files {
                            let is_sel = self.selected_diff_file.as_deref() == Some(f.path.as_str());
                            let (dir_part, name_part) = match f.path.rsplit_once('/') {
                                Some((d, n)) => (d, n),
                                None => ("", f.path.as_str()),
                            };
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
                            if ui.is_rect_visible(rect) {
                                let pnt = ui.painter();
                                let bg = if is_sel {
                                    p.card_selected
                                } else if resp.hovered() {
                                    p.hover_bg
                                } else {
                                    Color32::TRANSPARENT
                                };
                                pnt.rect_filled(rect, CornerRadius::same(6), bg);
                                paint_icon(pnt, egui::pos2(rect.left() + 10.0, rect.center().y), NavIcon::File, p.fg_subtle);

                                // Right stats: separate emerald +N, crimson -M, real Git status badge (A/M/D/R)!
                                let (st_code, st_col) = match f.status.as_str() {
                                    "??" | "A" => ("A", p.success_fg),
                                    "D" => ("D", p.danger_fg),
                                    "R" => ("R", p.accent_fg),
                                    _ => ("M", p.warning_fg),
                                };
                                let m_x = rect.right() - 6.0;
                                pnt.text(
                                    egui::pos2(m_x, rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    st_code,
                                    egui::FontId::monospace(10.0),
                                    st_col,
                                );
                                let del_s = format!("-{}", f.deletions);
                                let del_g = pnt.layout_no_wrap(del_s, egui::FontId::monospace(10.2), p.danger_fg);
                                let del_right = m_x - 12.0;
                                pnt.galley(
                                    egui::pos2(del_right - del_g.size().x, rect.center().y - del_g.size().y / 2.0),
                                    del_g.clone(),
                                    p.danger_fg,
                                );
                                let add_s = format!("+{}", f.additions);
                                let add_g = pnt.layout_no_wrap(add_s, egui::FontId::monospace(10.2), p.success_fg);
                                let add_right = del_right - del_g.size().x - 4.0;
                                pnt.galley(
                                    egui::pos2(add_right - add_g.size().x, rect.center().y - add_g.size().y / 2.0),
                                    add_g.clone(),
                                    p.success_fg,
                                );

                                // Left two-tone filename (bright) + parent dir (muted subtle)
                                let left_avail = (add_right - add_g.size().x - rect.left() - 28.0).max(40.0);
                                let name_disp = truncate_chars(name_part, (left_avail / 7.0).max(6.0) as usize);
                                let name_g = pnt.layout_no_wrap(name_disp, egui::FontId::proportional(11.6), p.fg);
                                pnt.galley(
                                    egui::pos2(rect.left() + 22.0, rect.center().y - name_g.size().y / 2.0),
                                    name_g.clone(),
                                    p.fg,
                                );
                                let dir_avail = left_avail - name_g.size().x - 6.0;
                                if !dir_part.is_empty() && dir_avail > 28.0 {
                                    // Preserve tail directory segment (`…/orchestrator` vs `…/src`) so duplicate filenames disambiguate instantly!
                                    let max_c = (dir_avail / 6.0).max(5.0) as usize;
                                    let chars: Vec<char> = dir_part.chars().collect();
                                    let dir_disp = if chars.len() <= max_c {
                                        dir_part.to_string()
                                    } else {
                                        let tail_seg = dir_part.rsplit('/').next().unwrap_or(dir_part);
                                        let cand = format!("…/{}", tail_seg);
                                        if cand.chars().count() <= max_c {
                                            cand
                                        } else {
                                            format!(
                                                "…{}",
                                                chars[chars.len().saturating_sub(max_c.saturating_sub(1))..]
                                                    .iter()
                                                    .collect::<String>()
                                            )
                                        }
                                    };
                                    pnt.text(
                                        egui::pos2(rect.left() + 22.0 + name_g.size().x + 5.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        dir_disp,
                                        egui::FontId::proportional(10.5),
                                        p.fg_subtle,
                                    );
                                }
                            }
                            if resp.on_hover_text(&f.path).clicked() {
                                self.selected_diff_file = Some(f.path.clone());
                                self.tab = MainTab::Chat;
                                self.split_diff_open = true;
                                self.show_hybrid_review_pane = false;
                                self.right_canvas_mode = focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff;
                                self.save_ui_prefs();
                            }
                        }
                    }
                });
            }
            InspectorTab::FilesAndCkpt => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("/{}", self.rel_dir)).monospace().color(p.fg).strong().size(11.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "打开")
                            .on_hover_text("在系统文件资源管理器中打开当前目录（完整支持中文路径）")
                            .clicked()
                        {
                            let dir = if self.rel_dir.is_empty() {
                                self.orch.workspace_dir()
                            } else {
                                self.orch.workspace_dir().join(&self.rel_dir)
                            };
                            match reveal_in_file_manager(&dir) {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                        if btn_ghost(ui, p, "↻").clicked() {
                            self.refresh_workspace_views();
                        }
                        if !self.rel_dir.is_empty() && btn_ghost(ui, p, "上级").clicked() {
                            if let Some(pos) = self.rel_dir.rfind('/') {
                                self.rel_dir.truncate(pos);
                            } else {
                                self.rel_dir.clear();
                            }
                            self.refresh_workspace_views();
                        }
                    });
                });
                ui.add_space(6.0);
                egui::ScrollArea::vertical().id_salt("xyz_insp_tree").show(ui, |ui| {
                    let entries = self.file_entries.clone();
                    for e in entries {
                        let icon = if e.is_dir { NavIcon::Folder } else { NavIcon::File };
                        if chrome_sub_row(ui, p, icon, &e.name, e.git_status.as_deref().unwrap_or(""), false) {
                            if e.is_dir {
                                self.rel_dir = e.rel_path.clone();
                                self.refresh_workspace_views();
                            } else {
                                let full_path = self.orch.workspace_dir().join(&e.rel_path);
                                let ext = full_path
                                    .extension()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                let size_kb = fs::metadata(&full_path)
                                    .map(|m| m.len() as f64 / 1024.0)
                                    .unwrap_or(0.0);
                                if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif") {
                                    self.preview_file = Some((
                                        e.rel_path.clone(),
                                        format!(
                                            "[图像文件 · {} · {:.1} KB]\n支持点击上方「送 AI 识图」直接附带给多模态模型分析，或点「定位」在系统看图器打开。",
                                            ext.to_uppercase(),
                                            size_kb
                                        ),
                                    ));
                                } else {
                                    match fs::read_to_string(&full_path) {
                                        Ok(txt) => {
                                            self.preview_file = Some((e.rel_path.clone(), txt.chars().take(6000).collect()));
                                        }
                                        Err(_) => {
                                            // XyzCode defense: explicit readable notice for binary/PDF files instead of silent blank!
                                            self.preview_file = Some((
                                                e.rel_path.clone(),
                                                format!(
                                                    "[非纯文本 / 二进制文件 · {} · {:.1} KB]\n无法以 UTF-8 文本预览；可点击上方「定位」用系统默认应用打开。",
                                                    if ext.is_empty() { "BIN".into() } else { ext.to_uppercase() },
                                                    size_kb
                                                ),
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some((path, content)) = self.preview_file.clone() {
                        ui.add_space(8.0);
                        hairline_divider(ui, p);
                        ui.add_space(6.0);
                        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                        let is_img = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif");
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(truncate_chars(&path, 16)).monospace().color(p.fg).size(11.0))
                                .on_hover_text(&path);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").clicked() {
                                    self.preview_file = None;
                                }
                                if btn_ghost(ui, p, "定位")
                                    .on_hover_text("在文件资源管理器中定位并选中此文件")
                                    .clicked()
                                {
                                    let full = self.orch.workspace_dir().join(&path);
                                    match reveal_in_file_manager(&full) {
                                        Ok(m) => self.set_toast(m),
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                                if is_img && btn_ghost(ui, p, "识图").clicked() {
                                    let full = self.orch.workspace_dir().join(&path);
                                    match load_image_attachment(&full, Some(&path)) {
                                        Ok(att) => {
                                            self.pending_images.push(att);
                                            self.tab = MainTab::Chat;
                                            self.set_toast(format!("已将图像 {} 附加到主对话识图区", path));
                                        }
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                            });
                        });
                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                            ui.label(RichText::new(&content).monospace().color(p.fg_muted).size(10.5));
                        });
                    }
                    ui.add_space(10.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    let ckpts = self.orch.store.list_checkpoints(None);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("CHECKPOINTS ({})", ckpts.len())).color(p.fg_subtle).strong().size(10.4));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "扁平 GC")
                                .on_hover_text("F5 GlideFS 扁平快照瘦身：保留钉选里程碑 + 最新 10 份并清理死块")
                                .clicked()
                            {
                                let rpt = self.orch.run_checkpoint_flat_gc(10, true);
                                self.set_toast(rpt.summary);
                            }
                        });
                    });
                    for cp in ckpts.into_iter().take(12) {
                        ui.horizontal(|ui| {
                            let pin_lbl = if cp.pinned { "★" } else { "☆" };
                            if btn_ghost(ui, p, pin_lbl).on_hover_text("钉选里程碑（防扁平 GC 清理）").clicked() {
                                if let Ok(now_pinned) = self.orch.toggle_checkpoint_pin(&cp.id) {
                                    self.set_toast(if now_pinned { "已钉选此快照里程碑" } else { "已取消快照钉选" });
                                }
                            }
                            ui.label(RichText::new(truncate_chars(&cp.summary, 18)).color(p.fg_muted).size(11.0))
                                .on_hover_text(&cp.summary);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                let confirming = self.pending_rollback_ckpt_id.as_deref() == Some(cp.id.as_str());
                                if confirming {
                                    if btn_ghost(ui, p, "取消").clicked() {
                                        self.pending_rollback_ckpt_id = None;
                                    }
                                    if btn_tone(ui, p, "确认回滚", Tone::Danger)
                                        .on_hover_text("二次确认：将工作区文件回滚到此快照")
                                        .clicked()
                                    {
                                        self.pending_rollback_ckpt_id = None;
                                        let cp_id = cp.id.clone();
                                        let ctx = ui.ctx().clone();
                                        self.spawn_bg_io(
                                            &ctx,
                                            Some("正在后台回滚隐式检查点...".into()),
                                            true,
                                            move |orch| {
                                                Some(match orch.rollback_checkpoint(&cp_id) {
                                                    Ok(m) => m,
                                                    Err(e) => e,
                                                })
                                            },
                                        );
                                    }
                                } else if btn_ghost(ui, p, "回滚")
                                    .on_hover_text("回滚工作区到此隐式检查点（需二次确认）")
                                    .clicked()
                                {
                                    self.pending_rollback_ckpt_id = Some(cp.id.clone());
                                }
                            });
                        });
                    }
                });
            }
            InspectorTab::Terminal => {
                ui.label(RichText::new("NATIVE TERMINAL").color(p.fg_subtle).strong().size(10.8));
                ui.add_space(4.0);
                let te = studio_text_input(ui, p, &mut self.term_cmd, "cargo test / git status", false, f32::INFINITY);
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.term_cmd.trim().is_empty() {
                    let cmd = std::mem::take(&mut self.term_cmd);
                    let ctx = ui.ctx().clone();
                    self.spawn_bg_io(
                        &ctx,
                        Some(format!("正在后台执行: {}", truncate_chars(&cmd, 24))),
                        true,
                        move |orch| {
                            let (code, _) = orch.run_terminal(&cmd);
                            Some(format!("终端命令已完成 (exit {})", code))
                        },
                    );
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("xyz_insp_term").show(ui, |ui| {
                    let hist = self.orch.terminal_history.lock().map(|h| h.clone()).unwrap_or_default();
                    for (cmd, output, code) in hist {
                        Frame::NONE
                            .fill(p.card)
                            .corner_radius(CornerRadius::same(7))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new(format!("$ {} (exit {})", cmd, code)).monospace().color(p.fg).size(11.0));
                                    if !output.is_empty() {
                                        ui.label(RichText::new(&output).monospace().color(p.fg_muted).size(10.4));
                                    }
                                });
                            });
                        ui.add_space(5.0);
                    }
                });
            }
            InspectorTab::Memory => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◆ 4路召回 X光透视 · FTS5").color(p.fg_subtle).strong().size(10.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "大脑面板").clicked() {
                            self.tab = MainTab::Bank;
                            self.bank_show_epistemic = true;
                            self.bank_show_lenses = false;
                        }
                    });
                });
                ui.add_space(4.0);
                let qr = studio_text_input(ui, p, &mut self.recall_query, "输入关键词/时间词回车秒搜...", false, f32::INFINITY);
                if qr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let q = self.recall_query.clone();
                    self.recall_hits = self.orch.store.search_recall(&q, None, 1);
                    let _ = self.orch.epistemic_recall(None, &q, None, 6, false);
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().id_salt("xyz_insp_mem").show(ui, |ui| {
                    // 1. Live 4-Way Epistemic Recall X-Ray (`SearchTrace`)
                    if let Some(trace) = self.orch.last_recall_trace() {
                        Frame::NONE
                            .fill(p.card)
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!(
                                            "最近召回 {:.1}ms · 命中 {} · 硬指令 {}",
                                            trace.elapsed_ms,
                                            trace.hits.len(),
                                            trace.directives_applied
                                        ))
                                        .color(p.fg)
                                        .strong()
                                        .size(11.0),
                                    );
                                    let arm_line = format!(
                                        "语义:{} · BM25:{} · 图谱:{} · 时间:{}",
                                        trace.arm_counts.get("semantic").copied().unwrap_or(0),
                                        trace.arm_counts.get("bm25").copied().unwrap_or(0),
                                        trace.arm_counts.get("graph").copied().unwrap_or(0),
                                        trace.arm_counts.get("temporal").copied().unwrap_or(0),
                                    );
                                    ui.label(RichText::new(arm_line).color(p.fg_subtle).size(10.2));
                                    if let Some(ref tw) = trace.temporal_window {
                                        ui.label(RichText::new(format!("时间窗: {}", tw)).color(p.accent_fg).size(10.2));
                                    }
                                    ui.add_space(4.0);
                                    for hit in trace.hits.iter().take(5) {
                                        let ranks: String = hit
                                            .source_ranks
                                            .iter()
                                            .map(|(k, r)| format!("{}#{}", k, r))
                                            .collect::<Vec<_>>()
                                            .join(" ");
                                        ui.label(
                                            RichText::new(format!(
                                                "#{} [{}] {} ({:.0}%)",
                                                hit.final_rank,
                                                hit.fact_type.zh_label(),
                                                ranks,
                                                hit.weights.final_weight * 100.0
                                            ))
                                            .color(p.fg)
                                            .strong()
                                            .size(10.4),
                                        );
                                        ui.label(
                                            RichText::new(truncate_chars(&hit.content, 84))
                                                .color(p.fg_muted)
                                                .size(10.6),
                                        );
                                        ui.horizontal(|ui| {
                                            if btn_ghost(ui, p, "★硬指令").clicked() {
                                                let _ = self.orch.add_bank_directive(
                                                    Some(&trace.bank_id),
                                                    "透视置顶",
                                                    &hit.content,
                                                    9,
                                                );
                                                self.set_toast("已置顶为最高优先级硬指令！");
                                            }
                                            if btn_ghost(ui, p, "×撤销").clicked() {
                                                if let Ok(cleaned) = self.orch.epistemic_retract(&hit.unit_id) {
                                                    self.set_toast(format!(
                                                        "已撤销 {} 并洗净 {} 张活体页死引用",
                                                        hit.unit_id, cleaned
                                                    ));
                                                }
                                            }
                                            if let Some(turn_n) = hit.source_turn {
                                                if btn_ghost(ui, p, &format!("→#{}", turn_n)).clicked() {
                                                    self.recall_hits = self
                                                        .orch
                                                        .store
                                                        .search_recall(&hit.content.chars().take(18).collect::<String>(), None, 1);
                                                }
                                            }
                                        });
                                        ui.add_space(3.0);
                                    }
                                });
                            });
                        ui.add_space(6.0);
                    }
                    for h in &self.recall_hits {
                        ui.label(RichText::new(format!("Turn #{} · {}", h.turn, h.role)).color(p.fg).strong().size(11.0));
                        ui.label(RichText::new(&h.snippet).color(p.fg_muted).size(11.0));
                        ui.add_space(5.0);
                    }
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    ui.label(RichText::new("70/30 LEDGER").color(p.fg_subtle).strong().size(10.5));
                    for item in self.orch.store.list_ledger(true) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("[{}] {}", item.kind, item.content)).color(p.fg_muted).size(11.0));
                        });
                    }
                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    ui.label(RichText::new("DEAD-END TOMBSTONES").color(p.fg_subtle).strong().size(10.5));
                    for de in self.orch.store.list_dead_ends() {
                        ui.label(RichText::new(format!("× {} -> {}", de.problem, de.reason)).color(p.danger_fg).size(11.0));
                    }
                });
            }
        }
    }

}
