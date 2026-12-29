//! Center-Right `All Changes` syntax-highlighted Diff pane & inline AI Note Bubble.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_ghost, btn_primary_kbd, hairline_divider, chrome_pane_tab, pill_badge, studio_text_input,
    syntax_highlight_code_job, truncate_chars, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::git::{
    discard_diff_hunk_by_header, revert_single_file, stage_diff_hunk_by_header, FileDiff,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

fn take_diff_ws_refresh(ctx: &egui::Context) -> bool {
    let flag = ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(egui::Id::new("xyz_t4_pending_ws_refresh"), || {
            Arc::new(AtomicBool::new(false))
        })
        .clone()
    });
    flag.swap(false, Ordering::SeqCst)
}

fn diff_ws_refresh_flag(ctx: &egui::Context) -> Arc<AtomicBool> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(egui::Id::new("xyz_t4_pending_ws_refresh"), || {
            Arc::new(AtomicBool::new(false))
        })
        .clone()
    })
}

fn is_confirm_armed(ctx: &egui::Context, id_key: &str, target: &str) -> bool {
    let now = ctx.input(|i| i.time);
    ctx.data(|d| {
        d.get_temp::<(String, f64)>(egui::Id::new(id_key))
            .map(|(k, exp)| k == target && now < exp)
            .unwrap_or(false)
    })
}

fn arm_confirm(ctx: &egui::Context, id_key: &str, target: String) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(id_key), (target, now + 5.0)));
}

fn clear_confirm(ctx: &egui::Context, id_key: &str) {
    ctx.data_mut(|d| d.remove::<(String, f64)>(egui::Id::new(id_key)));
}

