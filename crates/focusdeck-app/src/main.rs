//! FocusDeck Studio — 100% Pure Rust Native GPU Desktop Workbench.
//! UI Architecture aligned 1:1 with stablyai/orca:
//!   44px App Rail | 234px Bots & Projects Sidebar | Floating Rounded Split Workspace (Chat + All Changes Diff) | 244px Inspector
//! Zero Electron · Zero Node · Zero JS/TS/HTML/CSS · Single Native Binary (~9.5 MB).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod theme;
mod widgets;

use crate::theme::{
    apply_studio_theme, install_studio_fonts, load_brand_logo_texture, load_embedded_window_icon,
    Palette,
};
use crate::widgets::{
    accent_card, app_rail_icon_btn, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary,
    btn_tone, empty_state, floating_toast, hairline_divider, kpi_tile, orca_bot_row,
    orca_icon_action, orca_pane_tab, orca_send_circle_btn, orca_sub_row, orca_user_bubble,
    orca_worker_update_card, page_header, paint_icon, pill_badge, rich_markdown_block,
    studio_multiline_input, studio_text_input, studio_toggle_row, surface_card,
    syntax_highlight_code_job, theme_toggle_pill, tinted_card, truncate_chars, NavIcon, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::agent::{
    discover_cli_drivers, fetch_provider_models, test_provider_connectivity,
};
use focusdeck_core::git::{
    create_github_pr, create_hidden_checkpoint, create_named_worktree, get_workspace_diff,
    git_commit_all, git_push_current, list_git_worktrees, list_workspace_entries,
    remove_git_worktree, revert_single_file, FileDiff, LiveWorktree, WorkspaceEntry,
};
use focusdeck_core::goldmines::{stage_permission_boundary, PipelineStage};
use focusdeck_core::notify::{all_channel_specs, send_channel_message, send_desktop_popup};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::professions::{all_professions, get_profession};
use focusdeck_core::types::{
    provider_presets, ComputeProfile, ComputeSpec, ContinueMode, InteractionMode, ReasoningEffort,
    Task, TaskStatus, VerbatimRecallHit, COORDINATOR_SESSION_ID,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum MainTab {
    Chat,
    Cockpit,
    Workers,
    Goldmines,
    Workflows,
    Notify,
    Providers,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InspectorTab {
    Changes,
    FilesAndCkpt,
    Terminal,
    Memory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeftPaneMode {
    Chat,
    Terminal,
}

struct FocusDeckApp {
    rt: tokio::runtime::Runtime,
    orch: Arc<FocusOrchestrator>,
    logo_tex: Option<egui::TextureHandle>,
    dark_mode: bool,
    palette: Palette,
    tab: MainTab,
    left_pane_mode: LeftPaneMode,
    sidebar_open: bool,
    split_diff_open: bool,
    split_ratio: f32,
    inspector_open: bool,
    inspector_tab: InspectorTab,
    selected_diff_file: Option<String>,
    sidebar_search: String,
    worktrees: Vec<LiveWorktree>,
    flat_files: Vec<String>,
    collapsed_diff_files: HashSet<String>,
    diff_filter: String,
    show_cmd_palette: bool,
    cmd_palette_query: String,
    cmd_palette_idx: usize,
    cmd_palette_just_opened: bool,
    toast: Arc<Mutex<Option<String>>>,

    // Onboarding
    onboarding_dismissed: bool,
    ob_preset_idx: usize,
    ob_api_key: String,

    // Chat state
    chat_input: String,
    selected_cli: String,

    // Dispatch modal
    show_dispatch_modal: bool,
    d_title: String,
    d_prompt: String,
    d_criteria: String,
    d_files: String,
    d_checks: String,
    d_flagship: bool,
    d_compute_profile: ComputeProfile,
    d_remote_target: String,

    // Digest modal
    digest_modal: Option<String>,

    // Diff / Files / Terminal / Memory
    diff_cache: (bool, String, Vec<FileDiff>),
    rel_dir: String,
    file_entries: Vec<WorkspaceEntry>,
    preview_file: Option<(String, String)>,
    annotate_target: Option<(String, usize, String)>,
    annotate_note: String,
    term_cmd: String,
    recall_query: String,
    recall_hits: Vec<VerbatimRecallHit>,

    // Outbox notes
    outbox_notes: HashMap<String, String>,

    // Provider form
    editing_prov_id: Option<String>,
    prov_preset_idx: usize,
    prov_name: String,
    prov_base_url: String,
    prov_api_key: String,
    prov_model: String,
    prov_fast_model: String,
    prov_is_default: bool,
    fetched_models: Arc<Mutex<Vec<String>>>,
    fetching_models: Arc<AtomicBool>,

    // Orca Git / Worktree workflow
    git_commit_msg: String,
    show_worktree_modal: bool,
    wt_branch_name: String,
    wt_setup_cmd: String,

    // Workflow form
    wf_title: String,
    wf_prompt: String,
    wf_criteria: String,
    wf_checks: String,

    // Notify channel form
    ch_spec_idx: usize,
    ch_name: String,
    ch_fields: HashMap<String, String>,
    ch_two_way: bool,

    // Optional native GPU snapshot hook (env FOCUSDECK_SNAPSHOT_OUT)
    snapshot_out: Option<String>,
    snapshot_frame: u32,
}

impl FocusDeckApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_studio_fonts(&cc.egui_ctx);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let orch = FocusOrchestrator::open(None, None).expect("open focusdeck store");

        // Load persisted UI preferences from SQLite meta (env override still wins for snapshot tests)
        let saved_dark = orch
            .store
            .get_meta("ui_dark_mode")
            .map(|v| v != "0")
            .unwrap_or(true);
        let dark_mode = match std::env::var("FOCUSDECK_SNAPSHOT_LIGHT").ok().as_deref() {
            Some("1") => false,
            Some("0") => true,
            _ => saved_dark,
        };
        let saved_split_ratio = orch
            .store
            .get_meta("ui_split_ratio")
            .and_then(|v| v.parse::<f32>().ok())
            .map(|r| r.clamp(0.28, 0.76))
            .unwrap_or(0.51);
        let saved_sidebar = orch.store.get_meta("ui_sidebar_open").map(|v| v != "0").unwrap_or(true);
        let saved_diff = orch.store.get_meta("ui_split_diff_open").map(|v| v != "0").unwrap_or(true);
        let saved_insp = orch.store.get_meta("ui_inspector_open").map(|v| v != "0").unwrap_or(true);

        let palette = Palette::from_dark(dark_mode);
        apply_studio_theme(&cc.egui_ctx, &palette);
        let logo_tex = load_brand_logo_texture(&cc.egui_ctx);
        let initial_tab = match std::env::var("FOCUSDECK_SNAPSHOT_TAB").ok().as_deref() {
            Some("cockpit") => MainTab::Cockpit,
            Some("workers") => MainTab::Workers,
            Some("goldmines") => MainTab::Goldmines,
            Some("workflows") => MainTab::Workflows,
            Some("notify") => MainTab::Notify,
            Some("providers") => MainTab::Providers,
            _ => MainTab::Chat,
        };
        let snapshot_out = std::env::var("FOCUSDECK_SNAPSHOT_OUT").ok().filter(|s| !s.is_empty());

        let cwd = orch.workspace_dir();
        let diff_cache = get_workspace_diff(&cwd);
        let file_entries = list_workspace_entries(&cwd, "");
        let worktrees = list_git_worktrees(&cwd);
        let flat_files = orch.list_workspace_files_flat(240);
        let show_cmd_palette = std::env::var("FOCUSDECK_SNAPSHOT_PALETTE").ok().as_deref() == Some("1");
        let left_pane_mode = if std::env::var("FOCUSDECK_SNAPSHOT_TERM").ok().as_deref() == Some("1") {
            LeftPaneMode::Terminal
        } else {
            LeftPaneMode::Chat
        };

        let presets = provider_presets();
        let first = &presets[0];
        let specs = all_channel_specs();

        Self {
            rt,
            orch,
            logo_tex,
            dark_mode,
            palette,
            tab: initial_tab,
            left_pane_mode,
            sidebar_open: saved_sidebar,
            split_diff_open: saved_diff,
            split_ratio: saved_split_ratio,
            inspector_open: saved_insp,
            inspector_tab: InspectorTab::Changes,
            selected_diff_file: None,
            sidebar_search: String::new(),
            worktrees,
            flat_files,
            collapsed_diff_files: HashSet::new(),
            diff_filter: String::new(),
            show_cmd_palette,
            cmd_palette_query: String::new(),
            cmd_palette_idx: 0,
            cmd_palette_just_opened: show_cmd_palette,
            toast: Arc::new(Mutex::new(None)),
            onboarding_dismissed: false,
            ob_preset_idx: 0,
            ob_api_key: String::new(),
            chat_input: String::new(),
            selected_cli: String::new(),
            show_dispatch_modal: false,
            d_title: String::new(),
            d_prompt: String::new(),
            d_criteria: String::new(),
            d_files: String::new(),
            d_checks: String::new(),
            d_flagship: false,
            d_compute_profile: ComputeProfile::IsolatedWorktree,
            d_remote_target: String::new(),
            digest_modal: None,
            diff_cache,
            rel_dir: String::new(),
            file_entries,
            preview_file: None,
            annotate_target: None,
            annotate_note: String::new(),
            term_cmd: String::new(),
            recall_query: String::new(),
            recall_hits: Vec::new(),
            outbox_notes: HashMap::new(),
            editing_prov_id: None,
            prov_preset_idx: 0,
            prov_name: first.name.into(),
            prov_base_url: first.base_url.into(),
            prov_api_key: String::new(),
            prov_model: first.default_model.into(),
            prov_fast_model: first.fast_model.into(),
            prov_is_default: true,
            fetched_models: Arc::new(Mutex::new(Vec::new())),
            fetching_models: Arc::new(AtomicBool::new(false)),
            git_commit_msg: String::new(),
            show_worktree_modal: false,
            wt_branch_name: String::new(),
            wt_setup_cmd: String::new(),
            wf_title: String::new(),
            wf_prompt: String::new(),
            wf_criteria: String::new(),
            wf_checks: String::new(),
            ch_spec_idx: 0,
            ch_name: specs[0].label.into(),
            ch_fields: HashMap::new(),
            ch_two_way: specs[0].supports_two_way,
            snapshot_out,
            snapshot_frame: 0,
        }
    }

    fn set_toast(&self, msg: impl Into<String>) {
        if let Ok(mut t) = self.toast.lock() {
            *t = Some(msg.into());
        }
    }

    fn save_ui_prefs(&self) {
        let _ = self.orch.store.set_meta("ui_dark_mode", if self.dark_mode { "1" } else { "0" });
        let _ = self.orch.store.set_meta("ui_split_ratio", &format!("{:.3}", self.split_ratio));
        let _ = self.orch.store.set_meta("ui_sidebar_open", if self.sidebar_open { "1" } else { "0" });
        let _ = self.orch.store.set_meta("ui_split_diff_open", if self.split_diff_open { "1" } else { "0" });
        let _ = self.orch.store.set_meta("ui_inspector_open", if self.inspector_open { "1" } else { "0" });
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.dark_mode = !self.dark_mode;
        self.palette = Palette::from_dark(self.dark_mode);
        apply_studio_theme(ctx, &self.palette);
        self.save_ui_prefs();
    }

    fn refresh_workspace_views(&mut self) {
        let cwd = self.orch.workspace_dir();
        self.diff_cache = get_workspace_diff(&cwd);
        self.file_entries = list_workspace_entries(&cwd, &self.rel_dir);
        self.worktrees = list_git_worktrees(&cwd);
        self.flat_files = self.orch.list_workspace_files_flat(240);
    }

    /// Executes 0-Token local slash commands typed in the Orca composer (`/fork`, `/gc`, `/compact`, `/digest`, `/evolve`, `/mode`, `/term`).
    fn try_run_slash_command(&mut self, raw: &str, ctx: &egui::Context) -> bool {
        let trimmed = raw.trim();
        if !trimmed.starts_with('/') {
            return false;
        }
        let mut parts = trimmed.split_whitespace();
        let cmd = parts.next().unwrap_or("");
        match cmd {
            "/fork" => {
                let turn = parts
                    .next()
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or_else(|| self.orch.store.next_turn(COORDINATOR_SESSION_ID).saturating_sub(1).max(1));
                match self.orch.atomic_fork_at_turn(turn) {
                    Ok(r) => {
                        self.set_toast(r.summary);
                        self.refresh_workspace_views();
                    }
                    Err(e) => self.set_toast(e),
                }
                true
            }
            "/gc" => {
                let r = self.orch.run_checkpoint_flat_gc(12, true);
                self.set_toast(r.summary);
                true
            }
            "/compact" => {
                let n = self.orch.store.soft_compact(COORDINATOR_SESSION_ID, 10);
                self.set_toast(format!("0.6E 软压完成：折叠 {} 条早期消息", n));
                true
            }
            "/digest" => {
                self.digest_modal = Some(self.orch.generate_zero_token_digest());
                true
            }
            "/evolve" => {
                match self.orch.trigger_l5_evolution() {
                    Some(prop) => self.set_toast(format!("已生成 L5 提案「{}」并推入 L2 拍板台", prop.title)),
                    None => self.set_toast("当前护栏处于健康状态"),
                }
                true
            }
            "/mode" => {
                let next = if self.orch.mode() == InteractionMode::Steward {
                    InteractionMode::Direct
                } else {
                    InteractionMode::Steward
                };
                let _ = self.orch.set_mode(next);
                self.set_toast(format!("已切换模式：{:?}", next));
                true
            }
            "/term" => {
                self.left_pane_mode = LeftPaneMode::Terminal;
                true
            }
            "/theme" => {
                self.toggle_theme(ctx);
                true
            }
            _ => false,
        }
    }

    fn send_chat_async(&mut self, prompt: String, ctx: &egui::Context) {
        let orch = Arc::clone(&self.orch);
        let cli = if self.selected_cli.is_empty() {
            None
        } else {
            Some(self.selected_cli.clone())
        };
        let toast = Arc::clone(&self.toast);
        let ctx_clone = ctx.clone();
        self.rt.spawn(async move {
            if let Err(e) = orch.send_chat(&prompt, cli.as_deref(), None).await {
                if let Ok(mut t) = toast.lock() {
                    *t = Some(format!("发送失败: {}", e));
                }
            }
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for FocusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = self.palette;
        let is_busy = self.orch.coordinator_busy.load(Ordering::SeqCst);
        let tasks = self.orch.store.list_tasks();
        let active_workers = tasks.iter().filter(|t| t.status.is_active()).count();
        let unread_l2 = self.orch.store.list_outbox(true);
        let providers = self.orch.store.list_providers();
        let channels = self.orch.store.list_notify_channels();
        let roi = self.orch.compute_roi();

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            self.show_dispatch_modal = !self.show_dispatch_modal;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::P)) {
            self.show_cmd_palette = !self.show_cmd_palette;
            self.cmd_palette_query.clear();
            self.cmd_palette_idx = 0;
            self.cmd_palette_just_opened = self.show_cmd_palette;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::B)) {
            self.sidebar_open = !self.sidebar_open;
            self.save_ui_prefs();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Backslash)) {
            self.tab = MainTab::Chat;
            self.split_diff_open = !self.split_diff_open;
            self.save_ui_prefs();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::J)) {
            self.tab = MainTab::Chat;
            self.left_pane_mode = if self.left_pane_mode == LeftPaneMode::Chat {
                LeftPaneMode::Terminal
            } else {
                LeftPaneMode::Chat
            };
        }
        if ctx.input(|i| i.modifiers.command) {
            if ctx.input(|i| i.key_pressed(egui::Key::Num1)) { self.tab = MainTab::Chat; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num2)) { self.tab = MainTab::Cockpit; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num3)) { self.tab = MainTab::Workers; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num4)) { self.tab = MainTab::Goldmines; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num5)) { self.tab = MainTab::Workflows; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num6)) { self.tab = MainTab::Notify; }
            if ctx.input(|i| i.key_pressed(egui::Key::Num7)) { self.tab = MainTab::Providers; }
        }
        if self.show_cmd_palette && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_cmd_palette = false;
        }
        if is_busy || active_workers > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        // Optional deterministic GPU snapshot hook
        if let Some(out_path) = self.snapshot_out.clone() {
            let mut captured = false;
            ctx.input(|i| {
                for ev in &i.raw.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        let raw: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                        let _ = image::save_buffer(
                            &out_path,
                            &raw,
                            image.size[0] as u32,
                            image.size[1] as u32,
                            image::ColorType::Rgba8,
                        );
                        captured = true;
                    }
                }
            });
            if captured {
                self.snapshot_out = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.snapshot_frame += 1;
                if self.snapshot_frame == 4 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                }
                ctx.request_repaint();
            }
        }

        // ====================================================================
        // COLUMN 1: FAR-LEFT 44px ORCA APP RAIL (Icons Only)
        // ====================================================================
        egui::SidePanel::left("orca_app_rail")
            .resizable(false)
            .exact_width(44.0)
            .frame(
                Frame::NONE
                    .fill(p.shell)
                    .stroke(Stroke::new(1.0_f32, p.divider))
                    .inner_margin(Margin::symmetric(6, 10)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    // Brand Logo
                    if let Some(ref tex) = self.logo_tex {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::splat(26.0))
                                .corner_radius(CornerRadius::same(6)),
                        );
                    }
                    ui.add_space(10.0);

                    if app_rail_icon_btn(ui, &p, NavIcon::Layers, "工作台 (Ctrl+1)", self.tab == MainTab::Chat, None) {
                        self.tab = MainTab::Chat;
                    }
                    ui.add_space(4.0);
                    let l2_dot = if !unread_l2.is_empty() { Some(p.orange) } else { None };
                    if app_rail_icon_btn(ui, &p, NavIcon::Bell, "专注拍板台 L2 (Ctrl+2)", self.tab == MainTab::Cockpit, l2_dot) {
                        self.tab = MainTab::Cockpit;
                    }
                    ui.add_space(4.0);
                    let w_dot = if active_workers > 0 { Some(p.warning) } else { None };
                    if app_rail_icon_btn(ui, &p, NavIcon::List, "受管会话池 (Ctrl+3)", self.tab == MainTab::Workers, w_dot) {
                        self.tab = MainTab::Workers;
                    }
                    ui.add_space(4.0);
                    if app_rail_icon_btn(ui, &p, NavIcon::Shield, "7 大金矿 & 存算遥测 (Ctrl+4)", self.tab == MainTab::Goldmines, None) {
                        self.tab = MainTab::Goldmines;
                    }
                    ui.add_space(4.0);
                    if app_rail_icon_btn(ui, &p, NavIcon::Grid, "14 现实职业包 & 工作流 (Ctrl+5)", self.tab == MainTab::Workflows, None) {
                        self.tab = MainTab::Workflows;
                    }
                    ui.add_space(4.0);
                    if app_rail_icon_btn(ui, &p, NavIcon::Broadcast, "14 渠道提醒 & 桌面弹窗 (Ctrl+6)", self.tab == MainTab::Notify, None) {
                        self.tab = MainTab::Notify;
                    }
                    ui.add_space(4.0);
                    let prov_dot = if providers.is_empty() { Some(p.warning) } else { None };
                    if app_rail_icon_btn(ui, &p, NavIcon::Sliders, "模型 BYOK · CLI · 护栏 (Ctrl+7)", self.tab == MainTab::Providers, prov_dot) {
                        self.tab = MainTab::Providers;
                    }
                });

                // Bottom Rail: Theme Toggle + User Avatar
                ui.with_layout(egui::Layout::bottom_up(Align::Center), |ui| {
                    let (av, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    ui.painter().circle_filled(av.center(), 13.0, p.card_elevated);
                    ui.painter().text(av.center(), egui::Align2::CENTER_CENTER, "FD", egui::FontId::monospace(9.5), p.fg_muted);
                    ui.add_space(6.0);
                    if theme_toggle_pill(ui, &p, self.dark_mode).clicked() {
                        self.toggle_theme(ctx);
                    }
                });
            });

        // ====================================================================
        // COLUMN 2: 234px ORCA BOTS & PROJECTS SIDEBAR
        // ====================================================================
        if self.sidebar_open {
            egui::SidePanel::left("orca_bots_sidebar")
                .resizable(false)
                .exact_width(234.0)
                .frame(
                    Frame::NONE
                        .fill(p.shell)
                        .inner_margin(Margin { left: 10, right: 10, top: 8, bottom: 8 }),
                )
                .show(ctx, |ui| {
                    // Top 28px Title Bar ("FocusDeck" + collapse + dispatch)
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("FocusDeck").color(p.fg).strong().size(13.8));
                        ui.label(RichText::new("Rust").color(p.fg_subtle).size(11.0));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, &p, "+").on_hover_text("派发新任务 (Ctrl+K)").clicked() {
                                self.show_dispatch_modal = true;
                            }
                            if btn_ghost(ui, &p, "‹").on_hover_text("收起侧栏").clicked() {
                                self.sidebar_open = false;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    // Orca Rounded Search Box (SQLite FTS5 instant search!)
                    let search_resp = studio_text_input(
                        ui,
                        &p,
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

                    // Scrollable Bots + Projects Body (reserving 30px for bottom ROI strip)
                    let list_h = (ui.available_height() - 34.0).max(160.0);
                    egui::ScrollArea::vertical()
                        .id_salt("orca_sidebar_scroll")
                        .auto_shrink([false, false])
                        .max_height(list_h)
                        .show(ui, |ui| {
                            // --- SECTION 1: Bots / Agents ---
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Agents").color(p.fg_subtle).strong().size(11.2));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, &p, "+").on_hover_text("派发后台隔离 Worker").clicked() {
                                        self.show_dispatch_modal = true;
                                    }
                                });
                            });
                            ui.add_space(3.0);

                            let coord_sub = if is_busy {
                                "流式推理中..."
                            } else if active_workers > 0 {
                                "后台并发推进中"
                            } else {
                                "休眠待命 · 0 Token"
                            };
                            let coord_dot = if is_busy || active_workers > 0 { Some(p.warning) } else { None };
                            let mode_meta = if self.orch.mode() == InteractionMode::Direct { "K=1" } else { "K≥3" };
                            if orca_bot_row(
                                ui,
                                &p,
                                "FD",
                                p.warning_surface,
                                p.warning_fg,
                                "Steward 管家",
                                coord_sub,
                                mode_meta,
                                coord_dot,
                                self.tab == MainTab::Chat,
                            ) {
                                self.tab = MainTab::Chat;
                            }

                            // Indented sub-threads under Steward (exact Orca Home Chat / sub-item pattern)
                            let l2_meta = if unread_l2.is_empty() { "0".into() } else { format!("{}待批", unread_l2.len()) };
                            if orca_sub_row(ui, &p, NavIcon::Bell, "专注拍板台 (L2)", &l2_meta, self.tab == MainTab::Cockpit) {
                                self.tab = MainTab::Cockpit;
                            }
                            if orca_sub_row(ui, &p, NavIcon::Shield, "7 大金矿 & 体检", "16诊", self.tab == MainTab::Goldmines) {
                                self.tab = MainTab::Goldmines;
                            }
                            for t in tasks.iter().take(3) {
                                if orca_sub_row(ui, &p, NavIcon::List, &t.title, t.status.as_str(), self.tab == MainTab::Workers) {
                                    self.tab = MainTab::Workers;
                                }
                            }

                            ui.add_space(4.0);
                            // Additional module bots (Review / Professions / Notify / Settings)
                            let w_sub = format!("{} 运行 / {} 总任务", active_workers, tasks.len());
                            if orca_bot_row(
                                ui,
                                &p,
                                "RV",
                                p.purple_surface,
                                p.purple_fg,
                                "Review 会话池",
                                &w_sub,
                                &format!("{}/{}", active_workers, tasks.len()),
                                if active_workers > 0 { Some(p.warning) } else { None },
                                self.tab == MainTab::Workers,
                            ) {
                                self.tab = MainTab::Workers;
                            }

                            let prof = get_profession(&self.orch.profession_id());
                            if orca_bot_row(
                                ui,
                                &p,
                                "PR",
                                p.orange_surface,
                                p.orange_fg,
                                "职业红线包",
                                prof.name,
                                "14",
                                None,
                                self.tab == MainTab::Workflows,
                            ) {
                                self.tab = MainTab::Workflows;
                            }

                            let ch_sub = if channels.is_empty() {
                                "14 开放协议 · 桌面弹窗".into()
                            } else {
                                format!("已连 {} 个外联渠道", channels.len())
                            };
                            if orca_bot_row(
                                ui,
                                &p,
                                "NT",
                                p.success_surface,
                                p.success_fg,
                                "外联与提醒",
                                &ch_sub,
                                &channels.len().to_string(),
                                None,
                                self.tab == MainTab::Notify,
                            ) {
                                self.tab = MainTab::Notify;
                            }

                            let prov_sub = if let Some(dp) = providers.iter().find(|x| x.is_default).or_else(|| providers.first()) {
                                format!("{} · {}", dp.name, dp.default_model)
                            } else {
                                "待配置 API Key / CLI".into()
                            };
                            if orca_bot_row(
                                ui,
                                &p,
                                "AI",
                                p.accent_surface,
                                p.accent_fg,
                                "模型 & CLI 护栏",
                                &prov_sub,
                                &providers.len().to_string(),
                                if providers.is_empty() { Some(p.warning) } else { Some(p.success) },
                                self.tab == MainTab::Providers,
                            ) {
                                self.tab = MainTab::Providers;
                            }

                            ui.add_space(10.0);
                            hairline_divider(ui, &p);
                            ui.add_space(10.0);

                            // --- SECTION 2: Projects / Worktrees (Exact Orca Projects Pattern) ---
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Projects").color(p.fg_subtle).strong().size(11.2));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, &p, "+").on_hover_text("打开/切换本地工作区目录").clicked() {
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
                                    if btn_ghost(ui, &p, "+ 分支")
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
                                                        if !wt.is_primary && btn_ghost(ui, &p, "×").on_hover_text("清理隔离 Worktree").clicked() {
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
                                    if orca_sub_row(ui, &p, NavIcon::Folder, &bname, "", false) {
                                        let _ = self.orch.set_workspace_dir(std::path::Path::new(&rpath));
                                        self.rel_dir.clear();
                                        self.selected_diff_file = None;
                                        self.refresh_workspace_views();
                                        self.set_toast(format!("已切换项目: {}", bname));
                                    }
                                }
                            }
                        });

                    // Bottom Orca Used/ROI + F4 FS-Direct Status Strip
                    let tel = self.orch.get_decoupled_telemetry();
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
                                if btn_ghost(ui, &p, "↻").on_hover_text("刷新工作区 Diff 与状态").clicked() {
                                    self.refresh_workspace_views();
                                }
                            });
                        });
                        hairline_divider(ui, &p);
                    });
                });
        }

        // ====================================================================
        // COLUMN 4: 244px ORCA RIGHT INSPECTOR (Changes Files List / Tree / Terminal / Memory)
        // ====================================================================
        if self.inspector_open {
            egui::SidePanel::right("orca_right_inspector")
                .resizable(true)
                .default_width(248.0)
                .min_width(210.0)
                .max_width(420.0)
                .frame(
                    Frame::NONE
                        .fill(p.shell)
                        .inner_margin(Margin { left: 8, right: 10, top: 6, bottom: 8 }),
                )
                .show(ctx, |ui| {
                    // Top 36px Icon Tab Strip (exact Orca top-right inspector icons)
                    ui.allocate_ui(Vec2::new(ui.available_width(), 32.0), |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if app_rail_icon_btn(ui, &p, NavIcon::GitBranch, "变更文件 (Git Changes)", self.inspector_tab == InspectorTab::Changes, None) {
                                self.inspector_tab = InspectorTab::Changes;
                            }
                            if app_rail_icon_btn(ui, &p, NavIcon::Folder, "项目文件 & 隐式快照", self.inspector_tab == InspectorTab::FilesAndCkpt, None) {
                                self.inspector_tab = InspectorTab::FilesAndCkpt;
                            }
                            if app_rail_icon_btn(ui, &p, NavIcon::Terminal, "内嵌终端", self.inspector_tab == InspectorTab::Terminal, None) {
                                self.inspector_tab = InspectorTab::Terminal;
                            }
                            if app_rail_icon_btn(ui, &p, NavIcon::Brain, "SQLite FTS5 记忆 · 账本 · 墓碑", self.inspector_tab == InspectorTab::Memory, None) {
                                self.inspector_tab = InspectorTab::Memory;
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, &p, "›").on_hover_text("收起右侧检查器").clicked() {
                                    self.inspector_open = false;
                                }
                            });
                        });
                    });
                    hairline_divider(ui, &p);
                    ui.add_space(8.0);
                    self.render_inspector(ui, &p);
                });
        }

        // ====================================================================
        // COLUMN 3: FLOATING ROUNDED MATTE WORKSPACE CARD (Orca Shell Inset!)
        // ====================================================================
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(p.shell)
                    .inner_margin(Margin { left: 2, right: 2, top: 6, bottom: 6 }),
            )
            .show(ctx, |ui| {
                // The signature Orca Floating Rounded Dark/White Card
                let card_rect = ui.available_rect_before_wrap();
                Frame::NONE
                    .fill(p.canvas)
                    .corner_radius(CornerRadius::same(10))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .show(ui, |ui| {
                        ui.set_min_size(card_rect.size());
                        match self.tab {
                            MainTab::Chat => {
                                self.render_orca_split_workspace(
                                    ui,
                                    ctx,
                                    &p,
                                    is_busy,
                                    providers.is_empty(),
                                    &tasks,
                                    unread_l2.len(),
                                );
                            }
                            _ => {
                                self.render_secondary_tab_shell(ui, ctx, &p, &tasks, &unread_l2, &roi);
                            }
                        }
                    });
            });

        // Floating Bottom-Right Toast
        let toast_msg = self.toast.lock().ok().and_then(|t| t.clone());
        if let Some(msg) = toast_msg {
            if floating_toast(ctx, &p, &msg) {
                if let Ok(mut t) = self.toast.lock() {
                    *t = None;
                }
            }
        }

        if self.show_dispatch_modal {
            self.render_dispatch_modal(ctx, &p);
        }

        if self.show_worktree_modal {
            self.render_worktree_modal(ctx, &p);
        }

        if self.show_cmd_palette {
            self.render_command_palette(ctx, &p);
        }

        if let Some(md) = self.digest_modal.clone() {
            egui::Window::new("零 Token 工作日报")
                .collapsible(false)
                .resizable(true)
                .default_width(580.0)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        rich_markdown_block(ui, &p, &md);
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if btn_primary(ui, &p, "复制 Markdown").clicked() {
                            ctx.copy_text(md.clone());
                            self.set_toast("已复制日报 Markdown 到剪贴板");
                        }
                        if btn_secondary(ui, &p, "关闭").clicked() {
                            self.digest_modal = None;
                        }
                    });
                });
        }
    }
}

