//! Column 1 (44px Orca App Rail) and Column 2 (234px Agents & Projects/Worktrees Sidebar).

use crate::state::{FocusDeckApp, InspectorTab, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    app_rail_icon_btn, btn_ghost, companion_sidebar_habitat, hairline_divider, orca_bot_row,
    orca_sub_row, paint_species_creature, studio_text_input, theme_toggle_pill, truncate_chars,
    CompanionHabitatEvent, NavIcon,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::CompanionAction;
use focusdeck_core::git::remove_git_worktree;
use focusdeck_core::types::{
    InteractionMode, NotifyChannelConfig, OutboxItem, ProviderConfig, RealRoiSummary, Task,
};

impl FocusDeckApp {
    pub(super) fn render_app_rail(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        unread_l2: &[OutboxItem],
        active_workers: usize,
        providers: &[ProviderConfig],
    ) {        // ====================================================================
        // COLUMN 1: FAR-LEFT 44px ORCA APP RAIL (Icons Only)
        // ====================================================================
        egui::SidePanel::left("orca_app_rail")
            .resizable(false)
            .show_separator_line(false)
            .exact_width(44.0)
            .frame(
                Frame::NONE
                    .fill(p.shell)
                    .inner_margin(Margin::symmetric(6, 10)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    // Dual-Theme Adaptive Brand Logo (Light: V07 鼠尾草晴岚 / Dark: V10 翡翠深谷双芒)
                    let active_logo = if self.dark_mode {
                        self.logo_dark_tex.as_ref().or(self.logo_light_tex.as_ref())
                    } else {
                        self.logo_light_tex.as_ref().or(self.logo_dark_tex.as_ref())
                    };
                    if let Some(tex) = active_logo {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::splat(28.0))
                                .corner_radius(CornerRadius::same(7)),
                        )
                        .on_hover_text(if self.dark_mode {
                            "XyzCode · 翡翠深谷双芒徽标 (深色专属)"
                        } else {
                            "XyzCode · 鼠尾草晴岚徽标 (浅色专属)"
                        });
                    }
                    ui.add_space(10.0);

                    if app_rail_icon_btn(ui, p, NavIcon::Layers, "工作台 (Ctrl+1)", self.tab == MainTab::Chat, None) {
                        self.tab = MainTab::Chat;
                    }
                    ui.add_space(4.0);
                    let l2_dot = if !unread_l2.is_empty() { Some(p.orange) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::Bell, "专注拍板台 L2 (Ctrl+2)", self.tab == MainTab::Cockpit, l2_dot) {
                        self.tab = MainTab::Cockpit;
                    }
                    ui.add_space(4.0);
                    let w_dot = if active_workers > 0 { Some(p.warning) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::List, "后台任务池 (Ctrl+3)", self.tab == MainTab::Workers, w_dot) {
                        self.tab = MainTab::Workers;
                    }
                    ui.add_space(4.0);
                    if app_rail_icon_btn(ui, p, NavIcon::Shield, "7 大金矿 & 存算遥测 (Ctrl+4)", self.tab == MainTab::Goldmines, None) {
                        self.tab = MainTab::Goldmines;
                    }
                    ui.add_space(4.0);
                    if app_rail_icon_btn(ui, p, NavIcon::Grid, "26 专家职业包 & 自定义工作流 (Ctrl+5)", self.tab == MainTab::Workflows, None) {
                        self.tab = MainTab::Workflows;
                    }
                    ui.add_space(4.0);
                    let unread_ntf = self.orch.unread_notification_count();
                    let gh_act = self.orch.github_actionable_count();
                    let ntf_dot = if unread_ntf > 0 || gh_act > 0 { Some(p.orange) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::Broadcast, "消息提醒中心 · GitHub 防漏雷达 · 14 渠道 (Ctrl+6)", self.tab == MainTab::Notify, ntf_dot) {
                        self.tab = MainTab::Notify;
                    }
                    ui.add_space(4.0);
                    let prov_dot = if providers.is_empty() { Some(p.warning) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::Sliders, "模型 BYOK · CLI · 护栏 (Ctrl+7)", self.tab == MainTab::Providers, prov_dot) {
                        self.tab = MainTab::Providers;
                    }
                    ui.add_space(4.0);
                    let habit_dot = if !self.orch.list_habit_candidates().is_empty() { Some(p.orange) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::Brain, "上下文银行 · 快捷输入 & 抽丝剥茧 (Ctrl+8)", self.tab == MainTab::Bank, habit_dot) {
                        self.tab = MainTab::Bank;
                    }
                    ui.add_space(4.0);
                    let gw_dot = if self.orch.gateway_addr().is_some() { Some(p.success) } else { None };
                    if app_rail_icon_btn(ui, p, NavIcon::Lock, "安全保险箱 · 能力包 · 本地网关与远端配对 (Ctrl+9)", self.tab == MainTab::Gateway, gw_dot) {
                        self.tab = MainTab::Gateway;
                    }
                });

                // Bottom Rail: Theme Toggle + Live Mini Digital Pet Avatar
                ui.with_layout(egui::Layout::bottom_up(Align::Center), |ui| {
                    let comp = self.orch.companion_state();
                    let sp = comp.current_species();
                    let (av, av_resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                    ui.painter().circle_filled(av.center(), 13.5, p.card_elevated);
                    let time_secs = ui.input(|i| i.time);
                    paint_species_creature(
                        ui.painter(),
                        av.center(),
                        10.0,
                        &sp,
                        comp.stage_progress(),
                        CompanionAction::Idle,
                        time_secs,
                        active_workers,
                        av_resp.hovered(),
                        false,
                        false,
                    );
                    let tip = if !comp.adopted {
                        "领养你的 XyzCode 专注数码蛋"
                    } else if comp.minimized {
                        "点击展开数码蛋侧栏栖息窝"
                    } else {
                        "点击打开数码蛋进化殿堂与图鉴"
                    };
                    if av_resp.on_hover_text(tip).clicked() {
                        if !comp.adopted {
                            self.show_companion_adopt = true;
                        } else if comp.minimized {
                            let mut next = comp;
                            next.minimized = false;
                            let _ = self.orch.save_companion_state(&next);
                        } else {
                            self.show_companion_hall = true;
                        }
                    }
                    ui.add_space(6.0);
                    if theme_toggle_pill(ui, p, self.dark_mode).clicked() {
                        self.toggle_theme(ctx);
                    }
                });
            });

        // ====================================================================
    }

    pub(super) fn render_sidebar(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        is_busy: bool,
        unread_l2: &[OutboxItem],
        active_workers: usize,
        tasks: &[Task],
        providers: &[ProviderConfig],
        channels: &[NotifyChannelConfig],
        roi: &RealRoiSummary,
    ) {        // COLUMN 2: 234px ORCA BOTS & PROJECTS SIDEBAR
        // ====================================================================
        if self.sidebar_open {
            egui::SidePanel::left("orca_bots_sidebar")
                .resizable(false)
                .show_separator_line(false)
                .exact_width(234.0)
                .frame(
                    Frame::NONE
                        .fill(p.shell)
                        .inner_margin(Margin { left: 10, right: 10, top: 8, bottom: 8 }),
                )
                .show(ctx, |ui| {
                    ui.set_max_width(214.0);
                    // Quiet, confident native wordmark (no flashy "ATELIER" tag)
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("XyzCode").color(p.fg).strong().size(14.5));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "+").on_hover_text("派发新任务 (Ctrl+K)").clicked() {
                                self.show_dispatch_modal = true;
                            }
                            if btn_ghost(ui, p, "‹").on_hover_text("收起侧栏").clicked() {
                                self.sidebar_open = false;
                                self.save_ui_prefs();
                            }
                        });
                    });
                    ui.add_space(6.0);

                    // Orca Rounded Search Box (SQLite FTS5 instant search!)
                    let search_resp = studio_text_input(
                        ui,
                        p,
                        &mut self.sidebar_search,
                        "Search FTS5 跨月记忆...",
                        false,
                        f32::INFINITY,
                    );
                    if search_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.sidebar_search.trim().is_empty() {
                        self.recall_query = self.sidebar_search.clone();
                        self.recall_hits = self.orch.store.search_recall(&self.recall_query, None, 1);
                        self.inspector_open = true;
                        self.inspector_tab = InspectorTab::Memory;
                        self.set_toast(format!("FTS5 原文回查命中 {} 条", self.recall_hits.len()));
                    }
                    ui.add_space(10.0);

                    // Scrollable Bots + Projects Body (reserving clean height for Companion Habitat + bottom ROI strip)
                    let comp_state = self.orch.companion_state();
                    let show_habitat = comp_state.visible && !comp_state.minimized;
                    let reserve_h = if show_habitat {
                        if comp_state.adopted { 146.0 } else { 94.0 }
                    } else {
                        34.0
                    };
                    let list_h = (ui.available_height() - reserve_h).max(140.0);
                    egui::ScrollArea::vertical()
                        .id_salt("orca_sidebar_scroll")
                        .auto_shrink([false, false])
                        .max_height(list_h)
                        .show(ui, |ui| {
                            // --- SECTION 1: Bots / Agents ---
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Agents").color(p.fg_subtle).strong().size(11.2));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "+").on_hover_text("派发后台隔离 Worker").clicked() {
                                        self.show_dispatch_modal = true;
                                    }
                                });
                            });
                            ui.add_space(3.0);

                            let coord_sub = if is_busy {
                                "推理执行中..."
                            } else if active_workers > 0 {
                                "后台并发推进中"
                            } else {
                                "空闲待命"
                            };
                            let coord_dot = if is_busy || active_workers > 0 { Some(p.warning) } else { None };
                            let mode_meta = if self.orch.mode() == InteractionMode::Direct { "直聊" } else { "管家" };
                            if orca_bot_row(
                                ui,
                                p,
                                "FD",
                                p.warning_surface,
                                p.warning_fg,
                                "主会话",
                                coord_sub,
                                mode_meta,
                                coord_dot,
                                self.tab == MainTab::Chat,
                            ) {
                                self.tab = MainTab::Chat;
                            }

                            // Indented sub-threads under Main Session
                            let l2_meta = if unread_l2.is_empty() { "0".into() } else { format!("{}待批", unread_l2.len()) };
                            if orca_sub_row(ui, p, NavIcon::Bell, "专注拍板台", &l2_meta, self.tab == MainTab::Cockpit) {
                                self.tab = MainTab::Cockpit;
                            }
                            if orca_sub_row(ui, p, NavIcon::Shield, "质量与体检", "", self.tab == MainTab::Goldmines) {
                                self.tab = MainTab::Goldmines;
                            }
                            let bank_cnt = self.orch.list_bank_entries().len();
                            if orca_sub_row(ui, p, NavIcon::Brain, "上下文银行", &format!("{}", bank_cnt), self.tab == MainTab::Bank) {
                                self.tab = MainTab::Bank;
                            }
                            for t in tasks.iter().take(3) {
                                if orca_sub_row(ui, p, NavIcon::List, &t.title, t.status.as_str(), self.tab == MainTab::Workers) {
                                    self.tab = MainTab::Workers;
                                }
                            }

                            ui.add_space(4.0);
                            // Additional workspace views
                            let w_sub = format!("{} 运行 / {} 总任务", active_workers, tasks.len());
                            if orca_bot_row(
                                ui,
                                p,
                                "WK",
                                p.purple_surface,
                                p.purple_fg,
                                "后台任务池",
                                &w_sub,
                                &format!("{}/{}", active_workers, tasks.len()),
                                if active_workers > 0 { Some(p.warning) } else { None },
                                self.tab == MainTab::Workers,
                            ) {
                                self.tab = MainTab::Workers;
                            }

                            let prof = self.orch.resolved_profession();
                            let prof_total = focusdeck_core::professions::all_professions().len()
                                + self.orch.list_custom_professions().len();
                            if orca_bot_row(
                                ui,
                                p,
                                "WF",
                                p.orange_surface,
                                p.orange_fg,
                                "职业与工作流",
                                &prof.name,
                                &prof_total.to_string(),
                                None,
                                self.tab == MainTab::Workflows,
                            ) {
                                self.tab = MainTab::Workflows;
                            }

                            let unread_ntf = self.orch.unread_notification_count();
                            let gh_act = self.orch.github_actionable_count();
                            let ch_sub = if unread_ntf > 0 && gh_act > 0 {
                                format!("{} 未读 · GitHub {} 待处理", unread_ntf, gh_act)
                            } else if unread_ntf > 0 {
                                format!("{} 条未读站内提醒 · {} 渠道", unread_ntf, channels.len())
                            } else if gh_act > 0 {
                                format!("GitHub 待处理 {} · {} 渠道", gh_act, channels.len())
                            } else if channels.is_empty() {
                                "站内箱 · GitHub防漏 · 14 渠道".into()
                            } else {
                                format!("已连 {} 个提醒渠道", channels.len())
                            };
                            let ntf_badge = if unread_ntf > 0 {
                                format!("{}未读", unread_ntf)
                            } else if gh_act > 0 {
                                format!("GH {}", gh_act)
                            } else {
                                channels.len().to_string()
                            };
                            if orca_bot_row(
                                ui,
                                p,
                                "NT",
                                p.success_surface,
                                p.success_fg,
                                "消息提醒",
                                &ch_sub,
                                &ntf_badge,
                                if unread_ntf > 0 || gh_act > 0 { Some(p.orange) } else { None },
                                self.tab == MainTab::Notify,
                            ) {
                                self.tab = MainTab::Notify;
                            }

                            let prov_sub = if let Some(dp) = providers.iter().find(|x| x.is_default).or_else(|| providers.first()) {
                                format!("{} · {}", dp.name, dp.default_model)
                            } else {
                                "配置模型 Key 或本机 CLI".into()
                            };
                            if orca_bot_row(
                                ui,
                                p,
                                "AI",
                                p.accent_surface,
                                p.accent_fg,
                                "模型与驱动",
                                &prov_sub,
                                &providers.len().to_string(),
                                if providers.is_empty() { None } else { Some(p.success) },
                                self.tab == MainTab::Providers,
                            ) {
                                self.tab = MainTab::Providers;
                            }

                            let gw_on = self.orch.gateway_addr().is_some();
                            let gw_sub = if gw_on {
                                "本地网关运行中 · MCP 就绪"
                            } else {
                                "保险箱 · 能力包 · 网关与配对"
                            };
                            if orca_bot_row(
                                ui,
                                p,
                                "GW",
                                p.card_elevated,
                                p.accent_fg,
                                "安全与网关",
                                gw_sub,
                                if gw_on { "ON" } else { "OFF" },
                                if gw_on { Some(p.success) } else { None },
                                self.tab == MainTab::Gateway,
                            ) {
                                self.tab = MainTab::Gateway;
                            }

                            ui.add_space(10.0);
                            hairline_divider(ui, p);
                            ui.add_space(10.0);

                            // --- SECTION 2: Projects / Worktrees (Exact Orca Projects Pattern) ---
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Projects").color(p.fg_subtle).strong().size(11.2));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "+").on_hover_text("打开/切换本地工作区目录").clicked() {
                                        if let Some(dir) = rfd::FileDialog::new()
                                            .set_directory(self.orch.workspace_dir())
                                            .pick_folder()
                                        {
                                            let _ = self.orch.set_workspace_dir(&dir);
                                            self.rel_dir.clear();
                                            self.selected_diff_file = None;
                                            self.refresh_workspace_views();
                                            self.set_toast(format!("已切换工作区: {}", dir.display()));
                                        }
                                    }
                                    if btn_ghost(ui, p, "+ 分支")
                                        .on_hover_text("新建隔离 Git Worktree 分支（Orca 同款并行分支 + Setup 脚本）")
                                        .clicked()
                                    {
                                        self.show_worktree_modal = true;
                                    }
                                });
                            });
                            ui.add_space(4.0);

                            let ws = self.orch.workspace_dir();
                            let proj_name = ws
                                .file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| "workspace".into());
                            let branch = if self.diff_cache.1.is_empty() {
                                "main".to_string()
                            } else {
                                self.diff_cache.1.clone()
                            };

                            ui.horizontal(|ui| {
                                Frame::NONE
                                    .fill(p.accent_surface)
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(Margin::symmetric(4, 1))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("WS").monospace().color(p.accent_fg).size(9.5).strong());
                                    });
                                ui.label(RichText::new(&proj_name).color(p.fg).strong().size(12.2))
                                    .on_hover_text(ws.to_string_lossy().to_string());
                            });
                            ui.add_space(5.0);

                            // Active Worktree + Live Worktree List (Orca Multi-Worktree & Multi-Project Switcher!)
                            let total_add: usize = self.diff_cache.2.iter().map(|f| f.additions).sum();
                            let total_del: usize = self.diff_cache.2.iter().map(|f| f.deletions).sum();
                            let cur_ws_str = ws.to_string_lossy().to_string();

                            if self.worktrees.is_empty() {
                                Frame::NONE
                                    .fill(p.card_selected)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                                ui.painter().circle_filled(r.center(), 3.5, p.success);
                                                ui.label(RichText::new(branch).color(p.fg).strong().size(12.2));
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    if total_add > 0 || total_del > 0 {
                                                        ui.label(RichText::new(format!("-{}", total_del)).monospace().color(p.danger_fg).size(10.5));
                                                        ui.label(RichText::new(format!("+{}", total_add)).monospace().color(p.success_fg).size(10.5));
                                                    } else {
                                                        ui.label(RichText::new("clean").color(p.fg_subtle).size(10.5));
                                                    }
                                                });
                                            });
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(format!("{} files · Pure Rust Engine", self.diff_cache.2.len()))
                                                    .color(p.fg_subtle)
                                                    .size(10.8),
                                            );
                                        });
                                    });
                            } else {
                                let wts = self.worktrees.clone();
                                for wt in wts {
                                    let is_active_wt = wt.path.eq_ignore_ascii_case(&cur_ws_str)
                                        || (wt.is_primary && wt.branch == branch);
                                    let fill = if is_active_wt { p.card_selected } else { Color32::TRANSPARENT };
                                    let stroke = if is_active_wt {
                                        Stroke::new(1.0_f32, p.border)
                                    } else {
                                        Stroke::NONE
                                    };
                                    Frame::NONE
                                        .fill(fill)
                                        .corner_radius(CornerRadius::same(8))
                                        .stroke(stroke)
                                        .inner_margin(Margin::symmetric(9, 7))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                                    let dot_c = if is_active_wt { p.success } else { p.warning };
                                                    ui.painter().circle_filled(r.center(), 3.4, dot_c);
                                                    let lbl = truncate_chars(&wt.branch, 16);
                                                    if ui
                                                        .add(
                                                            egui::Label::new(
                                                                RichText::new(lbl)
                                                                    .color(if is_active_wt { p.fg } else { p.fg_muted })
                                                                    .strong()
                                                                    .size(12.0),
                                                            )
                                                            .sense(Sense::click()),
                                                        )
                                                        .on_hover_text(&wt.path)
                                                        .clicked()
                                                    {
                                                        let _ = self.orch.set_workspace_dir(std::path::Path::new(&wt.path));
                                                        self.rel_dir.clear();
                                                        self.selected_diff_file = None;
                                                        self.refresh_workspace_views();
                                                        self.set_toast(format!("已切换 Worktree: {}", wt.branch));
                                                    }
                                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                        if !wt.is_primary && btn_ghost(ui, p, "×").on_hover_text("清理隔离 Worktree").clicked() {
                                                            match remove_git_worktree(&ws, &wt.path) {
                                                                Ok(m) => {
                                                                    self.set_toast(m);
                                                                    self.refresh_workspace_views();
                                                                }
                                                                Err(e) => self.set_toast(e),
                                                            }
                                                        } else if is_active_wt && (total_add > 0 || total_del > 0) {
                                                            ui.label(RichText::new(format!("-{}", total_del)).monospace().color(p.danger_fg).size(10.2));
                                                            ui.label(RichText::new(format!("+{}", total_add)).monospace().color(p.success_fg).size(10.2));
                                                        }
                                                    });
                                                });
                                                if is_active_wt {
                                                    ui.add_space(2.0);
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {} files",
                                                            if wt.is_primary { "primary" } else { "isolated fork" },
                                                            self.diff_cache.2.len()
                                                        ))
                                                        .color(p.fg_subtle)
                                                        .size(10.5),
                                                    );
                                                }
                                            });
                                        });
                                    ui.add_space(3.0);
                                }
                            }

                            // Recent projects quick switcher (if >1 project visited)
                            let recent_ws = self.orch.recent_workspaces();
                            if recent_ws.len() > 1 {
                                ui.add_space(6.0);
                                ui.label(RichText::new("RECENT").color(p.fg_subtle).size(9.8));
                                for rpath in recent_ws.into_iter().skip(1).take(3) {
                                    let bname = std::path::Path::new(&rpath)
                                        .file_name()
                                        .map(|s| s.to_string_lossy().to_string())
                                        .unwrap_or_else(|| rpath.clone());
                                    if orca_sub_row(ui, p, NavIcon::Folder, &bname, "", false) {
                                        let _ = self.orch.set_workspace_dir(std::path::Path::new(&rpath));
                                        self.rel_dir.clear();
                                        self.selected_diff_file = None;
                                        self.refresh_workspace_views();
                                        self.set_toast(format!("已切换项目: {}", bname));
                                    }
                                }
                            }
                        });

                    // Bottom: Digital Egg Companion Habitat + Focus Timer Polling + Orca Used/ROI
                    if let Some(done_msg) = self.orch.poll_companion_focus_timer() {
                        self.set_toast(done_msg);
                    }
                    let tel = self.orch.get_decoupled_telemetry();
                    let wl = self.orch.context_waterline();
                    let (comp_act, comp_bubble, comp_xp_pop, comp_heart, comp_flash, focus_rem) = self
                        .orch
                        .companion_rt
                        .lock()
                        .map(|mut rt| {
                            let _ = rt.maybe_attention_nudge(
                                &comp_state,
                                is_busy,
                                unread_l2.len(),
                                wl.ratio,
                            );
                            let now = std::time::Instant::now();
                            (
                                rt.current_action(is_busy),
                                rt.current_bubble().map(String::from),
                                rt.last_xp_pop.and_then(|(g, t)| if now < t { Some(g) } else { None }),
                                rt.heart_pop_until.map(|t| now < t).unwrap_or(false),
                                rt.evolve_flash_until.map(|t| now < t).unwrap_or(false),
                                rt.focus_remaining_secs(),
                            )
                        })
                        .unwrap_or((CompanionAction::Idle, None, None, false, false, None));

                    ui.with_layout(egui::Layout::bottom_up(Align::LEFT), |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("ROI").color(p.fg_subtle).size(10.6));
                            ui.label(RichText::new(format!("{}%", roi.first_pass_rate_pct)).color(p.success_fg).strong().size(10.6));
                            ui.label(RichText::new(format!("· FS {}%", tel.fs_direct_ratio_pct)).color(p.accent_fg).size(10.6))
                                .on_hover_text(format!(
                                    "FS-Direct 零进程占比 {}% | Attach {}ms | Handoff {}ms",
                                    tel.fs_direct_ratio_pct, tel.avg_attach_ms, tel.avg_handoff_ms
                                ));
                            ui.label(RichText::new(format!("· {}ms", tel.avg_attach_ms)).color(p.fg_muted).size(10.6));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "↻").on_hover_text("刷新工作区 Diff 与状态").clicked() {
                                    self.refresh_workspace_views();
                                }
                            });
                        });
                        hairline_divider(ui, p);
                        if show_habitat {
                            ui.add_space(4.0);
                            match companion_sidebar_habitat(
                                ui,
                                p,
                                &comp_state,
                                comp_act,
                                comp_bubble.as_deref(),
                                comp_xp_pop,
                                comp_heart,
                                comp_flash,
                                active_workers,
                                focus_rem,
                            ) {
                                CompanionHabitatEvent::None => {}
                                CompanionHabitatEvent::PetClicked => {
                                    let _ = self.orch.pet_companion();
                                }
                                CompanionHabitatEvent::OpenHall => {
                                    self.show_companion_hall = true;
                                }
                                CompanionHabitatEvent::Minimize => {
                                    let mut next = comp_state.clone();
                                    next.minimized = true;
                                    let _ = self.orch.save_companion_state(&next);
                                    self.set_toast("数码蛋已缩至左下角小头像，点击可随时展开");
                                }
                                CompanionHabitatEvent::OpenAdopt => {
                                    self.show_companion_adopt = true;
                                }
                                CompanionHabitatEvent::HatchNow => {
                                    match self.orch.hatch_companion_egg(true) {
                                        Ok(sp) => {
                                            self.show_companion_hall = true;
                                            self.set_toast(format!("破壳孵化成功！诞生了 #{}「{}」", sp.id, sp.name));
                                        }
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                                CompanionHabitatEvent::OpenChest => {
                                    match self.orch.open_companion_chest() {
                                        Ok(msg) => self.set_toast(msg),
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                                CompanionHabitatEvent::ToggleFocusTimer => {
                                    if focus_rem.is_some() {
                                        self.orch.cancel_companion_focus_timer();
                                        self.set_toast("已结束宠物陪读专注钟");
                                    } else {
                                        self.orch.start_companion_focus_timer(25);
                                        self.set_toast("已开启 25 分钟宠物陪读专注钟（自动戴上耳机、静音杂讯）");
                                    }
                                }
                            }
                            ui.add_space(4.0);
                        }
                    });
                });
        }
    }
}