impl FocusDeckApp {
    /// XyzCode Center-Right `All Changes` Split Diff Pane with line numbers & inline Note Bubble.
    pub(super) fn render_diff_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        pane_w: f32,
        pane_h: f32,
    ) {
        if take_diff_ws_refresh(ctx) {
            self.refresh_workspace_views();
        }
        // Adaptive Right-Pane Tab Strip (`All Changes` / `红蓝修订` / `分镜·参考墙` / `决策矩阵`)
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 0, ne: 14, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.set_width((pane_w - 20.0).max(100.0));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    let code_label = if let Some(ref sf) = self.selected_diff_file {
                        truncate_chars(sf.rsplit('/').next().unwrap_or(sf), 12)
                    } else {
                        "Diff".into()
                    };
                    if chrome_pane_tab(
                        ui,
                        p,
                        &code_label,
                        if !self.show_hybrid_review_pane
                            && self.right_canvas_mode == focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff
                        {
                            Some(p.success)
                        } else {
                            None
                        },
                        !self.show_hybrid_review_pane
                            && self.right_canvas_mode == focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff,
                    ) {
                        self.show_hybrid_review_pane = false;
                        self.right_canvas_mode = focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff;
                    }
                    let rev_cnt = self
                        .latest_review_snap
                        .as_ref()
                        .map(|s| s.findings.len())
                        .unwrap_or(0);
                    let rev_tab_lbl = if rev_cnt > 0 {
                        format!("审阅台 ({})", rev_cnt)
                    } else {
                        "审阅台".to_string()
                    };
                    if chrome_pane_tab(
                        ui,
                        p,
                        &rev_tab_lbl,
                        if self.show_hybrid_review_pane {
                            Some(p.accent)
                        } else if rev_cnt > 0 {
                            Some(p.warning)
                        } else {
                            None
                        },
                        self.show_hybrid_review_pane,
                    ) {
                        self.show_hybrid_review_pane = true;
                        if self.latest_review_snap.is_none() {
                            self.latest_review_snap = Some(self.orch.run_hybrid_workspace_review());
                        }
                    }
                    for (kind, lbl) in [
                        (focusdeck_core::professions::WorkspaceCanvasKind::RedlineDoc, "红蓝"),
                        (focusdeck_core::professions::WorkspaceCanvasKind::Storyboard, "分镜"),
                        (focusdeck_core::professions::WorkspaceCanvasKind::DecisionMatrix, "矩阵"),
                    ] {
                        let is_cur = !self.show_hybrid_review_pane
                            && (self.right_canvas_mode == kind
                                || (kind == focusdeck_core::professions::WorkspaceCanvasKind::DecisionMatrix
                                    && self.right_canvas_mode == focusdeck_core::professions::WorkspaceCanvasKind::ChecklistBoard));
                        if chrome_pane_tab(ui, p, lbl, if is_cur { Some(p.accent) } else { None }, is_cur) {
                            self.show_hybrid_review_pane = false;
                            self.right_canvas_mode = kind;
                        }
                    }
                    if !self.show_hybrid_review_pane
                        && self.right_canvas_mode == focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff
                        && self.selected_diff_file.is_some()
                        && btn_ghost(ui, p, "全部").clicked()
                    {
                        self.selected_diff_file = None;
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").on_hover_text("收起右侧分屏").clicked() {
                            self.split_diff_open = false;
                            self.save_ui_prefs();
                        }
                        if !self.show_hybrid_review_pane
                            && self.right_canvas_mode == focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff
                        {
                            ui.add_space(4.0);
                            if btn_ghost(ui, p, "↻").on_hover_text("刷新 Git Diff").clicked() {
                                self.refresh_workspace_views();
                            }
                            if !self.diff_cache.2.is_empty()
                                && btn_ghost(ui, p, "PR")
                                    .on_hover_text("一键汇总 Diff 与单测验证证据生成 PR 摘要")
                                    .clicked()
                            {
                                self.pr_draft_modal = Some(self.orch.generate_workspace_pr_draft());
                            }
                        }
                    });
                });
            });
        hairline_divider(ui, p);

        if self.show_hybrid_review_pane {
            self.render_hybrid_review_pane(ui, ctx, p, pane_w);
            return;
        }
        if self.right_canvas_mode != focusdeck_core::professions::WorkspaceCanvasKind::CodeDiff {
            self.render_adaptive_right_canvas(ui, ctx, p, pane_w, pane_h);
            return;
        }

        // Sub-header: `N changed files vs main  +X -Y  [Collapse All]  [Filter]`
        let branch = if self.diff_cache.1.is_empty() { "main" } else { &self.diff_cache.1 };
        let sum_add: usize = self.diff_cache.2.iter().map(|f| f.additions).sum();
        let sum_del: usize = self.diff_cache.2.iter().map(|f| f.deletions).sum();
        let all_collapsed = !self.diff_cache.2.is_empty()
            && self.diff_cache.2.iter().all(|f| self.collapsed_diff_files.contains(&f.path));
        Frame::NONE
            .fill(p.canvas)
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.label(
                        RichText::new(format!("{} files · {}", self.diff_cache.2.len(), truncate_chars(branch, 12)))
                            .color(p.fg_muted)
                            .size(11.3),
                    );
                    if sum_add > 0 || sum_del > 0 {
                        ui.label(RichText::new(format!("+{}", sum_add)).monospace().color(p.success_fg).size(11.0));
                        ui.label(RichText::new(format!("-{}", sum_del)).monospace().color(p.danger_fg).size(11.0));
                    }
                    if !self.diff_cache.2.is_empty()
                        && btn_ghost(ui, p, if all_collapsed { "展开" } else { "折叠" })
                            .on_hover_text(if all_collapsed { "展开全部变更文件" } else { "折叠全部变更文件" })
                            .clicked()
                    {
                        if all_collapsed {
                            self.collapsed_diff_files.clear();
                        } else {
                            for f in &self.diff_cache.2 {
                                self.collapsed_diff_files.insert(f.path.clone());
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(4.0);
                        Frame::NONE
                            .fill(p.input_bg)
                            .corner_radius(CornerRadius::same(6))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::symmetric(7, 3))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.diff_filter)
                                        .hint_text(RichText::new("过滤文件...").color(p.fg_subtle).size(11.0))
                                        .font(egui::FontId::proportional(11.2))
                                        .text_color(p.fg)
                                        .frame(false)
                                        .desired_width(74.0),
                                );
                            });
                    });
                });
            });
        hairline_divider(ui, p);

        let body_h = ui.available_height().max(160.0);
        egui::ScrollArea::both()
            .id_salt("xyz_all_changes_scroll")
            .auto_shrink([false, false])
            .max_height(body_h)
            .show(ui, |ui| {
                if !self.diff_cache.0 {
                    Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                        ui.label(RichText::new("当前目录尚未初始化 Git 仓库。").color(p.fg_subtle));
                    });
                    return;
                }
                if self.diff_cache.2.is_empty() {
                    Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                        ui.label(RichText::new("工作区干净，暂无未提交变更。").color(p.success_fg));
                    });
                    return;
                }

                let fq = self.diff_filter.trim().to_lowercase();
                let files: Vec<FileDiff> = self
                    .diff_cache
                    .2
                    .iter()
                    .filter(|f| self.selected_diff_file.as_ref().map(|s| s == &f.path).unwrap_or(true))
                    .filter(|f| fq.is_empty() || f.path.to_lowercase().contains(&fq))
                    .cloned()
                    .collect();

                if files.is_empty() {
                    if !fq.is_empty() {
                        Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("未找到匹配「{}」的变更文件。", self.diff_filter.trim()))
                                    .color(p.fg_subtle)
                                    .size(12.0),
                            );
                        });
                        return;
                    } else if self.selected_diff_file.is_some() {
                        // Selected file was reverted or committed cleanly — return to All Changes automatically
                        self.selected_diff_file = None;
                        Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                            ui.label(RichText::new("该文件已无未提交变更，已返回全部变更列表。").color(p.fg_subtle).size(12.0));
                        });
                        return;
                    }
                }

                for f in files {
                    let is_collapsed = self.collapsed_diff_files.contains(&f.path);
                    ui.add_space(6.0);
                    // Crisp Apple/Linear File Diff Header Strip (`▾ src/checkout/total.ts     +2 -4  撤销`)
                    Frame::NONE
                        .fill(p.tab_strip)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.allocate_ui(Vec2::new((pane_w - 24.0).max(140.0), 22.0), |ui| {
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let rev_armed = is_confirm_armed(ctx, "xyz_confirm_revert_file", &f.path);
                                    let rev_btn = if rev_armed {
                                        ui.add(
                                            egui::Button::new(RichText::new("确认撤销?").color(p.danger_fg).strong().size(10.6))
                                                .fill(p.danger_surface)
                                                .stroke(Stroke::new(1.0_f32, p.danger))
                                                .corner_radius(CornerRadius::same(5)),
                                        )
                                        .on_hover_text("再次点击确认丢弃此文件全部未提交改动")
                                    } else {
                                        btn_ghost(ui, p, "撤销").on_hover_text("撤销此文件未提交修改（需二次确认）")
                                    };
                                    if rev_btn.clicked() {
                                        if rev_armed {
                                            clear_confirm(ctx, "xyz_confirm_revert_file");
                                            if self.selected_diff_file.as_deref() == Some(f.path.as_str()) {
                                                self.selected_diff_file = None;
                                            }
                                            let cwd = self.orch.workspace_dir();
                                            let fpath = f.path.clone();
                                            let toast = Arc::clone(&self.toast);
                                            let rflag = diff_ws_refresh_flag(ctx);
                                            let c = ctx.clone();
                                            self.set_toast(format!("正在撤销 {} …", fpath));
                                            self.rt.spawn(async move {
                                                let res = tokio::task::spawn_blocking(move || revert_single_file(&cwd, &fpath))
                                                    .await
                                                    .unwrap_or_else(|e| Err(format!("任务异常: {}", e)));
                                                if let Ok(mut t) = toast.lock() {
                                                    *t = Some(match res {
                                                        Ok(m) => m,
                                                        Err(e) => e,
                                                    });
                                                }
                                                rflag.store(true, Ordering::SeqCst);
                                                c.request_repaint();
                                            });
                                        } else {
                                            arm_confirm(ctx, "xyz_confirm_revert_file", f.path.clone());
                                            self.set_toast(format!("再次点击「确认撤销?」丢弃「{}」未提交改动（5 秒内有效）", f.path));
                                        }
                                    }
                                    ui.label(RichText::new(format!("-{}", f.deletions)).monospace().color(p.danger_fg).size(11.4));
                                    ui.label(RichText::new(format!("+{}", f.additions)).monospace().color(p.success_fg).size(11.4));
                                    ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                        let caret = if is_collapsed { "▸" } else { "▾" };
                                        if ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(format!("{} {}", caret, &f.path))
                                                        .monospace()
                                                        .color(p.fg)
                                                        .size(11.6),
                                                )
                                                .truncate()
                                                .sense(Sense::click()),
                                            )
                                            .on_hover_text("点击展开/折叠此文件 Diff")
                                            .clicked()
                                        {
                                            if is_collapsed {
                                                self.collapsed_diff_files.remove(&f.path);
                                            } else {
                                                self.collapsed_diff_files.insert(f.path.clone());
                                            }
                                        }
                                    });
                                });
                            });
                        });
                    hairline_divider(ui, p);
                    if is_collapsed {
                        continue;
                    }

                    // XyzCode Line-Numbered Diff Rows + P0-4 Granular Hunk-Level Stage / Discard / Side-Ask
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut line_no: usize = 0;
                    let mut hunk_counter: usize = 0;
                    let max_show = 160usize;
                    let total_lines = f.lines.len();
                    for (idx, dl) in f.lines.iter().take(max_show).enumerate() {
                        if dl.text.starts_with("diff --git")
                            || dl.text.starts_with("index ")
                            || dl.text.starts_with("--- ")
                            || dl.text.starts_with("+++ ")
                        {
                            continue;
                        }
                        let this_hunk_idx = if dl.kind == '@' {
                            let cur = hunk_counter;
                            hunk_counter += 1;
                            if let Some(plus_pos) = dl.text.find('+') {
                                let num_str: String = dl.text[plus_pos + 1..]
                                    .chars()
                                    .take_while(|c| c.is_ascii_digit())
                                    .collect();
                                if let Ok(n) = num_str.parse::<usize>() {
                                    line_no = n.saturating_sub(1);
                                }
                            }
                            Some(cur)
                        } else {
                            if dl.kind != '-' {
                                line_no += 1;
                            }
                            None
                        };

                        let (row_bg, txt_col, gutter_sign) = match dl.kind {
                            '+' => (p.diff_add_bg, p.diff_add_fg, "+"),
                            '-' => (p.diff_del_bg, p.diff_del_fg, "-"),
                            '@' => (p.diff_hunk_bg, p.diff_hunk_fg, " "),
                            _ => (Color32::TRANSPARENT, p.fg_muted, " "),
                        };
                        let num_txt = if dl.kind == '@' || dl.kind == '-' {
                            "   ".to_string()
                        } else {
                            format!("{:>3}", line_no)
                        };

                        let row_frame = Frame::NONE
                            .fill(row_bg)
                            .inner_margin(Margin { left: 8, right: 12, top: 1, bottom: 1 })
                            .show(ui, |ui| {
                                ui.set_min_width((pane_w - 16.0).max(140.0));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(RichText::new(&num_txt).monospace().color(p.fg_subtle).size(11.0));
                                    // Crisp 1px vertical gutter seam between line numbers and code
                                    let (g_rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 15.0), Sense::hover());
                                    ui.painter().line_segment(
                                        [egui::pos2(g_rect.center().x, g_rect.top()), egui::pos2(g_rect.center().x, g_rect.bottom())],
                                        Stroke::new(1.0_f32, p.divider),
                                    );
                                    ui.label(RichText::new(gutter_sign).monospace().color(txt_col).size(11.0));
                                    let code_str = if dl.kind == '+' || dl.kind == '-' {
                                        dl.text.get(1..).unwrap_or(&dl.text)
                                    } else {
                                        dl.text.as_str()
                                    };
                                    if let Some(h_idx) = this_hunk_idx {
                                        ui.allocate_ui(Vec2::new((pane_w - 104.0).max(140.0), 20.0), |ui| {
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                ui.spacing_mut().item_spacing.x = 3.0;
                                                if f.status != "??" {
                                                    let hunk_key = format!("{}#{}", f.path, h_idx);
                                                    let disc_armed = is_confirm_armed(ctx, "xyz_confirm_discard_hunk", &hunk_key);
                                                    let disc_btn = if disc_armed {
                                                        ui.add(
                                                            egui::Button::new(RichText::new("确认撤回?").color(p.danger_fg).strong().size(10.2))
                                                                .fill(p.danger_surface)
                                                                .stroke(Stroke::new(1.0_f32, p.danger))
                                                                .corner_radius(CornerRadius::same(4)),
                                                        )
                                                        .on_hover_text("再次点击确认精准撤销此变更块")
                                                    } else {
                                                        ui.add(
                                                            egui::Button::new(RichText::new("撤回").color(p.fg_subtle).size(10.4))
                                                                .fill(Color32::TRANSPARENT)
                                                                .stroke(Stroke::NONE)
                                                                .corner_radius(CornerRadius::same(4)),
                                                        )
                                                        .on_hover_text("精准撤销此变更块（需二次确认）")
                                                    };
                                                    if disc_btn.clicked() {
                                                        if disc_armed {
                                                            clear_confirm(ctx, "xyz_confirm_discard_hunk");
                                                            let cwd = self.orch.workspace_dir();
                                                            let fpath = f.path.clone();
                                                            let hdr = dl.text.clone();
                                                            let toast = Arc::clone(&self.toast);
                                                            let rflag = diff_ws_refresh_flag(ctx);
                                                            let c = ctx.clone();
                                                            self.set_toast("正在后台撤回此变更块…");
                                                            self.rt.spawn(async move {
                                                                let res = tokio::task::spawn_blocking(move || {
                                                                    discard_diff_hunk_by_header(&cwd, &fpath, &hdr, h_idx)
                                                                })
                                                                .await
                                                                .unwrap_or_else(|e| Err(format!("任务异常: {}", e)));
                                                                if let Ok(mut t) = toast.lock() {
                                                                    *t = Some(match res {
                                                                        Ok(m) => m,
                                                                        Err(e) => e,
                                                                    });
                                                                }
                                                                rflag.store(true, Ordering::SeqCst);
                                                                c.request_repaint();
                                                            });
                                                        } else {
                                                            arm_confirm(ctx, "xyz_confirm_discard_hunk", hunk_key);
                                                            self.set_toast("再次点击「确认撤回?」精准丢弃此变更块（5 秒内有效）");
                                                        }
                                                    }
                                                    if ui
                                                        .add(
                                                            egui::Button::new(RichText::new("暂存").color(p.success_fg).strong().size(10.4))
                                                                .fill(Color32::TRANSPARENT)
                                                                .stroke(Stroke::NONE)
                                                                .corner_radius(CornerRadius::same(4)),
                                                        )
                                                        .on_hover_text("精准暂存此变更块到 Git 暂存区")
                                                        .clicked()
                                                    {
                                                        let cwd = self.orch.workspace_dir();
                                                        let fpath = f.path.clone();
                                                        let hdr = dl.text.clone();
                                                        let toast = Arc::clone(&self.toast);
                                                        let rflag = diff_ws_refresh_flag(ctx);
                                                        let c = ctx.clone();
                                                        self.rt.spawn(async move {
                                                            let res = tokio::task::spawn_blocking(move || {
                                                                stage_diff_hunk_by_header(&cwd, &fpath, &hdr, h_idx)
                                                            })
                                                            .await
                                                            .unwrap_or_else(|e| Err(format!("任务异常: {}", e)));
                                                            if let Ok(mut t) = toast.lock() {
                                                                *t = Some(match res {
                                                                    Ok(m) => m,
                                                                    Err(e) => e,
                                                                });
                                                            }
                                                            rflag.store(true, Ordering::SeqCst);
                                                            c.request_repaint();
                                                        });
                                                    }
                                                }
                                                if ui
                                                    .add(
                                                        egui::Button::new(RichText::new("旁问").color(p.accent_fg).size(10.4))
                                                            .fill(Color32::TRANSPARENT)
                                                            .stroke(Stroke::NONE)
                                                            .corner_radius(CornerRadius::same(4)),
                                                    )
                                                    .on_hover_text("将该 Hunk 发往 /side 零污染旁白抽屉解释风险")
                                                    .clicked()
                                                {
                                                    self.show_side_drawer = true;
                                                    let q = format!("请简洁解释 `{}` 处改动 `{}` 的意图与潜在风险。", f.path, code_str);
                                                    self.ask_side_async(q, ctx);
                                                }
                                                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(truncate_chars(code_str, 22))
                                                                .monospace()
                                                                .color(txt_col)
                                                                .size(10.8),
                                                        )
                                                        .truncate()
                                                        .sense(Sense::click()),
                                                    )
                                                })
                                                .inner
                                            })
                                            .inner
                                        })
                                        .inner
                                    } else {
                                        let job = syntax_highlight_code_job(p, &f.path, code_str, txt_col);
                                        ui.add(egui::Label::new(job).sense(Sense::click()))
                                    }
                                })
                                .inner
                            });
                        // Crisp 2px left semantic gutter accent bar on + / - rows
                        if dl.kind == '+' || dl.kind == '-' {
                            let r = row_frame.response.rect;
                            let bar_c = if dl.kind == '+' { p.success } else { p.danger };
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(r.min, Vec2::new(2.0, r.height())),
                                CornerRadius::ZERO,
                                bar_c,
                            );
                        }
                        let row_resp = row_frame.inner;

                        if row_resp.on_hover_text("点击写行级批注直发主控 Agent").clicked() {
                            self.annotate_target = Some((f.path.clone(), idx, dl.text.clone()));
                        }

                        // XyzCode Inline Floating Annotation Bubble directly under the clicked line (inline diff review)
                        if let Some((ref af, aidx, ref al)) = self.annotate_target.clone() {
                            if af == &f.path && aidx == idx {
                                Frame::NONE
                                    .inner_margin(Margin::symmetric(16, 6))
                                    .show(ui, |ui| {
                                        Frame::NONE
                                            .fill(p.card)
                                            .corner_radius(CornerRadius::same(10))
                                            .stroke(Stroke::new(1.0_f32, p.border_strong))
                                            .inner_margin(Margin::symmetric(12, 10))
                                            .show(ui, |ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(format!("Note line {}", line_no.max(1)))
                                                                .color(p.fg)
                                                                .strong()
                                                                .size(12.0),
                                                        );
                                                        pill_badge(ui, p, "AI note", Tone::Purple);
                                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                            if btn_ghost(ui, p, "×").clicked() {
                                                                self.annotate_target = None;
                                                            }
                                                        });
                                                    });
                                                    ui.add_space(5.0);
                                                    studio_text_input(
                                                        ui,
                                                        p,
                                                        &mut self.annotate_note,
                                                        "输入精修意见，直发给 Agent...",
                                                        false,
                                                        f32::INFINITY,
                                                    );
                                                    ui.add_space(6.0);
                                                    ui.horizontal(|ui| {
                                                        let ok = !self.annotate_note.trim().is_empty();
                                                        if btn_primary_kbd(ui, p, "发给 Agent", None, ok).clicked() && ok {
                                                            let note = std::mem::take(&mut self.annotate_note);
                                                            let orch = Arc::clone(&self.orch);
                                                            let toast = Arc::clone(&self.toast);
                                                            let f_path = af.clone();
                                                            let l_txt = al.clone();
                                                            let c = ctx.clone();
                                                            self.rt.spawn(async move {
                                                                let res = orch.send_diff_line_annotation(&f_path, &l_txt, &note).await;
                                                                if let Ok(mut t) = toast.lock() {
                                                                    *t = Some(match res {
                                                                        Ok(_) => "已将行级批注发送给 Agent！".into(),
                                                                        Err(e) => format!("发送行级批注失败: {}", e),
                                                                    });
                                                                }
                                                                c.request_repaint();
                                                            });
                                                            self.annotate_target = None;
                                                            self.set_toast("正在发送行级批注给 Agent…");
                                                        }
                                                        if btn_ghost(ui, p, "取消").clicked() {
                                                            self.annotate_target = None;
                                                        }
                                                    });
                                                });
                                            });
                                    });
                            }
                        }
                    }
                    if total_lines > max_show {
                        Frame::NONE
                            .inner_margin(Margin::symmetric(12, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "… 还有 {} 行未展开（完整变更可通过顶部「生成 PR」或终端 `git diff` 查看）",
                                        total_lines - max_show
                                    ))
                                    .color(p.fg_subtle)
                                    .size(10.8),
                                );
                            });
                    }
                    ui.add_space(8.0);
                }
            });
    }

}