impl FocusDeckApp {
    /// Exact mirror of Orca's dual-pane floating workspace:
    /// Left ~52%: 36px Tab Strip + Borderless Chat Stream + Orca Composer
    /// Right ~48%: 36px Tab Strip ("All Changes") + Line-Numbered Diff + Inline Note Bubble
    fn render_orca_split_workspace(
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

    fn render_orca_chat_pane(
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
        // 36px Orca Pane Tab Strip (`常驻管家主线` | `>_ 终端` | `拍板台`)
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 10, ne: if self.split_diff_open { 0 } else { 10 }, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(10, 5))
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
                            if btn_ghost(ui, p, "⌘P").on_hover_text("打开全局命令面板 (Ctrl+P)").clicked() {
                                self.show_cmd_palette = true;
                                self.cmd_palette_query.clear();
                            }
                            if btn_ghost(ui, p, "日报").on_hover_text("生成零 Token 工作日报").clicked() {
                                self.digest_modal = Some(self.orch.generate_zero_token_digest());
                            }
                            if btn_ghost(ui, p, "软压").on_hover_text("0.6E 热缓软压").clicked() {
                                let n = self.orch.store.soft_compact(COORDINATOR_SESSION_ID, 10);
                                self.set_toast(format!("0.6E 软压完成：折叠 {} 条消息，FTS5 原文永久保留", n));
                            }
                        });
                    });
                });
            });
        hairline_divider(ui, p);

        // Orca Feature #2: Raw Terminal Mode inside the exact same Left Pane!
        if self.left_pane_mode == LeftPaneMode::Terminal {
            let term_scroll_h = (pane_h - 152.0).max(160.0);
            Frame::NONE
                .inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 12 })
                .show(ui, |ui| {
                    ui.set_width((pane_w - 32.0).max(180.0));
                    let cur_spec = self.orch.default_compute_spec();
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, p, cur_spec.profile.label(), Tone::Brand);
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
                            let hist = self.orch.terminal_history.lock().map(|h| h.clone()).unwrap_or_default();
                            if hist.is_empty() {
                                ui.label(
                                    RichText::new("Orca 原生终端已就绪：共享当前工作区与显式算力档位，输入命令回车执行。")
                                        .color(p.fg_subtle)
                                        .size(12.2),
                                );
                            }
                            for (cmd, output, code) in hist {
                                Frame::NONE
                                    .fill(p.card)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .inner_margin(Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(format!("$ {}", cmd)).monospace().color(p.fg).strong().size(11.8));
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    pill_badge(
                                                        ui,
                                                        p,
                                                        &format!("exit {}", code),
                                                        if code == 0 { Tone::Success } else { Tone::Danger },
                                                    );
                                                });
                                            });
                                            if !output.is_empty() {
                                                ui.add_space(4.0);
                                                ui.label(RichText::new(&output).monospace().color(p.fg_muted).size(11.0));
                                            }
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
                            "输入命令回车执行 (按显式算力档位附着)...",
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

        // Inner padded chat stream + bottom-docked Orca Composer (crisp bottom breathing margin)
        let composer_h = 126.0;
        let feed_h = (pane_h - 37.0 - composer_h - 18.0).max(160.0);
        let msgs = self.orch.store.list_messages(COORDINATOR_SESSION_ID, false, 120);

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
                        // Subtle Orca Agent Context Header
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.2, p.orange);
                            ui.label(RichText::new("FocusDeck Steward").color(p.fg).strong().size(12.4));
                            let prof = get_profession(&self.orch.profession_id());
                            pill_badge(ui, p, prof.name, Tone::Neutral);
                        });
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

                        // Borderless Orca Message Stream (zero card borders on assistant text!)
                        for m in &msgs {
                            if m.role == "user" {
                                orca_user_bubble(ui, p, &m.content);
                                ui.add_space(14.0);
                            } else {
                                rich_markdown_block(ui, p, &m.content);
                                if !m.tool_calls.is_empty() {
                                    ui.add_space(6.0);
                                    for tc in &m.tool_calls {
                                        let saved = tc.raw_output_chars.saturating_sub(tc.compressed_chars);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new("›").monospace().color(p.fg_subtle).size(12.0));
                                            ui.label(RichText::new(&tc.name).monospace().color(p.fg_muted).size(11.6));
                                            if saved > 0 {
                                                ui.label(RichText::new(format!("ACI -{} chars", saved)).monospace().color(p.success_fg).size(10.8));
                                            }
                                        });
                                    }
                                }
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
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
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · Turn #{}",
                                            m.model_label.as_deref().unwrap_or("Pure Rust"),
                                            m.turn
                                        ))
                                        .color(p.fg_subtle)
                                        .size(10.8),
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
                            let beat = self.orch.live_heartbeat.lock().map(|s| s.clone()).unwrap_or_default();
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                                ui.painter().circle_stroke(r.center(), 4.0, Stroke::new(1.6_f32, p.warning));
                                ui.label(RichText::new(if beat.is_empty() { "Working..." } else { &beat }).color(p.fg_muted).size(12.0));
                            });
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
                        ("/fork", "原子分叉 Turn+FS"),
                        ("/gc", "扁平快照 GC"),
                        ("/compact", "0.6E 软压"),
                        ("/digest", "零 Token 日报"),
                        ("/evolve", "L5 自进化"),
                        ("/mode", "切换 K≥3/K=1"),
                        ("/term", "切到终端"),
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

                // ORCA SIGNATURE COMPOSER BOX (`Ask anything, @ to mention files, / for commands`)
                let comp_id = ui.make_persistent_id("orca_composer_input");
                let focused = ctx.memory(|m| m.has_focus(comp_id));
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.0_f32, if focused { p.fg_subtle } else { p.border_strong }))
                    .inner_margin(Margin::symmetric(13, 10))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            let hint = if self.orch.mode() == InteractionMode::Direct {
                                "Ask anything (K=1 单线直聊 · 零协调税), Ctrl+Enter 发送..."
                            } else {
                                "Ask anything, @ to mention files, Ctrl+K 拆单并行..."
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

                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if btn_ghost(ui, p, "+").on_hover_text("派发隔离 Worker 任务 (Ctrl+K)").clicked() {
                                    self.show_dispatch_modal = true;
                                }

                                // Orca `🛡 Full access v` style Mode/Guardrail toggle with crisp vector Shield icon!
                                let cur_mode = self.orch.mode();
                                let mode_lbl = if cur_mode == InteractionMode::Steward {
                                    "管家 K≥3 ▾"
                                } else {
                                    "直聊 K=1 ▾"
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

                                // F3: Explicit ComputeProfile cycle toggle (never guessed!)
                                let cur_spec = self.orch.default_compute_spec();
                                if ui.add(
                                    egui::Button::new(RichText::new(format!("{} ▾", cur_spec.profile.short_tag())).color(p.fg_muted).size(11.2))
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
                                        gpu_required: next_prof == ComputeProfile::RemoteSshGpu,
                                    };
                                    let _ = self.orch.set_default_compute_spec(&next_spec);
                                    self.set_toast(format!("显式算力档位已切换为：{}", next_prof.label()));
                                }

                                // Orca Reasoning Effort quick cycle (`推理:默认` / `低` / `中` / `高`)
                                let cur_effort = self.orch.reasoning_effort();
                                if ui.add(
                                    egui::Button::new(RichText::new(cur_effort.label()).color(p.fg_muted).size(11.0))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                ).on_hover_text("点击切换推理深度档位（reasoning_effort: 默认 / low / medium / high）").clicked() {
                                    let next_eff = cur_effort.next();
                                    let _ = self.orch.set_reasoning_effort(next_eff);
                                    self.set_toast(format!("推理深度已切换为：{}", next_eff.label()));
                                }

                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    let can_send = !is_busy && !self.chat_input.trim().is_empty();
                                    let clicked = orca_send_circle_btn(ui, p, can_send).clicked();
                                    if can_send && (clicked || ctrl_enter) {
                                        let text = std::mem::take(&mut self.chat_input);
                                        if !self.try_run_slash_command(&text, ctx) {
                                            self.send_chat_async(text, ctx);
                                        }
                                    }

                                    let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                                    let all_provs = self.orch.store.list_providers();
                                    let active_prov = all_provs
                                        .iter()
                                        .find(|x| x.is_default)
                                        .or_else(|| all_provs.first());
                                    let active_model = active_prov
                                        .map(|x| truncate_chars(&x.default_model, 14))
                                        .unwrap_or_else(|| "BYOK".into());
                                    let active_prov_id = active_prov.map(|x| x.id.clone()).unwrap_or_default();
                                    egui::ComboBox::from_id_salt("orca_model_combo")
                                        .width(102.0)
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

    /// Exact mirror of Orca's Center-Right `All Changes` Split Diff Pane with line numbers & inline Note Bubble.
    fn render_orca_diff_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        pane_w: f32,
        pane_h: f32,
    ) {
        // 36px Tab Strip ("All Changes")
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 0, ne: 10, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.allocate_ui(Vec2::new((pane_w - 20.0).max(100.0), 26.0), |ui| {
                    ui.horizontal_centered(|ui| {
                        let tab_label = if let Some(ref sf) = self.selected_diff_file {
                            truncate_chars(sf.rsplit('/').next().unwrap_or(sf), 22)
                        } else {
                            "All Changes".into()
                        };
                        orca_pane_tab(ui, p, &tab_label, Some(p.success), true);
                        if self.selected_diff_file.is_some() && btn_ghost(ui, p, "全部").clicked() {
                            self.selected_diff_file = None;
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "×").on_hover_text("收起 Diff 分屏").clicked() {
                                self.split_diff_open = false;
                            }
                            if btn_ghost(ui, p, "↻").on_hover_text("刷新 Git Diff").clicked() {
                                self.refresh_workspace_views();
                            }
                        });
                    });
                });
            });
        hairline_divider(ui, p);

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
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(format!("{} files vs {}", self.diff_cache.2.len(), branch))
                            .color(p.fg_muted)
                            .size(11.5),
                    );
                    if sum_add > 0 || sum_del > 0 {
                        ui.label(RichText::new(format!("+{}", sum_add)).monospace().color(p.success_fg).size(11.0));
                        ui.label(RichText::new(format!("-{}", sum_del)).monospace().color(p.danger_fg).size(11.0));
                    }
                    if !self.diff_cache.2.is_empty() {
                        if btn_ghost(ui, p, if all_collapsed { "Expand All" } else { "Collapse All" }).clicked() {
                            if all_collapsed {
                                self.collapsed_diff_files.clear();
                            } else {
                                for f in &self.diff_cache.2 {
                                    self.collapsed_diff_files.insert(f.path.clone());
                                }
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        Frame::NONE
                            .fill(p.input_bg)
                            .corner_radius(CornerRadius::same(6))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.diff_filter)
                                        .hint_text(RichText::new("过滤文件...").color(p.fg_subtle).size(11.2))
                                        .font(egui::FontId::proportional(11.4))
                                        .text_color(p.fg)
                                        .frame(false)
                                        .desired_width(104.0),
                                );
                            });
                    });
                });
            });
        hairline_divider(ui, p);

        let body_h = (pane_h - 74.0).max(160.0);
        egui::ScrollArea::both()
            .id_salt("orca_all_changes_scroll")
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

                if files.is_empty() && !fq.is_empty() {
                    Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("未找到匹配「{}」的变更文件。", self.diff_filter.trim()))
                                .color(p.fg_subtle)
                                .size(12.0),
                        );
                    });
                    return;
                }

                for f in files {
                    let is_collapsed = self.collapsed_diff_files.contains(&f.path);
                    // Orca File Header Strip (`▾ src/checkout/total.ts     +2 -4  撤销`)
                    Frame::NONE
                        .fill(p.tab_strip)
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.allocate_ui(Vec2::new((pane_w - 24.0).max(140.0), 22.0), |ui| {
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if btn_ghost(ui, p, "撤销").on_hover_text("撤销此文件未提交修改").clicked() {
                                        match revert_single_file(&self.orch.workspace_dir(), &f.path) {
                                            Ok(m) => {
                                                self.set_toast(m);
                                                self.refresh_workspace_views();
                                            }
                                            Err(e) => self.set_toast(e),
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

                    // Orca Line-Numbered Diff Rows
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut line_no: usize = 0;
                    for (idx, dl) in f.lines.iter().take(90).enumerate() {
                        if dl.text.starts_with("diff --git")
                            || dl.text.starts_with("index ")
                            || dl.text.starts_with("--- ")
                            || dl.text.starts_with("+++ ")
                        {
                            continue;
                        }
                        if dl.kind == '@' {
                            if let Some(plus_pos) = dl.text.find('+') {
                                let num_str: String = dl.text[plus_pos + 1..]
                                    .chars()
                                    .take_while(|c| c.is_ascii_digit())
                                    .collect();
                                if let Ok(n) = num_str.parse::<usize>() {
                                    line_no = n.saturating_sub(1);
                                }
                            }
                        } else if dl.kind != '-' {
                            line_no += 1;
                        }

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
                                    if dl.kind == '@' {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(code_str).monospace().color(txt_col).size(11.2),
                                            )
                                            .sense(Sense::click()),
                                        )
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

                        if row_resp.on_hover_text("点击写 Orca 行级批注直发 Agent").clicked() {
                            self.annotate_target = Some((f.path.clone(), idx, dl.text.clone()));
                        }

                        // Orca Inline Floating Annotation Bubble directly under the clicked line (`orca_diff.jpg`!)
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
                                                            let f_path = af.clone();
                                                            let l_txt = al.clone();
                                                            let c = ctx.clone();
                                                            self.rt.spawn(async move {
                                                                let _ = orch.send_diff_line_annotation(&f_path, &l_txt, &note).await;
                                                                c.request_repaint();
                                                            });
                                                            self.annotate_target = None;
                                                            self.set_toast("已将行级批注发送给 Agent！");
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
                    ui.add_space(8.0);
                }
            });
    }

    /// Orca Far-Right Compact Inspector (Changes FILES list, Project Tree, Terminal, FTS5 Memory).
    fn render_inspector(&mut self, ui: &mut egui::Ui, p: &Palette) {
        match self.inspector_tab {
            InspectorTab::Changes => {
                let branch = if self.diff_cache.1.is_empty() {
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
                ui.horizontal(|ui| {
                    if btn_secondary(ui, p, "+ 隐式检查点").on_hover_text("Hidden Git Ref 无痕快照").clicked() {
                        let cwd = self.orch.workspace_dir();
                        match create_hidden_checkpoint(&cwd, "manual", 0, "手动隐式检查点") {
                            Some(cp) => {
                                let _ = self.orch.store.add_checkpoint(&cp);
                                self.set_toast(format!("已创建隐式快照 {}", &cp.commit_hash[..7.min(cp.commit_hash.len())]));
                            }
                            None => self.set_toast("快照失败：请确认当前目录已初始化 Git 仓库"),
                        }
                    }
                    if btn_ghost(ui, p, "↻").clicked() {
                        self.refresh_workspace_views();
                    }
                });
                // Orca Inline Git Commit / Push / PR Action Strip
                if self.diff_cache.0 {
                    ui.add_space(6.0);
                    Frame::NONE
                        .fill(p.input_bg)
                        .corner_radius(CornerRadius::same(6))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(8, 4))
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
                            match git_commit_all(&self.orch.workspace_dir(), &msg) {
                                Ok(out) => {
                                    self.set_toast(out);
                                    self.refresh_workspace_views();
                                }
                                Err(e) => self.set_toast(format!("提交失败: {}", e)),
                            }
                        }
                        if btn_secondary(ui, p, "Push").on_hover_text("推送当前分支到 origin").clicked() {
                            match git_push_current(&self.orch.workspace_dir()) {
                                Ok(out) => self.set_toast(out),
                                Err(e) => self.set_toast(format!("Push 失败: {}", e)),
                            }
                        }
                        if btn_ghost(ui, p, "PR").on_hover_text("调用本机 gh CLI 创建 GitHub Pull Request").clicked() {
                            let title = if self.git_commit_msg.trim().is_empty() {
                                format!("feat: {}", branch)
                            } else {
                                self.git_commit_msg.trim().to_string()
                            };
                            match create_github_pr(
                                &self.orch.workspace_dir(),
                                &title,
                                "Created via FocusDeck Studio (100% Pure Rust Orca Edition).",
                            ) {
                                Ok(url) => self.set_toast(format!("PR 已创建: {}", url)),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                }
                ui.add_space(10.0);

                // Orca `FILES N        View all` header
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("FILES  {}", self.diff_cache.2.len())).color(p.fg_subtle).strong().size(10.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "View all").clicked() {
                            self.selected_diff_file = None;
                            self.tab = MainTab::Chat;
                            self.split_diff_open = true;
                        }
                    });
                });
                ui.add_space(4.0);

                egui::ScrollArea::vertical().id_salt("orca_insp_files").show(ui, |ui| {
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
                                    let dir_disp = truncate_chars(dir_part, (dir_avail / 6.0).max(4.0) as usize);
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
                            }
                        }
                    }
                });
            }
            InspectorTab::FilesAndCkpt => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("/{}", self.rel_dir)).monospace().color(p.fg).strong().size(11.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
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
                egui::ScrollArea::vertical().id_salt("orca_insp_tree").show(ui, |ui| {
                    let entries = self.file_entries.clone();
                    for e in entries {
                        let icon = if e.is_dir { NavIcon::Folder } else { NavIcon::File };
                        if orca_sub_row(ui, p, icon, &e.name, e.git_status.as_deref().unwrap_or(""), false) {
                            if e.is_dir {
                                self.rel_dir = e.rel_path.clone();
                                self.refresh_workspace_views();
                            } else if let Ok(txt) = fs::read_to_string(self.orch.workspace_dir().join(&e.rel_path)) {
                                self.preview_file = Some((e.rel_path.clone(), txt.chars().take(6000).collect()));
                            }
                        }
                    }
                    if let Some((path, content)) = self.preview_file.clone() {
                        ui.add_space(8.0);
                        hairline_divider(ui, p);
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&path).monospace().color(p.fg).size(11.2));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").clicked() {
                                    self.preview_file = None;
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
                                if btn_ghost(ui, p, "回滚").clicked() {
                                    match self.orch.rollback_checkpoint(&cp.id) {
                                        Ok(m) => {
                                            self.set_toast(m);
                                            self.refresh_workspace_views();
                                        }
                                        Err(e) => self.set_toast(e),
                                    }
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
                    let _ = self.orch.run_terminal(&cmd);
                    self.refresh_workspace_views();
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("orca_insp_term").show(ui, |ui| {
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
                ui.label(RichText::new("SQLITE FTS5 RECALL").color(p.fg_subtle).strong().size(10.8));
                ui.add_space(4.0);
                let qr = studio_text_input(ui, p, &mut self.recall_query, "输入关键词回车秒搜...", false, f32::INFINITY);
                if qr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.recall_hits = self.orch.store.search_recall(&self.recall_query, None, 1);
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("orca_insp_mem").show(ui, |ui| {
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

    /// Shell wrapper for secondary views (Cockpit, Workers, Goldmines, Workflows, Notify, Providers) inside the floating card.
    fn render_secondary_tab_shell(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        tasks: &[Task],
        unread_l2: &[focusdeck_core::types::OutboxItem],
        roi: &focusdeck_core::types::RealRoiSummary,
    ) {
        let title = match self.tab {
            MainTab::Cockpit => "专注拍板台 (L2)",
            MainTab::Workers => "受管会话池",
            MainTab::Goldmines => "7 大金矿 & 体检",
            MainTab::Workflows => "职业包 & 工作流",
            MainTab::Notify => "14 渠道提醒",
            MainTab::Providers => "模型 & CLI & 护栏",
            MainTab::Chat => "工作台",
        };
        Frame::NONE
            .fill(p.tab_strip)
            .corner_radius(CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 })
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.allocate_ui(Vec2::new((ui.available_width() - 4.0).max(160.0), 26.0), |ui| {
                    ui.horizontal_centered(|ui| {
                        if !self.sidebar_open && btn_ghost(ui, p, "›").clicked() {
                            self.sidebar_open = true;
                        }
                        if orca_pane_tab(ui, p, "← 返回对话分屏", None, false) {
                            self.tab = MainTab::Chat;
                        }
                        orca_pane_tab(ui, p, title, Some(p.success), true);
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if !self.inspector_open && btn_ghost(ui, p, "‹").clicked() {
                                self.inspector_open = true;
                            }
                            if btn_primary_kbd(ui, p, "+ 派发任务", Some("Ctrl K"), true).clicked() {
                                self.show_dispatch_modal = true;
                            }
                        });
                    });
                });
            });
        hairline_divider(ui, p);

        Frame::NONE
            .inner_margin(Margin::symmetric(20, 14))
            .show(ui, |ui| match self.tab {
                MainTab::Cockpit => self.render_cockpit_view(ui, p, unread_l2, roi),
                MainTab::Workers => self.render_workers_view(ui, p, tasks),
                MainTab::Goldmines => self.render_goldmines_view(ui, p),
                MainTab::Workflows => self.render_workflows_view(ui, p),
                MainTab::Notify => self.render_notify_view(ui, ctx, p),
                MainTab::Providers => self.render_providers_view(ui, ctx, p),
                MainTab::Chat => {}
            });
    }

    fn render_cockpit_view(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        unread_l2: &[focusdeck_core::types::OutboxItem],
        roi: &focusdeck_core::types::RealRoiSummary,
    ) {
        page_header(
            ui,
            p,
            "专注拍板台 (L2 金字塔门禁)",
            "把时间留给关键拍板：仅展示通过验真的交付、16 故障归因停滞、高危红线与 L5 自进化提案",
            |_| {},
        );

        ui.columns(4, |cols| {
            kpi_tile(
                &mut cols[0],
                p,
                "待你拍板 (L2)",
                "<=450字",
                &unread_l2.len().to_string(),
                if unread_l2.is_empty() { "当前零打扰" } else { "建议按序拍板" },
                (unread_l2.len() as f32 / 5.0).min(1.0),
                if unread_l2.is_empty() { Tone::Success } else { Tone::Orange },
            );
            kpi_tile(
                &mut cols[1],
                p,
                "一次通过率",
                &format!("验收 {} 项", roi.accepted_tasks),
                &format!("{}%", roi.first_pass_rate_pct),
                "只读验真 + 测试硬锁",
                roi.first_pass_rate_pct as f32 / 100.0,
                Tone::Success,
            );
            kpi_tile(
                &mut cols[2],
                p,
                "单次成功成本",
                &format!("浪费 {}%", roi.waste_ratio_pct),
                &format!("{} τ", roi.avg_tau_per_accepted),
                "真实成功分母 (Cost/Pass)",
                1.0 - (roi.waste_ratio_pct as f32 / 100.0),
                Tone::Brand,
            );
            kpi_tile(
                &mut cols[3],
                p,
                "ACI 压缩省量",
                &format!("避坑 {} 次", roi.dead_end_prune_hits),
                &format!("{} 字", roi.aci_chars_saved),
                "人机双轨日志手术刀",
                if roi.aci_chars_saved > 0 { 0.85 } else { 0.15 },
                Tone::Purple,
            );
        });

        ui.add_space(14.0);
        if unread_l2.is_empty() {
            if empty_state(
                ui,
                p,
                "当前零打扰，专注当下",
                "后台隔离 Worker 正在静默推进；只有通过验真的交付、高危红线、停滞诊断或 L5 护栏提案才会浮现到这里。",
                Some("+ 派发新的后台并发任务"),
            ) {
                self.show_dispatch_modal = true;
            }
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in unread_l2 {
                surface_card(ui, p, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let tone = if item.high_stakes_blocked {
                            Tone::Danger
                        } else if item.budget_fuse_tripped {
                            Tone::Warning
                        } else if item.kind == "l5_proposal" {
                            Tone::Purple
                        } else {
                            Tone::Orange
                        };
                        let label = if item.high_stakes_blocked {
                            "高危红线"
                        } else if item.budget_fuse_tripped {
                            "保险丝熔断"
                        } else if item.kind == "l5_proposal" {
                            "L5 自进化"
                        } else {
                            "Needs You"
                        };
                        pill_badge(ui, p, label, tone);
                        ui.label(RichText::new(&item.title).color(p.fg).strong().size(14.5));
                    });
                    if let Some(ref d) = item.diagnosis {
                        ui.add_space(6.0);
                        tinted_card(ui, p, Tone::Danger, |ui| {
                            ui.label(
                                RichText::new(format!("#{:02} · {} — {}", d.code, d.layer.label(), d.title))
                                    .color(p.danger_fg)
                                    .strong()
                                    .size(12.2),
                            );
                            ui.label(RichText::new(&d.one_click_cure).color(p.fg_muted).size(12.0));
                        });
                    }
                    ui.add_space(8.0);
                    rich_markdown_block(ui, p, &item.summary);

                    // F2 (FIG. 03): Live Workspace Drift Guard (W@v1 -> W@v2) & Dual Continuation Semantics
                    let drift_opt = self.orch.check_outbox_drift(&item.id);
                    if let Some(ref dr) = drift_opt {
                        if dr.drifted {
                            ui.add_space(8.0);
                            tinted_card(ui, p, Tone::Orange, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    pill_badge(ui, p, "文件漂移 W@v1 -> W@v2", Tone::Orange);
                                    ui.label(
                                        RichText::new(format!(
                                            "暂停期间主干已变更 {} 个文件（{}），请选择诚实续跑语义：",
                                            dr.changed_files.len(),
                                            dr.changed_files.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                                        ))
                                        .color(p.fg)
                                        .size(11.8),
                                    );
                                });
                                ui.add_space(6.0);
                                let note_c = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                                ui.horizontal_wrapped(|ui| {
                                    if btn_secondary(ui, p, "隔离分支续跑 (W@v1)")
                                        .on_hover_text("保留旧进程世界观，在 W@v1 隔离 Worktree 跑完再合并，绝不覆盖主干 W@v2 新改动")
                                        .clicked()
                                    {
                                        if let Ok(m) = self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::ResumeIsolatedV1, &note_c) {
                                            self.set_toast(m);
                                            self.refresh_workspace_views();
                                        }
                                    }
                                    if btn_primary(ui, p, "重接最新主干 (W@v2)")
                                        .on_hover_text("基于最新主干 W@v2 启动干净续跑，并自动注入 v1->v2 外部变更摘要")
                                        .clicked()
                                    {
                                        if let Ok(m) = self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::AttachLatestV2, &note_c) {
                                            self.set_toast(m);
                                            self.refresh_workspace_views();
                                        }
                                    }
                                });
                            });
                        }
                    }
                    ui.add_space(10.0);

                    let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                    let mut refresh = false;
                    ui.horizontal(|ui| {
                        studio_text_input(ui, p, &mut note, "可选补充意见或返工指示...", false, 280.0);
                        if btn_primary(ui, p, "拍板放行").clicked() {
                            if let Ok(m) = self.orch.act_outbox(&item.id, "approve", &note) {
                                self.set_toast(m);
                                refresh = true;
                            }
                        }
                        if btn_tone(ui, p, "打回返工", Tone::Orange).clicked() {
                            let reason = if note.is_empty() { "按验真清单打回" } else { &note };
                            if let Ok(m) = self.orch.act_outbox(&item.id, "rework", reason) {
                                self.set_toast(m);
                            }
                        }
                    });
                    self.outbox_notes.insert(item.id.clone(), note);
                    if refresh {
                        self.refresh_workspace_views();
                    }
                });
                ui.add_space(10.0);
            }
        });
    }

    fn render_workers_view(&mut self, ui: &mut egui::Ui, p: &Palette, tasks: &[Task]) {
        page_header(
            ui,
            p,
            "受管会话池 (Git Worktree 隔离 + 独立验真 + 3 大诚实出口)",
            "每个后台 Worker 独占任务隔离与加权 Token 保险丝，禁止修改 Git HEAD 既有测试",
            |_| {},
        );
        if tasks.is_empty() {
            if empty_state(
                ui,
                p,
                "当前暂无后台隔离 Worker",
                "按 Ctrl+K 或点击右上角「+ 派发任务」启动隔离开发会话。",
                Some("+ 派发任务"),
            ) {
                self.show_dispatch_modal = true;
            }
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for t in tasks {
                let st_col = match t.status {
                    TaskStatus::Done => p.success,
                    TaskStatus::Stalled | TaskStatus::Failed => p.danger,
                    _ => p.warning,
                };
                orca_worker_update_card(
                    ui,
                    p,
                    &t.title,
                    &format!("{} · {} / {} τ", t.routed_model, t.token_ledger.weighted_tau, t.token_cap_tau),
                    if t.last_summary.is_empty() { "后台隔离推进中..." } else { &t.last_summary },
                    st_col,
                );
                ui.add_space(8.0);
            }
        });
    }

    fn render_goldmines_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        page_header(
            ui,
            p,
            "7 大逆向金矿 · 故障归因与规则防腐体检",
            "融合 @akarixbt 三层诊断模型（Harness / Loop / Graph）与 L5 自进化闭环",
            |ui| {
                if btn_primary(ui, p, "运行 L5 护栏自进化分析").clicked() {
                    match self.orch.trigger_l5_evolution() {
                        Some(prop) => self.set_toast(format!("已生成 L5 提案「{}」并推入 L2 人工拍板台！", prop.title)),
                        None => self.set_toast("当前无足够失败 Trace，系统护栏处于健康状态！"),
                    }
                }
            },
        );
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.columns(3, |cols| {
                surface_card(&mut cols[0], p, |ui| {
                    pill_badge(ui, p, "HARNESS · 空间层", Tone::Brand);
                    ui.add_space(6.0);
                    ui.label(RichText::new("工具 · 权限 · 状态 · 传感器").color(p.fg).strong().size(13.0));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• 外部密钥隔离代理\n• ACI 手术刀日志压缩 (#02)\n• 契约越界硬核验 (#01)").color(p.fg_muted).size(11.8));
                });
                surface_card(&mut cols[1], p, |ui| {
                    pill_badge(ui, p, "LOOP · 时间循环层", Tone::Success);
                    ui.add_space(6.0);
                    ui.label(RichText::new("三大诚实出口 · 收敛检测").color(p.fg).strong().size(13.0));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• 既有测试防作弊硬锁 (#10)\n• 连续 2 轮不降即 STALL (#08)\n• 并行 ALL 防震荡 (#09)").color(p.fg_muted).size(11.8));
                });
                surface_card(&mut cols[2], p, |ui| {
                    pill_badge(ui, p, "GRAPH · 结构编排层", Tone::Purple);
                    ui.add_space(6.0);
                    ui.label(RichText::new("隔离流水线 · 打破致命三角").color(p.fg).strong().size(13.0));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• Triage 只读隔离外部输入\n• 持久 commandId 幂等 (#14)\n• Worktree 物理防踩踏 (#16)").color(p.fg_muted).size(11.8));
                });
            });
            ui.add_space(12.0);
            // F4: Decoupled Storage/Compute North-Star Telemetry (Max Xu @maxxu33)
            let tel = self.orch.get_decoupled_telemetry();
            let cur_spec = self.orch.default_compute_spec();
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("存算分离北极星遥测 (Durable FS × On-Demand OS)").color(p.fg).strong().size(14.0));
                    pill_badge(ui, p, cur_spec.profile.label(), Tone::Brand);
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "执行隐式快照扁平 GC").clicked() {
                            let rpt = self.orch.run_checkpoint_flat_gc(12, true);
                            self.set_toast(rpt.summary);
                        }
                    });
                });
                ui.add_space(8.0);
                ui.columns(3, |tcols| {
                    kpi_tile(
                        &mut tcols[0],
                        p,
                        "FS-Direct 省算率",
                        &format!("{} 直连 / {} 计算", tel.fs_direct_calls, tel.compute_exec_calls),
                        &format!("{}%", tel.fs_direct_ratio_pct),
                        "文件读写零 Shell / 零 VM 唤醒",
                        tel.fs_direct_ratio_pct as f32 / 100.0,
                        Tone::Success,
                    );
                    kpi_tile(
                        &mut tcols[1],
                        p,
                        "附着延迟 (Attach)",
                        &format!("最近 {} ms", tel.last_attach_ms),
                        &format!("{} ms", tel.avg_attach_ms),
                        "exec 触发到算力就绪耗时",
                        if tel.avg_attach_ms > 0 { (1.0 - (tel.avg_attach_ms as f32 / 2000.0)).clamp(0.1, 1.0) } else { 0.95 },
                        Tone::Brand,
                    );
                    kpi_tile(
                        &mut tcols[2],
                        p,
                        "交接延迟 (Handoff)",
                        &format!("最近 {} ms", tel.last_handoff_ms),
                        &format!("{} ms", tel.avg_handoff_ms),
                        "执行完毕到释放算力落盘耗时",
                        if tel.avg_handoff_ms > 0 { (1.0 - (tel.avg_handoff_ms as f32 / 1000.0)).clamp(0.1, 1.0) } else { 0.95 },
                        Tone::Purple,
                    );
                });
            });
            ui.add_space(12.0);
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("规则防腐减法体检 (Harness Decay Audit)").color(p.fg).strong().size(14.0));
                    pill_badge(ui, p, "防老规则拖慢新强模型", Tone::Warning);
                });
                ui.add_space(6.0);
                let decay = self.orch.run_decay_audit();
                if decay.is_empty() {
                    ui.horizontal(|ui| {
                        pill_badge(ui, p, "PASS", Tone::Success);
                        ui.label(RichText::new("体检通过：当前无过期或零命中的冗余自然语言规则。").color(p.success_fg).size(12.5));
                    });
                } else {
                    for d in decay {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, p, &format!("{}天 · 命中{}次", d.age_days, d.hit_count), Tone::Warning);
                            ui.label(RichText::new(&d.label).color(p.fg).strong());
                            ui.label(RichText::new(&d.recommendation).color(p.fg_muted).size(11.8));
                            if d.target_kind == "ledger_rule" && btn_secondary(ui, p, "精简结案").clicked() {
                                let _ = self.orch.resolve_ledger_rule(&d.target_id);
                                self.set_toast("已精简冗余旧规则");
                            }
                        });
                    }
                }
            });
            ui.add_space(12.0);
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("4 步安全隔离矩阵（结构级打破致命三角 Lethal Trifecta）").color(p.fg).strong().size(14.0));
                ui.add_space(8.0);
                egui::Grid::new("orca_trifecta_tbl").striped(true).spacing(Vec2::new(22.0, 8.0)).show(ui, |ui| {
                    for h in ["阶段", "只读隔离", "Shell 权限", "外部通信", "接触不可信原文"] {
                        ui.label(RichText::new(h).color(p.fg_subtle).strong().size(11.5));
                    }
                    ui.end_row();
                    for st in [PipelineStage::Triage, PipelineStage::Fix, PipelineStage::Verify, PipelineStage::Review] {
                        let b = stage_permission_boundary(st);
                        ui.label(RichText::new(format!("{:?}", b.stage)).color(p.fg).strong().size(12.8));
                        pill_badge(ui, p, if b.read_only { "只读" } else { "可写" }, if b.read_only { Tone::Success } else { Tone::Warning });
                        pill_badge(ui, p, if b.allow_shell { "沙盒允许" } else { "禁止" }, if b.allow_shell { Tone::Warning } else { Tone::Success });
                        pill_badge(ui, p, if b.allow_external_comms { "允许" } else { "禁止" }, Tone::Success);
                        pill_badge(ui, p, if b.sees_raw_untrusted_input { "仅此阶段可见" } else { "物理隔离" }, if b.sees_raw_untrusted_input { Tone::Brand } else { Tone::Success });
                        ui.end_row();
                    }
                });
            });
        });
    }

    fn render_workflows_view(&mut self, ui: &mut egui::Ui, p: &Palette) {
        page_header(
            ui,
            p,
            "14 现实职业场景包 · 实战模板 & 自定义工作流",
            "切换职业角色自动注入专属红线约束与验收标准，支持绑定并行 ALL 校验命令",
            |_| {},
        );
        egui::ScrollArea::vertical().show(ui, |ui| {
            let active_id = self.orch.profession_id();
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for prof in all_professions() {
                        let active = prof.id == active_id;
                        let resp = if active { btn_primary(ui, p, prof.name) } else { btn_secondary(ui, p, prof.name) };
                        if resp.clicked() {
                            let _ = self.orch.set_profession_id(prof.id);
                            self.set_toast(format!("已切换职业场景：{}", prof.name));
                        }
                    }
                });
                ui.add_space(10.0);
                let active = get_profession(&active_id);
                accent_card(ui, p, Tone::Orange, |ui| {
                    ui.label(RichText::new(format!("{} — {}", active.name, active.tagline)).color(p.fg).strong().size(14.0));
                    ui.add_space(6.0);
                    for c in active.hard_constraints {
                        ui.label(RichText::new(format!("• 红线约束：{}", c)).color(p.fg_muted).size(12.2));
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for tpl in active.templates {
                            if btn_secondary(ui, p, &format!("一键套用 · {}", tpl.title)).clicked() {
                                self.d_title = tpl.title.into();
                                self.d_prompt = tpl.prompt.into();
                                self.d_criteria = tpl.criteria.into();
                                self.show_dispatch_modal = true;
                            }
                        }
                    });
                });
            });
            ui.add_space(12.0);
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("自定义工作流工坊").color(p.fg).strong().size(14.0));
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("工作流名称").color(p.fg_muted).size(11.6));
                    studio_text_input(&mut cols[0], p, &mut self.wf_title, "如：PR 安全审计", false, f32::INFINITY);
                    cols[1].label(RichText::new("并行校验命令（逗号分隔）").color(p.fg_muted).size(11.6));
                    studio_text_input(&mut cols[1], p, &mut self.wf_checks, "如：cargo test, cargo clippy", false, f32::INFINITY);
                });
                ui.add_space(8.0);
                studio_multiline_input(ui, p, &mut self.wf_prompt, "提示词骨架...", 2);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.wf_criteria, "验收标准（可选）", false, (ui.available_width() - 120.0).max(200.0));
                    let ready = !self.wf_title.trim().is_empty() && !self.wf_prompt.trim().is_empty();
                    if btn_primary_kbd(ui, p, "保存工作流", None, ready).clicked() && ready {
                        let checks = self.wf_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                        let _ = self.orch.save_custom_workflow(self.wf_title.clone(), self.wf_prompt.clone(), self.wf_criteria.clone(), vec![], checks, false);
                        self.wf_title.clear();
                        self.wf_prompt.clear();
                        self.set_toast("已保存自定义工作流");
                    }
                });
            });
        });
    }

    fn render_notify_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        page_header(
            ui,
            p,
            "14 渠道提醒 & 原生 OS 桌面弹窗",
            "飞书 / 企微 / 钉钉 / QQ / Telegram / Discord / Slack / 邮件 / Bark / Server酱 等 14 个开放协议",
            |ui| {
                if btn_primary(ui, p, "测试原生系统弹窗").clicked() {
                    let _ = send_desktop_popup("FocusDeck Studio (Pure Rust)", "原生桌面通知链路正常，L2 拍板卡将第一时间送达！");
                    self.set_toast("已发送原生系统桌面弹窗测试");
                }
            },
        );
        let specs = all_channel_specs();
        egui::ScrollArea::vertical().show(ui, |ui| {
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, sp) in specs.iter().enumerate() {
                        let label = if sp.supports_two_way { format!("{} · 双向", sp.label) } else { sp.label.to_string() };
                        let resp = if self.ch_spec_idx == i { btn_primary(ui, p, &label) } else { btn_secondary(ui, p, &label) };
                        if resp.clicked() {
                            self.ch_spec_idx = i;
                            self.ch_name = sp.label.into();
                            self.ch_fields.clear();
                            self.ch_two_way = sp.supports_two_way;
                        }
                    }
                });
                let sp = &specs[self.ch_spec_idx];
                ui.add_space(10.0);
                ui.label(RichText::new(sp.hint).color(p.fg_muted).size(12.0));
                ui.add_space(8.0);
                for (fk, fl, secret) in sp.fields {
                    let val = self.ch_fields.entry((*fk).to_string()).or_default();
                    ui.label(RichText::new(*fl).color(p.fg_muted).size(11.6));
                    studio_text_input(ui, p, val, *fl, *secret, 440.0);
                    ui.add_space(4.0);
                }
                ui.add_space(6.0);
                if btn_primary(ui, p, "保存并启用渠道").clicked() {
                    let _ = self.orch.save_notify_channel(sp.channel_type.into(), self.ch_name.clone(), self.ch_two_way, self.ch_fields.clone());
                    self.set_toast(format!("已保存提醒渠道「{}」", self.ch_name));
                }
            });
            let chs = self.orch.store.list_notify_channels();
            if !chs.is_empty() {
                ui.add_space(10.0);
                surface_card(ui, p, |ui| {
                    for ch in chs {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&ch.name).color(p.fg).strong());
                            pill_badge(ui, p, &ch.channel_type, Tone::Neutral);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_notify_channel(&ch.id);
                                }
                                if btn_secondary(ui, p, "测试推送").clicked() {
                                    let ch_c = ch.clone();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let r = send_channel_message(&ch_c, "FocusDeck Studio 联调测试", "100% 纯 Rust 通知链路正常！").await;
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(match r {
                                                Ok(m) => format!("推送成功: {}", m),
                                                Err(e) => format!("推送失败: {}", e),
                                            });
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                    }
                });
            }
        });
    }

    fn render_providers_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        page_header(
            ui,
            p,
            "BYOK 模型提供商 · 本机 CLI 驱动 · 护栏与便携配置",
            "双引擎热插拔：支持远端 /models 拉取、推理档位控制、环境变量一键导入与 Orca settings.json",
            |ui| {
                if btn_secondary(ui, p, "导入环境变量 Key")
                    .on_hover_text("自动读取本机 DEEPSEEK_API_KEY / OPENAI_API_KEY / MINIMAX_API_KEY / GEMINI_API_KEY 等环境变量")
                    .clicked()
                {
                    match self.orch.import_env_providers() {
                        Ok(list) if !list.is_empty() => {
                            self.set_toast(format!("已从环境变量自动导入 {} 项：{}", list.len(), list.join("、")));
                        }
                        Ok(_) => self.set_toast("未检测到常见模型 API Key 环境变量"),
                        Err(e) => self.set_toast(format!("导入失败: {}", e)),
                    }
                }
                if btn_ghost(ui, p, "导出 settings.json")
                    .on_hover_text("导出 Orca Dotfiles 规范的无密便携配置（不含 API Key）")
                    .clicked()
                {
                    match self.orch.export_portable_settings(None) {
                        Ok(path) => self.set_toast(format!("已导出无密配置: {}", path.display())),
                        Err(e) => self.set_toast(format!("导出失败: {}", e)),
                    }
                }
                if btn_ghost(ui, p, "导入 settings.json").clicked() {
                    match self.orch.import_portable_settings(None) {
                        Ok(s) => {
                            self.dark_mode = s.ui_dark_mode;
                            self.palette = Palette::from_dark(self.dark_mode);
                            apply_studio_theme(ctx, &self.palette);
                            self.split_ratio = s.ui_split_ratio;
                            self.sidebar_open = s.ui_sidebar_open;
                            self.split_diff_open = s.ui_split_diff_open;
                            self.inspector_open = s.ui_inspector_open;
                            self.set_toast(format!("已还原便携配置（职业: {} · {}）", s.profession_id, s.reasoning_effort.label()));
                        }
                        Err(e) => self.set_toast(format!("导入失败: {}", e)),
                    }
                }
            },
        );
        let presets = provider_presets();
        egui::ScrollArea::vertical().show(ui, |ui| {
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    let heading = if self.editing_prov_id.is_some() {
                        "1. 编辑 BYOK 模型提供商（留空 API Key 则保留原密钥）"
                    } else {
                        "1. 添加 / 更新 BYOK 模型提供商"
                    };
                    ui.label(RichText::new(heading).color(p.fg).strong().size(14.0));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if self.editing_prov_id.is_some() && btn_ghost(ui, p, "取消编辑").clicked() {
                            self.editing_prov_id = None;
                            self.prov_api_key.clear();
                        }
                        let is_fetching = self.fetching_models.load(Ordering::SeqCst);
                        let fetch_lbl = if is_fetching { "拉取中..." } else { "拉取可用模型 (/models)" };
                        if btn_secondary(ui, p, fetch_lbl)
                            .on_hover_text("向当前 Base URL 发起 GET /models 自动发现可用模型 ID")
                            .clicked()
                            && !is_fetching
                        {
                            let base = self.prov_base_url.clone();
                            let key = if self.prov_api_key.trim().is_empty() {
                                self.editing_prov_id
                                    .as_deref()
                                    .and_then(|eid| self.orch.store.list_providers().into_iter().find(|x| x.id == eid))
                                    .map(|x| x.api_key)
                                    .unwrap_or_default()
                            } else {
                                self.prov_api_key.clone()
                            };
                            let fetched = Arc::clone(&self.fetched_models);
                            let flag = Arc::clone(&self.fetching_models);
                            let toast = Arc::clone(&self.toast);
                            let c = ctx.clone();
                            flag.store(true, Ordering::SeqCst);
                            self.rt.spawn(async move {
                                let res = fetch_provider_models(&base, &key).await;
                                flag.store(false, Ordering::SeqCst);
                                match res {
                                    Ok(ids) => {
                                        let cnt = ids.len();
                                        if let Ok(mut fm) = fetched.lock() {
                                            *fm = ids;
                                        }
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(format!("已从端点拉取 {} 个可用模型，点击下方标签快速填入！", cnt));
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(format!("拉取失败: {}", e));
                                        }
                                    }
                                }
                                c.request_repaint();
                            });
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (i, pr) in presets.iter().enumerate() {
                        let resp = if self.prov_preset_idx == i { btn_primary(ui, p, pr.name) } else { btn_secondary(ui, p, pr.name) };
                        if resp.clicked() {
                            self.prov_preset_idx = i;
                            self.prov_name = pr.name.into();
                            self.prov_base_url = pr.base_url.into();
                            self.prov_model = pr.default_model.into();
                            self.prov_fast_model = pr.fast_model.into();
                        }
                    }
                });
                ui.add_space(10.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("显示名称").color(p.fg_muted).size(11.8));
                    studio_text_input(&mut cols[0], p, &mut self.prov_name, "DeepSeek / MiniMax", false, f32::INFINITY);
                    cols[1].label(RichText::new("API Key（外部密钥代理隔离存储）").color(p.fg_muted).size(11.8));
                    let key_hint = if self.editing_prov_id.is_some() {
                        "留空则保留当前已存密钥，或填入新 Key"
                    } else if presets[self.prov_preset_idx].requires_key {
                        "sk-..."
                    } else {
                        "本地 Ollama / 无鉴权端点可留空"
                    };
                    studio_text_input(&mut cols[1], p, &mut self.prov_api_key, key_hint, true, f32::INFINITY);
                });
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("Base URL（兼容 OpenAI /v1 协议）").color(p.fg_muted).size(11.8));
                    studio_text_input(&mut cols[0], p, &mut self.prov_base_url, "https://api.deepseek.com/v1", false, f32::INFINITY);
                    cols[1].label(RichText::new("10% 旗舰模型 / 90% 轻量模型").color(p.fg_muted).size(11.8));
                    cols[1].columns(2, |mcols| {
                        studio_text_input(&mut mcols[0], p, &mut self.prov_model, "旗舰模型 ID", false, f32::INFINITY);
                        studio_text_input(&mut mcols[1], p, &mut self.prov_fast_model, "轻量模型 ID", false, f32::INFINITY);
                    });
                });

                // Discovered models clickable chips (from live GET /models)
                let discovered = self.fetched_models.lock().map(|m| m.clone()).unwrap_or_default();
                if !discovered.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("远端发现 {} 个模型（点击设旗舰 · 右键设轻量）：", discovered.len())).color(p.fg_subtle).size(11.0));
                        if btn_ghost(ui, p, "清空列表").clicked() {
                            if let Ok(mut fm) = self.fetched_models.lock() {
                                fm.clear();
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for mid in discovered.iter().take(18) {
                            let r = btn_secondary(ui, p, mid);
                            if r.clicked() {
                                self.prov_model = mid.clone();
                                self.set_toast(format!("已设为旗舰模型: {}", mid));
                            } else if r.secondary_clicked() {
                                self.prov_fast_model = mid.clone();
                                self.set_toast(format!("已设为轻量模型: {}", mid));
                            }
                        }
                    });
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.prov_is_default, "设为默认主力提供商");
                    ui.add_space(12.0);
                    // Orca Reasoning Effort selector
                    ui.label(RichText::new("推理深度:").color(p.fg_muted).size(11.6));
                    let cur_eff = self.orch.reasoning_effort();
                    for (eff, lbl) in [
                        (ReasoningEffort::Auto, "默认"),
                        (ReasoningEffort::Low, "Low"),
                        (ReasoningEffort::Medium, "Medium"),
                        (ReasoningEffort::High, "High"),
                    ] {
                        let r = if cur_eff == eff { btn_primary(ui, p, lbl) } else { btn_ghost(ui, p, lbl) };
                        if r.clicked() {
                            let _ = self.orch.set_reasoning_effort(eff);
                            self.set_toast(format!("推理深度档位已设为：{}", eff.label()));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let save_lbl = if self.editing_prov_id.is_some() { "更新提供商配置" } else { "保存提供商配置" };
                        if btn_primary(ui, p, save_lbl).clicked() {
                            let preset = &presets[self.prov_preset_idx];
                            if self.prov_base_url.trim().is_empty() || self.prov_model.trim().is_empty() {
                                self.set_toast("Base URL 与旗舰模型 ID 不能为空");
                            } else if self.editing_prov_id.is_none() && preset.requires_key && self.prov_api_key.trim().is_empty() {
                                self.set_toast(format!("「{}」需要填写 API Key（本地离线模型请选择 Ollama）", preset.name));
                            } else if let Some(eid) = self.editing_prov_id.take() {
                                match self.orch.update_provider(
                                    &eid,
                                    preset.kind,
                                    self.prov_name.clone(),
                                    self.prov_base_url.clone(),
                                    self.prov_api_key.clone(),
                                    self.prov_model.clone(),
                                    self.prov_fast_model.clone(),
                                    self.prov_is_default,
                                ) {
                                    Ok(cfg) => {
                                        self.prov_api_key.clear();
                                        self.set_toast(format!("已更新模型提供商「{}」", cfg.name));
                                    }
                                    Err(e) => self.set_toast(format!("更新失败: {}", e)),
                                }
                            } else {
                                match self.orch.save_provider(
                                    preset.kind,
                                    self.prov_name.clone(),
                                    self.prov_base_url.clone(),
                                    self.prov_api_key.clone(),
                                    self.prov_model.clone(),
                                    self.prov_fast_model.clone(),
                                    self.prov_is_default,
                                ) {
                                    Ok(cfg) => {
                                        self.prov_api_key.clear();
                                        self.set_toast(format!("已保存模型提供商「{}」", cfg.name));
                                    }
                                    Err(e) => self.set_toast(format!("保存失败: {}", e)),
                                }
                            }
                        }
                    });
                });
            });

            let provs = self.orch.store.list_providers();
            if !provs.is_empty() {
                ui.add_space(10.0);
                surface_card(ui, p, |ui| {
                    ui.label(RichText::new(format!("已配置 BYOK 提供商 ({})", provs.len())).color(p.fg_muted).strong().size(12.2));
                    ui.add_space(6.0);
                    for (idx, pr) in provs.iter().enumerate() {
                        if idx > 0 {
                            hairline_divider(ui, p);
                            ui.add_space(6.0);
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&pr.name).color(p.fg).strong().size(13.0));
                            if pr.is_default {
                                pill_badge(ui, p, "默认主力", Tone::Success);
                            }
                            pill_badge(ui, p, &pr.masked_key(), Tone::Neutral);
                            ui.label(RichText::new(format!("{} / {}", pr.default_model, pr.fast_model)).monospace().color(p.fg_muted).size(11.2));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    if self.editing_prov_id.as_deref() == Some(pr.id.as_str()) {
                                        self.editing_prov_id = None;
                                    }
                                    let _ = self.orch.store.delete_provider(&pr.id);
                                    self.set_toast(format!("已删除提供商「{}」", pr.name));
                                }
                                if btn_secondary(ui, p, "编辑").clicked() {
                                    self.editing_prov_id = Some(pr.id.clone());
                                    if let Some(pidx) = presets.iter().position(|x| x.kind == pr.kind) {
                                        self.prov_preset_idx = pidx;
                                    }
                                    self.prov_name = pr.name.clone();
                                    self.prov_base_url = pr.base_url.clone();
                                    self.prov_api_key.clear();
                                    self.prov_model = pr.default_model.clone();
                                    self.prov_fast_model = pr.fast_model.clone();
                                    self.prov_is_default = pr.is_default;
                                    self.set_toast(format!("已载入「{}」进入编辑模式", pr.name));
                                }
                                if !pr.is_default && btn_secondary(ui, p, "设为主力").clicked() {
                                    let _ = self.orch.set_default_provider(&pr.id);
                                    self.set_toast(format!("已将「{}」设为默认主力提供商", pr.name));
                                }
                                if btn_secondary(ui, p, "连通测试").clicked() {
                                    let pr_c = pr.clone();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let r = test_provider_connectivity(&pr_c).await;
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(match r {
                                                Ok(info) => format!("「{}」连通正常 ({})", pr_c.name, info),
                                                Err(e) => format!("「{}」连通失败: {}", pr_c.name, e),
                                            });
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                        ui.label(RichText::new(&pr.base_url).monospace().color(p.fg_subtle).size(10.6));
                        ui.add_space(4.0);
                    }
                });
            }

            ui.add_space(10.0);
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("2. 本机外部 CLI 驱动（Orca 全系订阅统管：dsh / claude / codex / gemini / opencode）").color(p.fg).strong().size(13.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "重新探测").clicked() {
                            let found = discover_cli_drivers();
                            if let Ok(mut d) = self.orch.cli_drivers.lock() {
                                *d = found;
                            }
                            self.set_toast("已重新扫描本机 CLI 驱动");
                        }
                    });
                });
                ui.add_space(6.0);
                let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                for pair in drivers.chunks(2) {
                    ui.columns(2, |cols| {
                        for (ci, d) in pair.iter().enumerate() {
                            Frame::NONE
                                .fill(p.card_elevated)
                                .corner_radius(CornerRadius::same(8))
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .inner_margin(Margin::same(10))
                                .show(&mut cols[ci], |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&d.name).color(p.fg).strong());
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                pill_badge(ui, p, if d.installed { "已就绪" } else { "未安装" }, if d.installed { Tone::Success } else { Tone::Neutral });
                                            });
                                        });
                                        ui.add_space(2.0);
                                        let sub = d.resolved_path.as_deref().unwrap_or(&d.tagline);
                                        ui.label(RichText::new(sub).color(p.fg_muted).size(11.2));
                                    });
                                });
                        }
                    });
                    ui.add_space(6.0);
                }
            });

            ui.add_space(10.0);
            let mut g = self.orch.store.get_guardrails();
            let mut changed = false;
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("3. 核心护栏与金矿开关").color(p.fg).strong().size(14.0));
                ui.add_space(6.0);
                changed |= studio_toggle_row(ui, p, "金矿 #1 · 既有测试防作弊硬锁", "禁止修改 Git HEAD 已存在的老测试来骗取绿灯 (#10)", &mut g.protect_existing_tests);
                hairline_divider(ui, p);
                changed |= studio_toggle_row(ui, p, "金矿 #1 · 契约越界机检", "自动拦截修改任务契约之外的文件 (#01)", &mut g.enforce_contract_files);
                hairline_divider(ui, p);
                changed |= studio_toggle_row(ui, p, "高危操作硬拦截", "阻止 rm -rf / force push / publish 与凭据直读", &mut g.enforce_high_stakes);
                hairline_divider(ui, p);
                changed |= studio_toggle_row(ui, p, "并发同仓自动 Git Worktree 物理隔离", "多后台任务同仓防 #16 并发踩踏", &mut g.auto_worktree_on_overlap);
                hairline_divider(ui, p);
                changed |= studio_toggle_row(ui, p, "L2 拍板卡原生 OS 桌面通知", "通过验真的交付与红线拦截弹出桌面提醒", &mut g.desktop_popup_enabled);
            });
            if changed {
                let _ = self.orch.store.save_guardrails(&g);
                self.set_toast("已保存护栏策略");
            }
        });
    }

    fn render_dispatch_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::Window::new("+ 派发后台隔离 Worker 任务")
            .collapsible(false)
            .resizable(true)
            .default_width(520.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new("任务标题").color(p.fg_muted).size(11.8));
                studio_text_input(ui, p, &mut self.d_title, "20 字以内简短目标", false, f32::INFINITY);
                ui.add_space(6.0);
                ui.label(RichText::new("无损任务说明（自动注入职业红线 + 70/30 账本 + Dead-End 墓碑）").color(p.fg_muted).size(11.8));
                studio_multiline_input(ui, p, &mut self.d_prompt, "描述清晰目标与约束...", 3);
                ui.add_space(6.0);
                ui.label(RichText::new("验收标准 / 允许修改文件 / 并行 ALL 校验命令").color(p.fg_muted).size(11.8));
                studio_text_input(ui, p, &mut self.d_criteria, "验收标准", false, f32::INFINITY);
                ui.add_space(4.0);
                studio_text_input(ui, p, &mut self.d_files, "允许修改文件（逗号分隔）", false, f32::INFINITY);
                ui.add_space(4.0);
                studio_text_input(ui, p, &mut self.d_checks, "并行 ALL 校验命令（如 cargo test, cargo clippy）", false, f32::INFINITY);
                ui.add_space(8.0);
                // F3: Explicit ComputeProfile Selector in Dispatch Modal
                ui.label(RichText::new("显式算力附着档位（杜绝隐式猜路由）").color(p.fg_muted).size(11.8));
                ui.horizontal_wrapped(|ui| {
                    for prof in [
                        ComputeProfile::FsDirect,
                        ComputeProfile::LocalShell,
                        ComputeProfile::IsolatedWorktree,
                        ComputeProfile::RemoteSshGpu,
                    ] {
                        let active = self.d_compute_profile == prof;
                        let r = if active { btn_primary(ui, p, prof.short_tag()) } else { btn_secondary(ui, p, prof.short_tag()) };
                        if r.clicked() {
                            self.d_compute_profile = prof;
                        }
                    }
                });
                if self.d_compute_profile == ComputeProfile::RemoteSshGpu {
                    ui.add_space(4.0);
                    studio_text_input(ui, p, &mut self.d_remote_target, "远端 SSH/GPU 目标（如 ubuntu@gpu-box）", false, f32::INFINITY);
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.d_flagship, "强制旗舰模型");
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let ready = !self.d_title.trim().is_empty() && !self.d_prompt.trim().is_empty();
                        if btn_primary_kbd(ui, p, "立即派发", None, ready).clicked() && ready {
                            let files: Vec<String> = self.d_files.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let checks: Vec<String> = self.d_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let cli = if self.selected_cli.is_empty() { None } else { Some(self.selected_cli.clone()) };
                            let spec = ComputeSpec {
                                profile: self.d_compute_profile,
                                remote_target: if self.d_remote_target.trim().is_empty() { None } else { Some(self.d_remote_target.trim().to_string()) },
                                gpu_required: self.d_compute_profile == ComputeProfile::RemoteSshGpu,
                            };
                            let _guard = self.rt.enter();
                            match self.orch.dispatch_task_with_compute(&self.d_title, &self.d_prompt, &self.d_criteria, files, checks, self.d_flagship, cli, spec, None) {
                                Ok(t) => {
                                    self.set_toast(format!("已派发后台隔离 Worker「{}」(#{})", t.title, t.id));
                                    self.d_title.clear();
                                    self.d_prompt.clear();
                                    self.show_dispatch_modal = false;
                                }
                                Err(e) => self.set_toast(format!("派单失败: {}", e)),
                            }
                        }
                        if btn_secondary(ui, p, "取消").clicked() {
                            self.show_dispatch_modal = false;
                        }
                    });
                });
            });
    }

    fn render_worktree_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::Window::new("+ 新建隔离 Git Worktree（Orca 并行分支）")
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new("新分支名（将在 .focusdeck-worktrees/ 创建独立目录）").color(p.fg_muted).size(11.8));
                studio_text_input(ui, p, &mut self.wt_branch_name, "例如：feat/auth-refactor", false, f32::INFINITY);
                ui.add_space(8.0);
                ui.label(RichText::new("可选 Setup 脚本（创建后自动执行，如 cargo fetch / npm ci）").color(p.fg_muted).size(11.8));
                studio_text_input(ui, p, &mut self.wt_setup_cmd, "留空则直接切入新分支", false, f32::INFINITY);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let ready = !self.wt_branch_name.trim().is_empty();
                        if btn_primary_kbd(ui, p, "创建并切入", None, ready).clicked() && ready {
                            let b = std::mem::take(&mut self.wt_branch_name);
                            let sc = std::mem::take(&mut self.wt_setup_cmd);
                            let sc_opt = if sc.trim().is_empty() { None } else { Some(sc.as_str()) };
                            match create_named_worktree(&self.orch.workspace_dir(), &b, None, sc_opt) {
                                Ok((wt, setup_msg)) => {
                                    let _ = self.orch.set_workspace_dir(std::path::Path::new(&wt.worktree_path));
                                    self.rel_dir.clear();
                                    self.selected_diff_file = None;
                                    self.refresh_workspace_views();
                                    self.show_worktree_modal = false;
                                    let extra = setup_msg.map(|m| format!(" · {}", m)).unwrap_or_default();
                                    self.set_toast(format!("已创建并切入 Worktree「{}」{}", wt.branch, extra));
                                }
                                Err(e) => self.set_toast(format!("创建 Worktree 失败: {}", e)),
                            }
                        }
                        if btn_secondary(ui, p, "取消").clicked() {
                            self.show_worktree_modal = false;
                        }
                    });
                });
            });
    }

    /// Orca / Raycast / Spotlight Style Floating Keyboard Command Palette (`Ctrl+P`) with dim scrim & keycap pills.
    fn render_command_palette(&mut self, ctx: &egui::Context, p: &Palette) {
        // Full-window translucent scrim backdrop (click outside to close!)
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("orca_cmd_palette_scrim"))
            .fixed_pos(screen.min)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                let scrim = if p.is_dark {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 128)
                } else {
                    Color32::from_rgba_unmultiplied(15, 23, 42, 64)
                };
                ui.painter().rect_filled(rect, CornerRadius::ZERO, scrim);
                if resp.clicked() {
                    self.show_cmd_palette = false;
                }
            });

        egui::Window::new("FocusDeck Quick Command Palette")
            .order(egui::Order::Foreground)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .min_width(490.0)
            .max_width(490.0)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 76.0))
            .frame(
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.0_f32, p.border_strong))
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let resp = studio_text_input(
                        ui,
                        p,
                        &mut self.cmd_palette_query,
                        "输入命令或关键词筛选... (↑↓ 选择 · Enter 执行 · Esc 关闭)",
                        false,
                        (ui.available_width() - 48.0).max(200.0),
                    );
                    if self.cmd_palette_just_opened {
                        resp.request_focus();
                        self.cmd_palette_just_opened = false;
                    }
                    if btn_ghost(ui, p, "Esc").clicked() {
                        self.show_cmd_palette = false;
                    }
                });
                ui.add_space(8.0);
                hairline_divider(ui, p);
                ui.add_space(6.0);

                let q = self.cmd_palette_query.trim().to_lowercase();
                let all_commands: Vec<(&str, &str, &str)> = vec![
                    ("dispatch", "派发后台隔离 Worker 任务", "Ctrl K"),
                    ("new_worktree", "新建隔离 Git Worktree 分支（支持 Setup 脚本）", "+ 分支"),
                    ("toggle_term", "切换左侧窗格：对话 Chat ↔ 原生终端", "Ctrl J"),
                    ("toggle_diff", "展开 / 收起 All Changes 语法着色 Diff 分屏", "Ctrl \\"),
                    ("toggle_sidebar", "展开 / 收起左侧 Agents & Projects 边栏", "Ctrl B"),
                    ("fork_latest", "F1 原子分叉当前 Turn + 隔离 Worktree", "/fork"),
                    ("flat_gc", "F5 执行隐式检查点扁平 GC 瘦身", "/gc"),
                    ("soft_compact", "执行 0.6E 热缓软压（FTS5 原文永存）", "/compact"),
                    ("l5_evolve", "运行 L5 护栏自进化分析", "/evolve"),
                    ("digest", "生成零 Token 工作日报", "/digest"),
                    ("export_settings", "导出无密便携配置 (Orca settings.json)", "JSON"),
                    ("toggle_mode", "切换模式：常驻管家 K≥3 ↔ 单线直聊 K=1", "/mode"),
                    ("toggle_theme", "切换明暗主题：Orca Carbon ↔ Paper", "/theme"),
                    ("open_cockpit", "跳转到专注拍板台 (L2 金字塔门禁)", "Ctrl 2"),
                    ("open_goldmines", "跳转到 7 大金矿 & 存算分离北极星遥测", "Ctrl 4"),
                    ("open_providers", "跳转到 BYOK 模型配置 & 本机 CLI 驱动", "Ctrl 7"),
                ];

                let filtered: Vec<(&str, &str, &str)> = all_commands
                    .into_iter()
                    .filter(|(id, label, tag)| {
                        q.is_empty()
                            || label.to_lowercase().contains(&q)
                            || tag.to_lowercase().contains(&q)
                            || id.contains(&q)
                    })
                    .collect();

                if !filtered.is_empty() {
                    if self.cmd_palette_idx >= filtered.len() {
                        self.cmd_palette_idx = 0;
                    }
                    if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        self.cmd_palette_idx = (self.cmd_palette_idx + 1) % filtered.len();
                    }
                    if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                        self.cmd_palette_idx = if self.cmd_palette_idx == 0 {
                            filtered.len() - 1
                        } else {
                            self.cmd_palette_idx - 1
                        };
                    }
                }

                let mut triggered: Option<&str> = None;
                if !filtered.is_empty() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    triggered = Some(filtered[self.cmd_palette_idx].0);
                }

                for (idx, (id, label, tag)) in filtered.iter().enumerate() {
                    let is_sel = idx == self.cmd_palette_idx;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                    if resp.hovered() {
                        self.cmd_palette_idx = idx;
                    }
                    if ui.is_rect_visible(rect) {
                        let pnt = ui.painter();
                        if is_sel || resp.hovered() {
                            pnt.rect_filled(rect, CornerRadius::same(7), p.card_selected);
                        }
                        pnt.text(
                            egui::pos2(rect.left() + 10.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            *label,
                            egui::FontId::proportional(12.4),
                            p.fg,
                        );
                        let tag_g = pnt.layout_no_wrap(
                            (*tag).to_string(),
                            egui::FontId::monospace(10.0),
                            if is_sel { p.fg } else { p.fg_subtle },
                        );
                        let cap_w = tag_g.size().x + 10.0;
                        let cap_rect = egui::Rect::from_min_size(
                            egui::pos2(rect.right() - cap_w - 8.0, rect.center().y - 9.0),
                            Vec2::new(cap_w, 18.0),
                        );
                        pnt.rect_filled(cap_rect, CornerRadius::same(4), p.input_bg);
                        pnt.rect_stroke(cap_rect, CornerRadius::same(4), Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
                        pnt.galley(
                            egui::pos2(cap_rect.center().x - tag_g.size().x / 2.0, cap_rect.center().y - tag_g.size().y / 2.0),
                            tag_g,
                            if is_sel { p.fg } else { p.fg_subtle },
                        );
                    }
                    if resp.clicked() {
                        triggered = Some(*id);
                    }
                }

                if let Some(cmd) = triggered {
                    self.show_cmd_palette = false;
                    match cmd {
                        "dispatch" => self.show_dispatch_modal = true,
                        "new_worktree" => self.show_worktree_modal = true,
                        "export_settings" => match self.orch.export_portable_settings(None) {
                            Ok(path) => self.set_toast(format!("已导出无密配置: {}", path.display())),
                            Err(e) => self.set_toast(format!("导出失败: {}", e)),
                        },
                        "open_providers" => self.tab = MainTab::Providers,
                        "toggle_term" => {
                            self.tab = MainTab::Chat;
                            self.left_pane_mode = if self.left_pane_mode == LeftPaneMode::Chat {
                                LeftPaneMode::Terminal
                            } else {
                                LeftPaneMode::Chat
                            };
                        }
                        "toggle_diff" => {
                            self.tab = MainTab::Chat;
                            self.split_diff_open = !self.split_diff_open;
                            self.save_ui_prefs();
                        }
                        "toggle_sidebar" => {
                            self.sidebar_open = !self.sidebar_open;
                            self.save_ui_prefs();
                        }
                        "fork_latest" => {
                            let turn = self.orch.store.next_turn(COORDINATOR_SESSION_ID).saturating_sub(1).max(1);
                            match self.orch.atomic_fork_at_turn(turn) {
                                Ok(r) => {
                                    self.set_toast(r.summary);
                                    self.refresh_workspace_views();
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                        "flat_gc" => {
                            let r = self.orch.run_checkpoint_flat_gc(12, true);
                            self.set_toast(r.summary);
                        }
                        "soft_compact" => {
                            let n = self.orch.store.soft_compact(COORDINATOR_SESSION_ID, 10);
                            self.set_toast(format!("0.6E 软压完成：折叠 {} 条早期消息", n));
                        }
                        "l5_evolve" => match self.orch.trigger_l5_evolution() {
                            Some(prop) => self.set_toast(format!("已生成 L5 提案「{}」", prop.title)),
                            None => self.set_toast("当前护栏处于健康状态"),
                        },
                        "digest" => self.digest_modal = Some(self.orch.generate_zero_token_digest()),
                        "toggle_mode" => {
                            let next = if self.orch.mode() == InteractionMode::Steward {
                                InteractionMode::Direct
                            } else {
                                InteractionMode::Steward
                            };
                            let _ = self.orch.set_mode(next);
                            self.set_toast(format!("已切换模式：{:?}", next));
                        }
                        "toggle_theme" => self.toggle_theme(ctx),
                        "open_cockpit" => self.tab = MainTab::Cockpit,
                        "open_goldmines" => self.tab = MainTab::Goldmines,
                        _ => {}
                    }
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([1040.0, 680.0])
        .with_title("FocusDeck Studio — 100% Pure Rust 原生工作台 (Orca Edition)");
    if let Some(icon) = load_embedded_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "FocusDeck Studio",
        options,
        Box::new(|cc| Ok(Box::new(FocusDeckApp::new(cc)))),
    )
}
