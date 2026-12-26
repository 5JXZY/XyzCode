//! FocusDeck Studio — 100% Pure Rust Native GPU Desktop Workbench.
//! Redesigned with an Apple Sequoia × Linear × Zed studio design system.
//! Zero Electron · Zero Node · Zero JS/TS/HTML/CSS · Single Native Binary (~9.5 MB).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod theme;
mod widgets;

use crate::theme::{
    apply_studio_theme, install_studio_fonts, load_brand_logo_texture, load_embedded_window_icon,
    Palette,
};
use crate::widgets::{
    accent_card, assistant_avatar, btn_ghost, btn_primary, btn_primary_kbd, btn_secondary,
    btn_tone, centered_column, empty_state, floating_toast, hairline_divider, kpi_tile,
    nav_rail_item, page_header, pill_badge, rich_markdown_block, segmented_pill,
    starter_prompt_chip, studio_multiline_input, studio_text_input, studio_toggle_row,
    surface_card, theme_toggle_pill, tinted_card, NavIcon, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::agent::{discover_cli_drivers, test_provider_connectivity};
use focusdeck_core::git::{
    get_workspace_diff, list_workspace_entries, revert_single_file, FileDiff, WorkspaceEntry,
};
use focusdeck_core::goldmines::{stage_permission_boundary, PipelineStage};
use focusdeck_core::notify::{all_channel_specs, send_channel_message, send_desktop_popup};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::professions::{all_professions, get_profession};
use focusdeck_core::types::{
    provider_presets, InteractionMode, ProviderKind, Task, TaskStatus, VerbatimRecallHit,
    COORDINATOR_SESSION_ID,
};
use std::collections::HashMap;
use std::fs;
use std::sync::{atomic::Ordering, Arc, Mutex};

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
enum DrawerTab {
    Diff,
    FilesAndCkpt,
    Terminal,
    Memory,
}

struct FocusDeckApp {
    rt: tokio::runtime::Runtime,
    orch: Arc<FocusOrchestrator>,
    logo_tex: Option<egui::TextureHandle>,
    dark_mode: bool,
    palette: Palette,
    tab: MainTab,
    drawer_open: bool,
    drawer_tab: DrawerTab,
    toast: Arc<Mutex<Option<String>>>,

    // Onboarding dismiss flag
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

    // Digest modal
    digest_modal: Option<String>,

    // Right drawer state
    diff_cache: (bool, String, Vec<FileDiff>),
    rel_dir: String,
    file_entries: Vec<WorkspaceEntry>,
    preview_file: Option<(String, String)>,
    annotate_target: Option<(String, String)>,
    annotate_note: String,
    term_cmd: String,
    recall_query: String,
    recall_hits: Vec<VerbatimRecallHit>,
    new_ledger_kind: String,
    new_ledger_text: String,
    new_de_problem: String,
    new_de_approach: String,
    new_de_reason: String,

    // Outbox notes
    outbox_notes: HashMap<String, String>,

    // Provider form
    prov_preset_idx: usize,
    prov_name: String,
    prov_base_url: String,
    prov_api_key: String,
    prov_model: String,
    prov_fast_model: String,
    prov_is_default: bool,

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
        let dark_mode = std::env::var("FOCUSDECK_SNAPSHOT_LIGHT").ok().as_deref() != Some("1");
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

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let orch = FocusOrchestrator::open(None, None).expect("open focusdeck store");
        let cwd = orch.workspace_dir();
        let diff_cache = get_workspace_diff(&cwd);
        let file_entries = list_workspace_entries(&cwd, "");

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
            drawer_open: true,
            drawer_tab: DrawerTab::Diff,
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
            digest_modal: None,
            diff_cache,
            rel_dir: String::new(),
            file_entries,
            preview_file: None,
            annotate_target: None,
            annotate_note: String::new(),
            term_cmd: "git status".into(),
            recall_query: String::new(),
            recall_hits: vec![],
            new_ledger_kind: "constraint".into(),
            new_ledger_text: String::new(),
            new_de_problem: String::new(),
            new_de_approach: String::new(),
            new_de_reason: String::new(),
            outbox_notes: HashMap::new(),
            prov_preset_idx: 0,
            prov_name: first.name.into(),
            prov_base_url: first.base_url.into(),
            prov_api_key: String::new(),
            prov_model: first.default_model.into(),
            prov_fast_model: first.fast_model.into(),
            prov_is_default: true,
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

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.dark_mode = !self.dark_mode;
        self.palette = Palette::from_dark(self.dark_mode);
        apply_studio_theme(ctx, &self.palette);
    }

    fn refresh_workspace_views(&mut self) {
        let cwd = self.orch.workspace_dir();
        self.diff_cache = get_workspace_diff(&cwd);
        self.file_entries = list_workspace_entries(&cwd, &self.rel_dir);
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

        // Keyboard shortcut Ctrl+K to open Dispatch modal
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            self.show_dispatch_modal = !self.show_dispatch_modal;
        }

        if is_busy || active_workers > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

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
        // 1. LEFT NAVIGATION RAIL (Linear × Zed × Apple Sequoia Sidebar)
        // ====================================================================
        egui::SidePanel::left("fd_left_rail")
            .resizable(false)
            .exact_width(256.0)
            .frame(
                Frame::NONE
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin { left: 12, right: 12, top: 10, bottom: 12 }),
            )
            .show(ctx, |ui| {
                // Brand Identity Row (aligned 52px header band matching TopBar & Right Drawer)
                ui.allocate_ui(Vec2::new(ui.available_width(), 34.0), |ui| {
                    ui.horizontal_centered(|ui| {
                        if let Some(ref tex) = self.logo_tex {
                            ui.add(
                                egui::Image::new(tex)
                                    .fit_to_exact_size(Vec2::splat(30.0))
                                    .corner_radius(CornerRadius::same(7)),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new("FocusDeck Studio").color(p.fg).strong().size(14.5));
                            let (dot_col, status_txt) = if !is_busy && active_workers == 0 {
                                (p.success, "休眠待命 · 0 Token")
                            } else {
                                (p.warning, "后台推进中")
                            };
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.label(RichText::new("●").color(dot_col).size(8.5));
                                ui.label(RichText::new(status_txt).color(p.fg_subtle).size(10.8));
                            });
                        });
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if theme_toggle_pill(ui, &p, self.dark_mode).clicked() {
                                self.toggle_theme(ctx);
                            }
                        });
                    });
                });

                ui.add_space(7.0);
                hairline_divider(ui, &p);
                ui.add_space(10.0);

                // Section 1: Workspace Core
                ui.label(RichText::new("  核心工作台").color(p.fg_subtle).strong().size(11.0));
                ui.add_space(4.0);

                let mode_tag = if self.orch.mode() == InteractionMode::Direct { "K=1" } else { "主线" };
                if nav_rail_item(ui, &p, NavIcon::Chat, "常驻管家主线", Some((mode_tag, Tone::Brand)), self.tab == MainTab::Chat) {
                    self.tab = MainTab::Chat;
                }
                let l2_count_s = unread_l2.len().to_string();
                let l2_tone = if unread_l2.is_empty() { Tone::Neutral } else { Tone::Danger };
                if nav_rail_item(ui, &p, NavIcon::Inbox, "专注拍板台 (L2)", Some((&l2_count_s, l2_tone)), self.tab == MainTab::Cockpit) {
                    self.tab = MainTab::Cockpit;
                }
                let worker_badge = format!("{}/{}", active_workers, tasks.len());
                let w_tone = if active_workers > 0 { Tone::Warning } else { Tone::Neutral };
                if nav_rail_item(ui, &p, NavIcon::Workers, "受管会话池", Some((&worker_badge, w_tone)), self.tab == MainTab::Workers) {
                    self.tab = MainTab::Workers;
                }

                ui.add_space(12.0);
                ui.label(RichText::new("  工程与护栏").color(p.fg_subtle).strong().size(11.0));
                ui.add_space(4.0);

                if nav_rail_item(ui, &p, NavIcon::Shield, "7 大金矿 & 体检", Some(("16诊", Tone::Purple)), self.tab == MainTab::Goldmines) {
                    self.tab = MainTab::Goldmines;
                }
                if nav_rail_item(ui, &p, NavIcon::Briefcase, "职业包 & 工作流", Some(("14", Tone::Neutral)), self.tab == MainTab::Workflows) {
                    self.tab = MainTab::Workflows;
                }
                let ch_count = channels.len().to_string();
                if nav_rail_item(ui, &p, NavIcon::Bell, "14 渠道提醒", Some((&ch_count, Tone::Neutral)), self.tab == MainTab::Notify) {
                    self.tab = MainTab::Notify;
                }
                let prov_count = providers.len().to_string();
                let prov_tone = if providers.is_empty() { Tone::Warning } else { Tone::Success };
                if nav_rail_item(ui, &p, NavIcon::Sliders, "模型 & CLI & 护栏", Some((&prov_count, prov_tone)), self.tab == MainTab::Providers) {
                    self.tab = MainTab::Providers;
                }

                ui.add_space(14.0);

                // Workspace Selector Card
                ui.horizontal(|ui| {
                    ui.label(RichText::new("  当前工作区").color(p.fg_subtle).strong().size(11.0));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, &p, "切换目录").clicked() {
                            if let Some(dir) = rfd::FileDialog::new()
                                .set_directory(self.orch.workspace_dir())
                                .pick_folder()
                            {
                                let _ = self.orch.set_workspace_dir(&dir);
                                self.rel_dir.clear();
                                self.refresh_workspace_views();
                                self.set_toast(format!("已切换工作区: {}", dir.display()));
                            }
                        }
                    });
                });
                ui.add_space(3.0);
                let ws_str = self.orch.workspace_dir().to_string_lossy().to_string();
                let ws_short = if ws_str.chars().count() > 28 {
                    let tail: String = ws_str.chars().rev().take(25).collect::<String>().chars().rev().collect();
                    format!("...{}", tail)
                } else {
                    ws_str.clone()
                };
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(9))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&ws_short).monospace().color(p.fg).size(11.5))
                                .on_hover_text(&ws_str);
                            ui.add_space(4.0);
                            let prof = get_profession(&self.orch.profession_id());
                            ui.horizontal(|ui| {
                                pill_badge(ui, &p, prof.name, Tone::Brand);
                                ui.label(RichText::new("红线生效").color(p.fg_subtle).size(10.5));
                            });
                        });
                    });

                // Bottom Operational Telemetry Footer
                ui.with_layout(egui::Layout::bottom_up(Align::LEFT), |ui| {
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(9))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("MITNC-1.0 · Pure Rust").color(p.fg_subtle).size(10.8));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new("v1.1.0").color(p.fg_subtle).size(10.8));
                                });
                            });
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("一次通过率").color(p.fg_muted).size(11.5));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{}% · ACI 省 {} 字", roi.first_pass_rate_pct, roi.aci_chars_saved))
                                            .color(p.success_fg)
                                            .strong()
                                            .size(11.5),
                                    );
                                });
                            });
                        });
                });
            });

        // ====================================================================
        // 2. RIGHT COLLAPSIBLE ENGINEERING DRAWER (Zed / Orca Style)
        // ====================================================================
        if self.drawer_open {
            egui::SidePanel::right("fd_right_drawer")
                .resizable(true)
                .default_width(385.0)
                .min_width(310.0)
                .max_width(620.0)
                .frame(
                    Frame::NONE
                        .fill(p.sidebar)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin { left: 12, right: 12, top: 10, bottom: 10 }),
                )
                .show(ctx, |ui| {
                    ui.allocate_ui(Vec2::new(ui.available_width(), 34.0), |ui| {
                        ui.horizontal_centered(|ui| {
                            segmented_pill(
                                ui,
                                &p,
                                &mut self.drawer_tab,
                                &[
                                    (DrawerTab::Diff, "Diff 批注"),
                                    (DrawerTab::FilesAndCkpt, "文件/快照"),
                                    (DrawerTab::Terminal, "终端"),
                                    (DrawerTab::Memory, "记忆/墓碑"),
                                ],
                            );
                        });
                    });
                    ui.add_space(7.0);
                    hairline_divider(ui, &p);
                    ui.add_space(10.0);
                    self.render_right_drawer(ui, ctx, &p);
                });
        }

        // ====================================================================
        // 3. TOP COMMAND HEADER BAR (Aligned 52px Chrome Bar, Apple Sequoia)
        // ====================================================================
        egui::TopBottomPanel::top("fd_topbar")
            .exact_height(52.0)
            .frame(
                Frame::NONE
                    .fill(p.topbar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);

                    let mut cur_mode = self.orch.mode();
                    if segmented_pill(
                        ui,
                        &p,
                        &mut cur_mode,
                        &[
                            (InteractionMode::Steward, "常驻管家 K≥3"),
                            (InteractionMode::Direct, "单线直聊 K=1"),
                        ],
                    ) {
                        let _ = self.orch.set_mode(cur_mode);
                        self.set_toast(if cur_mode == InteractionMode::Direct {
                            "已切换：单线直聊模式 (K=1 零协调税)"
                        } else {
                            "已切换：常驻管家模式 (K≥3 并发拆单隔离)"
                        });
                    }

                    if btn_secondary(ui, &p, "0.6E 软压").clicked() {
                        let n = self.orch.store.soft_compact(COORDINATOR_SESSION_ID, 10);
                        self.set_toast(format!("0.6E 软压完成：折叠 {} 条早期消息，FTS5 原文永久保留", n));
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, &p, if self.drawer_open { "收起右栏 >" } else { "< 工程抽屉" }).clicked() {
                            self.drawer_open = !self.drawer_open;
                        }
                        if btn_primary_kbd(ui, &p, "+ 派发", Some("Ctrl K"), true).clicked() {
                            self.show_dispatch_modal = true;
                        }
                        if btn_secondary(ui, &p, "零 Token 日报").clicked() {
                            self.digest_modal = Some(self.orch.generate_zero_token_digest());
                        }
                    });
                });
            });

        // ====================================================================
        // 4. CENTER MAIN STAGE
        // ====================================================================
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(p.canvas).inner_margin(Margin::symmetric(20, 14)))
            .show(ctx, |ui| match self.tab {
                MainTab::Chat => self.render_chat_view(ui, ctx, &p, is_busy, providers.is_empty()),
                MainTab::Cockpit => self.render_cockpit_view(ui, &p, &unread_l2, &roi),
                MainTab::Workers => self.render_workers_view(ui, &p, &tasks),
                MainTab::Goldmines => self.render_goldmines_view(ui, &p),
                MainTab::Workflows => self.render_workflows_view(ui, &p),
                MainTab::Notify => self.render_notify_view(ui, ctx, &p),
                MainTab::Providers => self.render_providers_view(ui, ctx, &p),
            });

        // Floating HUD Toast (bottom-right overlay, zero layout shift!)
        let toast_msg = self.toast.lock().ok().and_then(|t| t.clone());
        if let Some(msg) = toast_msg {
            if floating_toast(ctx, &p, &msg) {
                if let Ok(mut t) = self.toast.lock() {
                    *t = None;
                }
            }
        }

        // Dispatch Modal
        if self.show_dispatch_modal {
            self.render_dispatch_modal(ctx, &p);
        }

        // Digest Modal
        if let Some(md) = self.digest_modal.clone() {
            egui::Window::new("零 Token 工作日报")
                .collapsible(false)
                .resizable(true)
                .default_width(600.0)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        surface_card(ui, &p, |ui| {
                            rich_markdown_block(ui, &p, &md);
                        });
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
    fn render_chat_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        is_busy: bool,
        no_providers: bool,
    ) {
        let msgs = self.orch.store.list_messages(COORDINATOR_SESSION_ID, false, 120);

        // Reserve exact bottom height so the full composer card sits cleanly with zero bottom clipping
        let composer_h = 162.0;
        let feed_h = (ui.available_height() - composer_h).max(180.0);

        // Scrollable Permanent Continuous Thread (expands to fill remaining vertical space)
        egui::ScrollArea::vertical()
            .id_salt("fd_chat_scroll")
            .auto_shrink([false, false])
            .min_scrolled_height(feed_h)
            .max_height(feed_h)
            .stick_to_bottom(msgs.len() > 1 || is_busy)
            .show(ui, |ui| {
                // Quick 60-second inline onboarding card (restrained Linear/Apple obsidian card + 3px brand stripe)
                if no_providers && !self.onboarding_dismissed {
                    centered_column(ui, 860.0, |ui, col_w| {
                        accent_card(ui, p, Tone::Brand, |ui| {
                            ui.horizontal(|ui| {
                                pill_badge(ui, p, "快速激活", Tone::Brand);
                                ui.label(RichText::new("60 秒连接你的主力大模型").color(p.fg).strong().size(14.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "稍后再配 ×").clicked() {
                                        self.onboarding_dismissed = true;
                                    }
                                });
                            });
                            ui.add_space(2.0);
                            ui.label(RichText::new("零外部依赖，填入 1 个 API Key 即刻开跑（本地密钥隔离代理保护，永不进入模型上下文）：").color(p.fg_muted).size(11.8));
                            ui.add_space(6.0);
                            let presets = provider_presets();
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                for (i, pr) in presets.iter().take(7).enumerate() {
                                    let active = self.ob_preset_idx == i;
                                    let resp = if active {
                                        btn_tone(ui, p, pr.name, Tone::Brand)
                                    } else {
                                        btn_secondary(ui, p, pr.name)
                                    };
                                    if resp.clicked() {
                                        self.ob_preset_idx = i;
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let pr = &presets[self.ob_preset_idx];
                                let hint = if pr.requires_key {
                                    "粘贴你的 API Key (sk-...)"
                                } else {
                                    "Ollama 本地离线模型可直接留空"
                                };
                                studio_text_input(ui, p, &mut self.ob_api_key, hint, true, (col_w - 178.0).max(200.0));
                                let can_save = !pr.requires_key || !self.ob_api_key.trim().is_empty();
                                if btn_primary_kbd(ui, p, "立即激活", None, can_save).clicked() && can_save {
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
                                    self.set_toast(format!("已激活 {} ({})，随时开跑！", pr.name, pr.default_model));
                                }
                            });
                        });
                    });
                    ui.add_space(10.0);
                }
                for m in &msgs {
                    centered_column(ui, 860.0, |ui, _| {
                        if m.role == "user" {
                            accent_card(ui, p, Tone::Brand, |ui| {
                                ui.horizontal(|ui| {
                                    pill_badge(ui, p, "你", Tone::Brand);
                                    ui.label(RichText::new(format!("Turn #{}", m.turn)).color(p.fg_subtle).size(11.3));
                                });
                                ui.add_space(5.0);
                                rich_markdown_block(ui, p, &m.content);
                            });
                        } else {
                            surface_card(ui, p, |ui| {
                                ui.horizontal(|ui| {
                                    assistant_avatar(ui, p);
                                    let who = m.model_label.as_deref().unwrap_or("FocusDeck 常驻管家");
                                    ui.label(RichText::new(who).color(p.fg).strong().size(13.0));
                                    pill_badge(ui, p, &format!("Turn #{}", m.turn), Tone::Neutral);
                                    if m.compacted {
                                        pill_badge(ui, p, "0.6E 已软压 · FTS5 可回查", Tone::Brand);
                                    }
                                });
                                ui.add_space(7.0);
                                hairline_divider(ui, p);
                                ui.add_space(8.0);
                                rich_markdown_block(ui, p, &m.content);
                                if !m.tool_calls.is_empty() {
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for tc in &m.tool_calls {
                                            let saved = tc.raw_output_chars.saturating_sub(tc.compressed_chars);
                                            let txt = if saved > 0 {
                                                format!("{} · ACI 省 {} 字", tc.name, saved)
                                            } else {
                                                format!("{} ({})", tc.name, tc.result_summary)
                                            };
                                            let tone = match tc.status.as_str() {
                                                "done" => Tone::Success,
                                                "blocked" => Tone::Danger,
                                                "error" => Tone::Warning,
                                                _ => Tone::Neutral,
                                            };
                                            pill_badge(ui, p, &txt, tone);
                                        }
                                    });
                                }
                            });
                        }
                    });
                    ui.add_space(10.0);
                }

                // Claude Desktop / Cursor style 2x2 Quick-Start Prompt Cards on welcome stage
                if msgs.len() <= 1 && !is_busy {
                    centered_column(ui, 860.0, |ui, _| {
                        ui.label(RichText::new("快捷起步 · 一键填充常驻主线指令").color(p.fg_subtle).strong().size(11.2));
                        ui.add_space(6.0);
                        ui.columns(2, |cols| {
                            if starter_prompt_chip(
                                &mut cols[0],
                                p,
                                "K≥3 并发拆单",
                                "把当前需求拆解为独立并行 Worker 任务",
                                "自动 Worktree 物理隔离 + 独立只读 Verifier 验真",
                                Tone::Brand,
                            ) {
                                self.chat_input = "请分析当前工作区代码，把下一个核心迭代拆解为 2–3 个互不冲突的后台并发子任务，并为每个任务指定允许修改的文件范围和并行校验命令。".into();
                            }
                            if starter_prompt_chip(
                                &mut cols[1],
                                p,
                                "Git 契约审计",
                                "审查当前工作区全部未提交代码变更",
                                "检查接口契约一致性、边界条件与潜在回归风险",
                                Tone::Success,
                            ) {
                                self.chat_input = "请结合右侧当前工作区的 Git Diff，逐文件做一次生产级代码审查，重点指出潜在逻辑 Bug、边界遗漏和性能隐患。".into();
                            }
                        });
                        ui.add_space(8.0);
                        ui.columns(2, |cols| {
                            if starter_prompt_chip(
                                &mut cols[0],
                                p,
                                "7 大金矿体检",
                                "执行规则防腐减法体检与 16 故障归因",
                                "自动清理零命中冗余规则，释放强模型推理带宽",
                                Tone::Purple,
                            ) {
                                self.tab = MainTab::Goldmines;
                            }
                            if starter_prompt_chip(
                                &mut cols[1],
                                p,
                                "职业红线评审",
                                "按当前职业场景规范做架构与安全验收",
                                "自动注入专属领域红线，输出 <=450 字金字塔结论",
                                Tone::Warning,
                            ) {
                                self.chat_input = "请严格依据当前职业场景包的领域红线，对本项目架构与核心模块进行一次验收评估，按结论先行输出 3 条最高优先级改进项。".into();
                            }
                        });
                    });
                }

                if is_busy {
                    let preview = self.orch.streaming_preview.lock().map(|s| s.clone()).unwrap_or_default();
                    let beat = self.orch.live_heartbeat.lock().map(|s| s.clone()).unwrap_or_default();
                    centered_column(ui, 860.0, |ui, _| {
                        surface_card(ui, p, |ui| {
                            ui.horizontal(|ui| {
                                assistant_avatar(ui, p);
                                pill_badge(ui, p, "实时流式生成中", Tone::Warning);
                                ui.label(RichText::new(&beat).color(p.fg_muted).size(12.0));
                            });
                            ui.add_space(6.0);
                            if preview.is_empty() {
                                ui.label(RichText::new("正在读取工作区上下文与 70/30 账本...").color(p.fg_subtle));
                            } else {
                                rich_markdown_block(ui, p, &preview);
                            }
                        });
                    });
                }
            });

        ui.add_space(8.0);

        // Unified Mainstream Bottom-Docked Rounded Composer Card (Cursor / Claude Desktop / ZCode style)
        centered_column(ui, 860.0, |ui, _| {
            let comp_id = ui.make_persistent_id("fd_main_composer");
            let focused = ctx.memory(|m| m.has_focus(comp_id));
            let comp_stroke = if focused {
                Stroke::new(1.5_f32, p.brand)
            } else {
                Stroke::new(1.0_f32, p.border_strong)
            };
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(13))
                .stroke(comp_stroke)
                .inner_margin(Margin::symmetric(15, 11))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        let hint = if self.orch.mode() == InteractionMode::Direct {
                            "单线直聊模式 (K=1 · 零协调税)：直接描述你想改的文件或问题，Ctrl+Enter 立即发送..."
                        } else {
                            "永久连续主线（无新建对话按钮 · FTS5 跨月记忆）：交代目标、并发拆单或追问历史决策..."
                        };
                        let te = ui.add(
                            egui::TextEdit::multiline(&mut self.chat_input)
                                .id(comp_id)
                                .frame(false)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .hint_text(RichText::new(hint).color(p.fg_subtle)),
                        );

                        let ctrl_enter = te.has_focus()
                            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));

                        ui.add_space(6.0);
                        hairline_divider(ui, p);
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                            egui::ComboBox::from_id_salt("fd_engine_selector")
                                .selected_text(if self.selected_cli.is_empty() {
                                    "引擎 · 内置纯 Rust BYOK".to_string()
                                } else {
                                    format!("外部 CLI · {}", self.selected_cli)
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.selected_cli, String::new(), "内置纯 Rust BYOK（默认）");
                                    for d in drivers.iter().filter(|d| d.installed) {
                                        ui.selectable_value(&mut self.selected_cli, d.id.clone(), format!("CLI: {}", d.name));
                                    }
                                });

                            ui.label(RichText::new("原文永存 SQLite FTS5").color(p.fg_subtle).size(11.2));

                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                let can_send = !is_busy && !self.chat_input.trim().is_empty();
                                let send_clicked = btn_primary_kbd(ui, p, "发送", Some("Ctrl ↵"), can_send).clicked();
                                if can_send && (send_clicked || ctrl_enter) {
                                    let text = std::mem::take(&mut self.chat_input);
                                    self.send_chat_async(text, ctx);
                                }
                            });
                        });
                    });
                });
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
            |ui| {
                if btn_primary(ui, p, "+ 派发任务").clicked() {
                    self.show_dispatch_modal = true;
                }
            },
        );

        // 4-Column Apple Sequoia KPI Grid (true equal-width vertical columns)
        ui.columns(4, |cols| {
            kpi_tile(
                &mut cols[0],
                p,
                "待你拍板 (L2)",
                "<=450字",
                &unread_l2.len().to_string(),
                if unread_l2.is_empty() { "当前零打扰" } else { "建议按序拍板" },
                (unread_l2.len() as f32 / 5.0).min(1.0),
                if unread_l2.is_empty() { Tone::Success } else { Tone::Warning },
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
                "✓",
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
                            Tone::Brand
                        };
                        let label = if item.high_stakes_blocked {
                            "高危红线"
                        } else if item.budget_fuse_tripped {
                            "保险丝熔断"
                        } else if item.kind == "l5_proposal" {
                            "L5 自进化"
                        } else {
                            "L2 拍板"
                        };
                        pill_badge(ui, p, label, tone);
                        ui.label(RichText::new(&item.title).color(p.fg).strong().size(15.0));
                    });

                    if let Some(ref d) = item.diagnosis {
                        ui.add_space(6.0);
                        tinted_card(ui, p, Tone::Danger, |ui| {
                            ui.label(
                                RichText::new(format!("Layer Doctor 归因: {} · {}", d.layer.label(), d.title))
                                    .color(p.danger_fg)
                                    .strong()
                                    .size(12.5),
                            );
                            ui.label(RichText::new(format!("证据: {}  |  一键根治建议: {}", d.evidence, d.one_click_cure)).color(p.fg_muted).size(12.0));
                        });
                    }

                    ui.add_space(6.0);
                    Frame::NONE
                        .fill(p.input_bg)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            rich_markdown_block(ui, p, &item.summary);
                        });

                    ui.add_space(10.0);
                    let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                    let mut need_refresh = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut note)
                                .hint_text("可选：放行备注或返工修正方向...")
                                .desired_width(260.0),
                        );
                        let _guard = self.rt.enter();
                        if btn_tone(ui, p, "拍板放行", Tone::Success).clicked() {
                            if let Ok(msg) = self.orch.act_outbox(&item.id, "approve", &note) {
                                self.set_toast(msg);
                                need_refresh = true;
                            }
                        }
                        if item.budget_fuse_tripped {
                            if let Some(ref tid) = item.task_id {
                                if btn_primary(ui, p, "扩容 +150K τ").clicked() {
                                    if let Ok(msg) = self.orch.grant_budget(tid, 150_000) {
                                        self.set_toast(msg);
                                    }
                                }
                            }
                        }
                        if btn_secondary(ui, p, "↺ 升模返工").clicked() {
                            if let Ok(msg) = self.orch.act_outbox(&item.id, "rework", &note) {
                                self.set_toast(msg);
                            }
                        }
                        if let Some(ref cid) = item.checkpoint_id {
                            if btn_tone(ui, p, "⟲ 无痕回滚", Tone::Danger).clicked() {
                                match self.orch.rollback_checkpoint(cid) {
                                    Ok(m) => {
                                        self.set_toast(m);
                                        need_refresh = true;
                                    }
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        }
                        if btn_ghost(ui, p, "忽略").clicked() {
                            let _ = self.orch.act_outbox(&item.id, "dismiss", "");
                            self.set_toast("已忽略该提醒");
                        }
                    });
                    self.outbox_notes.insert(item.id.clone(), note);
                    if need_refresh {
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
            &format!("受管后台会话池 ({})", tasks.len()),
            "并发同仓自动 Git Worktree 物理隔离 · 实时收敛曲线跟踪 · 既有测试防作弊硬锁",
            |ui| {
                if btn_primary(ui, p, "+ 派发新任务").clicked() {
                    self.show_dispatch_modal = true;
                }
            },
        );

        if tasks.is_empty() {
            if empty_state(
                ui,
                p,
                "⚙",
                "后台会话池空闲待命",
                "所有 Worker 均以 0 Token 休眠；点击下方按钮派发任务，或直接在常驻管家主线中交代多线并行目标。",
                Some("+ 派发首个后台任务"),
            ) {
                self.show_dispatch_modal = true;
            }
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for t in tasks {
                surface_card(ui, p, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let tone = match t.status {
                            TaskStatus::Done => Tone::Success,
                            TaskStatus::Stalled | TaskStatus::Failed => Tone::Danger,
                            TaskStatus::NeedsReview => Tone::Brand,
                            _ => Tone::Warning,
                        };
                        pill_badge(ui, p, t.status.as_str(), tone);
                        ui.label(RichText::new(&t.title).color(p.fg).strong().size(14.5));
                        pill_badge(ui, p, &t.routed_model, Tone::Neutral);
                        if let Some(ref wt) = t.worktree {
                            pill_badge(ui, p, &format!("Worktree: {}", wt.branch), Tone::Brand);
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} / {} τ", t.token_ledger.weighted_tau, t.token_cap_tau))
                                    .monospace()
                                    .color(p.fg_subtle)
                                    .size(11.5),
                            );
                        });
                    });
                    if !t.defect_history.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("收敛缺陷曲线 (连续 2 轮不降自动 STALL): {:?}", t.defect_history))
                                .color(p.fg_subtle)
                                .size(11.8),
                        );
                    }
                    if let Some(ref d) = t.last_diagnosis {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("三层归因: {} · {} -> {}", d.layer.label(), d.title, d.one_click_cure))
                                .color(p.danger_fg)
                                .size(12.2),
                        );
                    }
                    if !t.last_summary.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(&t.last_summary).color(p.fg_muted).size(12.5));
                    }
                });
                ui.add_space(10.0);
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
            // 3-Layer Visual Health Overview (true equal-width vertical columns)
            ui.columns(3, |cols| {
                surface_card(&mut cols[0], p, |ui| {
                    pill_badge(ui, p, "HARNESS · 空间层", Tone::Brand);
                    ui.add_space(6.0);
                    ui.label(RichText::new("工具 · 权限 · 状态 · 传感器").color(p.fg).strong().size(13.2));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• 外部密钥隔离代理\n• ACI 手术刀日志压缩 (#02)\n• 契约越界硬核验 (#01)").color(p.fg_muted).size(12.0));
                });
                surface_card(&mut cols[1], p, |ui| {
                    pill_badge(ui, p, "LOOP · 时间循环层", Tone::Success);
                    ui.add_space(6.0);
                    ui.label(RichText::new("三大诚实出口 · 收敛检测").color(p.fg).strong().size(13.2));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• 既有测试防作弊硬锁 (#10)\n• 连续 2 轮不降即 STALL (#08)\n• 并行 ALL 防震荡 (#09)").color(p.fg_muted).size(12.0));
                });
                surface_card(&mut cols[2], p, |ui| {
                    pill_badge(ui, p, "GRAPH · 结构编排层", Tone::Purple);
                    ui.add_space(6.0);
                    ui.label(RichText::new("隔离流水线 · 打破致命三角").color(p.fg).strong().size(13.2));
                    ui.add_space(4.0);
                    ui.label(RichText::new("• Triage 只读隔离外部输入\n• 持久 commandId 幂等 (#14)\n• Worktree 物理防踩踏 (#16)").color(p.fg_muted).size(12.0));
                });
            });

            ui.add_space(12.0);

            // Harness Decay Subtraction Audit
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("规则防腐减法体检 (Harness Decay Audit)").color(p.fg).strong().size(14.5));
                    pill_badge(ui, p, "防老规则拖慢新强模型", Tone::Warning);
                });
                ui.add_space(6.0);
                let decay = self.orch.run_decay_audit();
                if decay.is_empty() {
                    ui.horizontal(|ui| {
                        pill_badge(ui, p, "PASS", Tone::Success);
                        ui.label(RichText::new("体检通过：当前无过期或零命中的冗余自然语言规则。").color(p.success_fg).size(12.8));
                    });
                } else {
                    for d in decay {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, p, &format!("{}天 · 命中{}次", d.age_days, d.hit_count), Tone::Warning);
                            ui.label(RichText::new(&d.label).color(p.fg).strong());
                            ui.label(RichText::new(&d.recommendation).color(p.fg_muted).size(12.0));
                            if d.target_kind == "ledger_rule" && btn_secondary(ui, p, "精简结案").clicked() {
                                let _ = self.orch.resolve_ledger_rule(&d.target_id);
                                self.set_toast("已精简冗余旧规则");
                            }
                        });
                    }
                }
            });

            ui.add_space(12.0);

            // Lethal-Trifecta-Proof 4-Stage Security Matrix
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("4 步安全隔离矩阵（结构级打破致命三角 Lethal Trifecta）").color(p.fg).strong().size(14.5));
                ui.add_space(8.0);
                egui::Grid::new("fd_trifecta_tbl").striped(true).spacing(Vec2::new(22.0, 8.0)).show(ui, |ui| {
                    for h in ["阶段", "只读隔离", "Shell 权限", "外部通信", "接触不可信原文"] {
                        ui.label(RichText::new(h).color(p.fg_subtle).strong().size(11.8));
                    }
                    ui.end_row();
                    for st in [PipelineStage::Triage, PipelineStage::Fix, PipelineStage::Verify, PipelineStage::Review] {
                        let b = stage_permission_boundary(st);
                        ui.label(RichText::new(format!("{:?}", b.stage)).color(p.fg).strong().size(13.0));
                        pill_badge(ui, p, if b.read_only { "只读" } else { "可写" }, if b.read_only { Tone::Success } else { Tone::Warning });
                        pill_badge(ui, p, if b.allow_shell { "沙盒允许" } else { "禁止" }, if b.allow_shell { Tone::Warning } else { Tone::Success });
                        pill_badge(ui, p, if b.allow_external_comms { "允许" } else { "禁止" }, Tone::Success);
                        pill_badge(ui, p, if b.sees_raw_untrusted_input { "仅此阶段可见" } else { "物理隔离" }, if b.sees_raw_untrusted_input { Tone::Brand } else { Tone::Success });
                        ui.end_row();
                    }
                });
            });

            ui.add_space(12.0);

            // 5-Minute Readable Execution Traces
            let traces = self.orch.store.list_traces(30);
            surface_card(ui, p, |ui| {
                ui.label(RichText::new(format!("5 分钟可读执行轨迹 ({})", traces.len())).color(p.fg).strong().size(14.5));
                ui.add_space(6.0);
                if traces.is_empty() {
                    ui.label(RichText::new("暂无失败或校验轨迹；派发后台任务后每轮自动留痕。").color(p.fg_muted));
                } else {
                    for tr in traces {
                        ui.horizontal_wrapped(|ui| {
                            if tr.passed {
                                pill_badge(ui, p, "PASS", Tone::Success);
                            } else {
                                pill_badge(ui, p, &format!("FAIL #{}", tr.fail_code.unwrap_or(7)), Tone::Danger);
                            }
                            ui.label(
                                RichText::new(format!("{} #{} · {}ms · {} τ — {}", tr.task_id, tr.attempt, tr.duration_ms, tr.weighted_tau, tr.detail))
                                    .monospace()
                                    .color(p.fg_muted)
                                    .size(11.8),
                            );
                        });
                    }
                }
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
                        let resp = if active {
                            btn_primary(ui, p, prof.name)
                        } else {
                            btn_secondary(ui, p, prof.name)
                        };
                        if resp.clicked() {
                            let _ = self.orch.set_profession_id(prof.id);
                            self.set_toast(format!("已切换职业场景：{}", prof.name));
                        }
                    }
                });
                ui.add_space(10.0);
                let active = get_profession(&active_id);
                accent_card(ui, p, Tone::Brand, |ui| {
                    ui.label(RichText::new(format!("{} — {}", active.name, active.tagline)).color(p.fg).strong().size(14.5));
                    ui.add_space(6.0);
                    for c in active.hard_constraints {
                        ui.label(RichText::new(format!("• 红线约束：{}", c)).color(p.fg_muted).size(12.5));
                    }
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        for tpl in active.templates {
                            if btn_tone(ui, p, &format!("一键套用 · {}", tpl.title), Tone::Brand).clicked() {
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
                ui.label(RichText::new("自定义工作流工坊").color(p.fg).strong().size(14.5));
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("工作流名称").color(p.fg_muted).size(11.8));
                    studio_text_input(&mut cols[0], p, &mut self.wf_title, "如：PR 安全审计", false, f32::INFINITY);
                    cols[1].label(RichText::new("并行校验命令（逗号分隔）").color(p.fg_muted).size(11.8));
                    studio_text_input(&mut cols[1], p, &mut self.wf_checks, "如：cargo test, cargo clippy", false, f32::INFINITY);
                });
                ui.add_space(8.0);
                ui.label(RichText::new("提示词骨架").color(p.fg_muted).size(11.8));
                studio_multiline_input(ui, p, &mut self.wf_prompt, "描述执行步骤、关注边界与输出结构...", 2);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    studio_text_input(ui, p, &mut self.wf_criteria, "验收标准（可选）", false, (ui.available_width() - 124.0).max(200.0));
                    let ready = !self.wf_title.trim().is_empty() && !self.wf_prompt.trim().is_empty();
                    if btn_primary_kbd(ui, p, "保存工作流", None, ready).clicked() && ready {
                        let checks = self.wf_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                        let _ = self.orch.save_custom_workflow(self.wf_title.clone(), self.wf_prompt.clone(), self.wf_criteria.clone(), vec![], checks, false);
                        self.wf_title.clear();
                        self.wf_prompt.clear();
                        self.set_toast("已保存自定义工作流");
                    }
                });
                let wfs = self.orch.store.list_workflows();
                if !wfs.is_empty() {
                    ui.add_space(8.0);
                    for wf in wfs {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&wf.title).color(p.fg).strong());
                            ui.label(RichText::new(wf.prompt_skeleton.chars().take(60).collect::<String>()).color(p.fg_muted).size(12.0));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_workflow(&wf.id);
                                }
                                if btn_primary(ui, p, "启动").clicked() {
                                    self.d_title = wf.title.clone();
                                    self.d_prompt = wf.prompt_skeleton.clone();
                                    self.d_criteria = wf.acceptance_criteria.clone();
                                    self.d_checks = wf.check_commands.join(", ");
                                    self.show_dispatch_modal = true;
                                }
                            });
                        });
                    }
                }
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
                        let label = if sp.supports_two_way {
                            format!("{} · 双向", sp.label)
                        } else {
                            sp.label.to_string()
                        };
                        let resp = if self.ch_spec_idx == i {
                            btn_primary(ui, p, &label)
                        } else {
                            btn_secondary(ui, p, &label)
                        };
                        if resp.clicked() {
                            self.ch_spec_idx = i;
                            self.ch_name = sp.label.into();
                            self.ch_fields.clear();
                            self.ch_two_way = sp.supports_two_way;
                        }
                    }
                });
                ui.add_space(10.0);
                let sp = &specs[self.ch_spec_idx];
                ui.label(RichText::new(sp.hint).color(p.fg_muted).size(12.2));
                ui.add_space(6.0);
                egui::Grid::new("fd_ch_form").spacing(Vec2::new(12.0, 8.0)).show(ui, |ui| {
                    ui.label("渠道备注名");
                    ui.add(egui::TextEdit::singleline(&mut self.ch_name).desired_width(340.0));
                    ui.end_row();
                    for (key, label, is_sec) in sp.fields {
                        let val = self.ch_fields.entry((*key).to_string()).or_default();
                        ui.label(*label);
                        ui.add(egui::TextEdit::singleline(val).password(*is_sec).desired_width(340.0));
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if sp.supports_two_way {
                        ui.checkbox(&mut self.ch_two_way, "启用免公网 IP 双向远程审批（支持 /ok /rework）");
                    }
                    if btn_primary(ui, p, "保存并启用渠道").clicked() {
                        let _ = self.orch.save_notify_channel(
                            self.ch_name.clone(),
                            sp.channel_type.into(),
                            self.ch_two_way,
                            self.ch_fields.clone(),
                        );
                        self.ch_fields.clear();
                        self.set_toast(format!("已保存提醒渠道「{}」", self.ch_name));
                    }
                });
            });

            ui.add_space(12.0);
            let list = self.orch.store.list_notify_channels();
            surface_card(ui, p, |ui| {
                ui.label(RichText::new(format!("已配置渠道 ({})", list.len())).color(p.fg).strong().size(14.5));
                ui.add_space(6.0);
                if list.is_empty() {
                    ui.label(RichText::new("暂未接入外部社交渠道（原生桌面弹窗已默认开启）。").color(p.fg_muted));
                } else {
                    for ch in list {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&ch.name).color(p.fg).strong());
                            pill_badge(ui, p, &ch.channel_type, Tone::Neutral);
                            if ch.two_way_enabled {
                                pill_badge(ui, p, "双向审批", Tone::Success);
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_notify_channel(&ch.id);
                                }
                                if btn_secondary(ui, p, "发送测试").clicked() {
                                    let ch_c = ch.clone();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let r = send_channel_message(&ch_c, "通道测试", "FocusDeck Studio 纯 Rust 提醒测试成功！").await;
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(r.unwrap_or_else(|e| format!("发送失败: {}", e)));
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                    }
                }
            });
        });
    }

    fn render_providers_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        page_header(
            ui,
            p,
            "BYOK 模型提供商 · 本机 CLI 驱动 · 护栏策略",
            "双引擎热插拔：既可填 API Key 零依赖开跑，也可统管本机已装 dsh / codex / gemini / opencode",
            |_| {},
        );

        let presets = provider_presets();
        egui::ScrollArea::vertical().show(ui, |ui| {
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("1. 添加 / 更新 BYOK 模型提供商").color(p.fg).strong().size(14.5));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (i, pr) in presets.iter().enumerate() {
                        let resp = if self.prov_preset_idx == i {
                            btn_primary(ui, p, pr.name)
                        } else {
                            btn_secondary(ui, p, pr.name)
                        };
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
                    cols[0].label(RichText::new("显示名称").color(p.fg_muted).size(12.0));
                    studio_text_input(&mut cols[0], p, &mut self.prov_name, "DeepSeek / MiniMax", false, f32::INFINITY);
                    cols[1].label(RichText::new("API Key（外部密钥代理隔离存储）").color(p.fg_muted).size(12.0));
                    studio_text_input(&mut cols[1], p, &mut self.prov_api_key, "sk-...", true, f32::INFINITY);
                });
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("Base URL").color(p.fg_muted).size(12.0));
                    studio_text_input(&mut cols[0], p, &mut self.prov_base_url, "https://api.deepseek.com/v1", false, f32::INFINITY);
                    cols[1].label(RichText::new("10% 旗舰模型 / 90% 轻量模型").color(p.fg_muted).size(12.0));
                    cols[1].columns(2, |mcols| {
                        studio_text_input(&mut mcols[0], p, &mut self.prov_model, "旗舰模型 ID", false, f32::INFINITY);
                        studio_text_input(&mut mcols[1], p, &mut self.prov_fast_model, "轻量模型 ID", false, f32::INFINITY);
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.prov_is_default, "设为默认主力提供商");
                    if btn_primary(ui, p, "保存提供商配置").clicked() {
                        let kind: ProviderKind = presets[self.prov_preset_idx].kind;
                        let _ = self.orch.save_provider(
                            kind,
                            self.prov_name.clone(),
                            self.prov_base_url.clone(),
                            self.prov_api_key.clone(),
                            self.prov_model.clone(),
                            self.prov_fast_model.clone(),
                            self.prov_is_default,
                        );
                        self.prov_api_key.clear();
                        self.set_toast(format!("已保存模型提供商「{}」", self.prov_name));
                    }
                });
            });

            let provs = self.orch.store.list_providers();
            if !provs.is_empty() {
                ui.add_space(10.0);
                surface_card(ui, p, |ui| {
                    ui.label(RichText::new(format!("已配置提供商 ({})", provs.len())).strong());
                    ui.add_space(4.0);
                    for pr in provs {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&pr.name).color(p.fg).strong());
                            if pr.is_default {
                                pill_badge(ui, p, "默认主力", Tone::Brand);
                            }
                            pill_badge(ui, p, &pr.default_model, Tone::Neutral);
                            ui.label(RichText::new(pr.masked_key()).monospace().color(p.fg_subtle).size(11.5));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                    let _ = self.orch.store.delete_provider(&pr.id);
                                }
                                if btn_secondary(ui, p, "测速连通").clicked() {
                                    let pc = pr.clone();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let m = test_provider_connectivity(&pc).await.unwrap_or_else(|e| e);
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(m);
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                    }
                });
            }

            ui.add_space(12.0);
            surface_card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("2. 本机外部 CLI 驱动（T3 Code / Orca 同款多订阅统管）").color(p.fg).strong().size(14.5));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "重新探测").clicked() {
                            if let Ok(mut d) = self.orch.cli_drivers.lock() {
                                *d = discover_cli_drivers();
                            }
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
                                .corner_radius(CornerRadius::same(9))
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .inner_margin(Margin::same(10))
                                .show(&mut cols[ci], |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&d.name).color(p.fg).strong());
                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                pill_badge(
                                                    ui,
                                                    p,
                                                    if d.installed { "已就绪" } else { "未安装" },
                                                    if d.installed { Tone::Success } else { Tone::Neutral },
                                                );
                                            });
                                        });
                                        ui.add_space(3.0);
                                        ui.label(RichText::new(&d.tagline).color(p.fg_muted).size(11.8));
                                    });
                                });
                        }
                    });
                    ui.add_space(8.0);
                }
            });

            ui.add_space(12.0);
            let mut g = self.orch.store.get_guardrails();
            let mut changed = false;
            surface_card(ui, p, |ui| {
                ui.label(RichText::new("3. 核心护栏与金矿开关").color(p.fg).strong().size(14.5));
                ui.add_space(6.0);
                changed |= studio_toggle_row(
                    ui,
                    p,
                    "金矿 #1 · 既有测试防作弊硬锁",
                    "禁止修改 Git HEAD 已存在的老测试来骗取绿灯（反 Reward Hacking #10）",
                    &mut g.protect_existing_tests,
                );
                hairline_divider(ui, p);
                changed |= studio_toggle_row(
                    ui,
                    p,
                    "金矿 #1 · 契约越界机检",
                    "独立 Verifier 校验 Diff 范围，自动拦截修改任务契约之外的文件 (#01)",
                    &mut g.enforce_contract_files,
                );
                hairline_divider(ui, p);
                changed |= studio_toggle_row(
                    ui,
                    p,
                    "高危操作硬拦截",
                    "物理阻止 rm -rf / force push / publish 与凭据文件直读，必须 L2 人工拍板",
                    &mut g.enforce_high_stakes,
                );
                hairline_divider(ui, p);
                changed |= studio_toggle_row(
                    ui,
                    p,
                    "并发同仓自动 Git Worktree 物理隔离",
                    "多后台任务修改同仓库时自动切分隔离工作树，防止 #16 并发踩踏",
                    &mut g.auto_worktree_on_overlap,
                );
                hairline_divider(ui, p);
                changed |= studio_toggle_row(
                    ui,
                    p,
                    "L2 拍板卡原生 OS 桌面通知",
                    "有通过验真的交付、高危红线或停滞诊断时弹出系统级桌面提醒",
                    &mut g.desktop_popup_enabled,
                );
            });
            if changed {
                let _ = self.orch.store.save_guardrails(&g);
                self.set_toast("已保存护栏策略");
            }
        });
    }

    fn render_right_drawer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        match self.drawer_tab {
            DrawerTab::Diff => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Git Diff ({})", self.diff_cache.2.len())).color(p.fg).strong());
                    if !self.diff_cache.1.is_empty() {
                        pill_badge(ui, p, &self.diff_cache.1, Tone::Brand);
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "刷新").clicked() {
                            self.refresh_workspace_views();
                        }
                    });
                });
                ui.label(RichText::new("点击任意变动行可写 Orca 式行级批注直发 Agent 精修").color(p.fg_subtle).size(11.2));
                ui.add_space(6.0);

                if let Some((f_path, l_txt)) = self.annotate_target.clone() {
                    tinted_card(ui, p, Tone::Brand, |ui| {
                        ui.label(RichText::new(format!("行级批注 · {}", f_path)).strong().size(12.2));
                        ui.label(RichText::new(&l_txt).monospace().color(p.fg_muted).size(11.0));
                        ui.add(egui::TextEdit::singleline(&mut self.annotate_note).hint_text("输入精修意见...").desired_width(f32::INFINITY));
                        ui.horizontal(|ui| {
                            if btn_primary(ui, p, "发送给 Agent").clicked() && !self.annotate_note.trim().is_empty() {
                                let note = std::mem::take(&mut self.annotate_note);
                                let orch = Arc::clone(&self.orch);
                                let c = ctx.clone();
                                self.rt.spawn(async move {
                                    let _ = orch.send_diff_line_annotation(&f_path, &l_txt, &note).await;
                                    c.request_repaint();
                                });
                                self.annotate_target = None;
                                self.tab = MainTab::Chat;
                                self.set_toast("已将 Diff 行级批注发送给 Agent！");
                            }
                            if btn_ghost(ui, p, "取消").clicked() {
                                self.annotate_target = None;
                            }
                        });
                    });
                    ui.add_space(6.0);
                }

                egui::ScrollArea::vertical().id_salt("fd_diff_scroll").show(ui, |ui| {
                    if !self.diff_cache.0 {
                        surface_card(ui, p, |ui| {
                            ui.label(RichText::new("当前工作区未初始化 Git 仓库。").color(p.fg_muted));
                        });
                    } else if self.diff_cache.2.is_empty() {
                        surface_card(ui, p, |ui| {
                            ui.label(RichText::new("工作区干净，暂无未提交改动。").color(p.success_fg));
                        });
                    } else {
                        let files = self.diff_cache.2.clone();
                        for f in files {
                            surface_card(ui, p, |ui| {
                                ui.allocate_ui(Vec2::new(ui.available_width(), 28.0), |ui| {
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_tone(ui, p, "撤销", Tone::Danger).clicked() {
                                            match revert_single_file(&self.orch.workspace_dir(), &f.path) {
                                                Ok(m) => {
                                                    self.set_toast(m);
                                                    self.refresh_workspace_views();
                                                }
                                                Err(e) => self.set_toast(e),
                                            }
                                        }
                                        pill_badge(ui, p, &format!("-{}", f.deletions), Tone::Danger);
                                        pill_badge(ui, p, &format!("+{}", f.additions), Tone::Success);
                                        ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&f.path).monospace().color(p.fg).strong().size(11.8),
                                                )
                                                .truncate(),
                                            )
                                            .on_hover_text(&f.path);
                                        });
                                    });
                                });
                                ui.add_space(6.0);
                                Frame::NONE
                                    .fill(p.input_bg)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, p.divider))
                                    .inner_margin(Margin::symmetric(4, 6))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        for dl in f.lines.iter().take(70) {
                                            let (row_bg, txt_col, bar_col) = match dl.kind {
                                                '+' => (p.diff_add_bg, p.diff_add_fg, Some(p.success)),
                                                '-' => (p.diff_del_bg, p.diff_del_fg, Some(p.danger)),
                                                '@' => (p.diff_hunk_bg, p.diff_hunk_fg, Some(p.brand)),
                                                _ => (Color32::TRANSPARENT, p.fg_muted, None),
                                            };
                                            let frame_out = Frame::NONE
                                                .fill(row_bg)
                                                .inner_margin(Margin { left: 8, right: 4, top: 1, bottom: 1 })
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&dl.text).monospace().size(11.0).color(txt_col),
                                                        )
                                                        .sense(Sense::click()),
                                                    )
                                                });
                                            if let Some(bc) = bar_col {
                                                let r = frame_out.response.rect;
                                                let strip = egui::Rect::from_min_size(r.min, Vec2::new(2.0, r.height()));
                                                ui.painter().rect_filled(strip, CornerRadius::ZERO, bc);
                                            }
                                            if frame_out.inner.on_hover_text("点击写行级批注直发 Agent").clicked() {
                                                self.annotate_target = Some((f.path.clone(), dl.text.clone()));
                                            }
                                        }
                                    });
                            });
                            ui.add_space(8.0);
                        }
                    }
                });
            }
            DrawerTab::FilesAndCkpt => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("/{}", self.rel_dir)).monospace().strong().size(12.0));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "刷新").clicked() {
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
                egui::ScrollArea::vertical().id_salt("fd_files_scroll").show(ui, |ui| {
                    surface_card(ui, p, |ui| {
                        let entries = self.file_entries.clone();
                        for e in entries {
                            let icon = if e.is_dir { NavIcon::Folder } else { NavIcon::File };
                            let badge = e.git_status.as_deref().map(|s| (s, Tone::Warning));
                            if nav_rail_item(ui, p, icon, &e.name, badge, false) {
                                if e.is_dir {
                                    self.rel_dir = e.rel_path.clone();
                                    self.refresh_workspace_views();
                                } else if let Ok(txt) = fs::read_to_string(self.orch.workspace_dir().join(&e.rel_path)) {
                                    self.preview_file = Some((e.rel_path.clone(), txt.chars().take(10_000).collect()));
                                }
                            }
                        }
                    });

                    if let Some((path, content)) = self.preview_file.clone() {
                        ui.add_space(8.0);
                        surface_card(ui, p, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&path).monospace().strong().size(12.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "关闭").clicked() {
                                        self.preview_file = None;
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            Frame::NONE.fill(p.input_bg).corner_radius(CornerRadius::same(7)).inner_margin(Margin::same(8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(content).monospace().color(p.fg_muted).size(11.0));
                            });
                        });
                    }

                    ui.add_space(10.0);
                    let ckpts = self.orch.store.list_checkpoints(None);
                    surface_card(ui, p, |ui| {
                        ui.label(RichText::new(format!("Hidden Git Ref 隐式快照 ({})", ckpts.len())).strong().size(13.0));
                        ui.label(RichText::new("每轮自动保存，绝不污染 git log 分支历史").color(p.fg_subtle).size(11.0));
                        ui.add_space(4.0);
                        if ckpts.is_empty() {
                            ui.label(RichText::new("暂无检查点").color(p.fg_muted).size(12.0));
                        }
                        for c in ckpts {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("t{} · {}", c.turn, &c.commit_hash[..c.commit_hash.len().min(7)])).monospace().size(11.5));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_tone(ui, p, "无痕恢复", Tone::Danger).clicked() {
                                        match self.orch.rollback_checkpoint(&c.id) {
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
                });
            }
            DrawerTab::Terminal => {
                ui.label(RichText::new("沙盒终端 · 密钥隔离代理 · 100% 原始流").color(p.fg_subtle).size(11.5));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.term_cmd).desired_width((ui.available_width() - 68.0).max(150.0)));
                    if btn_primary(ui, p, "运行").clicked() && !self.term_cmd.trim().is_empty() {
                        let cmd = self.term_cmd.clone();
                        let _ = self.orch.run_terminal(&cmd);
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for preset in ["git status", "git log -n 5 --oneline", "cargo test"] {
                        if btn_secondary(ui, p, preset).clicked() {
                            self.term_cmd = preset.into();
                            let _ = self.orch.run_terminal(preset);
                        }
                    }
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("fd_term_scroll").show(ui, |ui| {
                    let hist = self.orch.terminal_history.lock().map(|h| h.clone()).unwrap_or_default();
                    for (cmd, out, code) in hist {
                        surface_card(ui, p, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("$ {}", cmd)).monospace().strong().size(11.8));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    pill_badge(ui, p, &format!("exit {}", code), if code == 0 { Tone::Success } else { Tone::Danger });
                                });
                            });
                            ui.add_space(4.0);
                            Frame::NONE.fill(p.input_bg).corner_radius(CornerRadius::same(7)).inner_margin(Margin::same(8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(out.chars().take(6000).collect::<String>()).monospace().color(p.fg_muted).size(11.0));
                            });
                        });
                        ui.add_space(6.0);
                    }
                });
            }
            DrawerTab::Memory => {
                egui::ScrollArea::vertical().id_salt("fd_mem_scroll").show(ui, |ui| {
                    surface_card(ui, p, |ui| {
                        ui.label(RichText::new("SQLite FTS5 跨月原文回查").color(p.fg).strong().size(13.0));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.recall_query).hint_text("搜索历史关键词...").desired_width((ui.available_width() - 68.0).max(140.0)));
                            if btn_primary(ui, p, "检索").clicked() {
                                self.recall_hits = self.orch.store.search_recall(&self.recall_query, None, 2);
                            }
                        });
                        for h in &self.recall_hits {
                            ui.add_space(4.0);
                            Frame::NONE.fill(p.input_bg).corner_radius(CornerRadius::same(6)).inner_margin(Margin::same(6)).show(ui, |ui| {
                                ui.label(RichText::new(format!("[Turn #{}] {}", h.turn, h.snippet)).monospace().color(p.fg_muted).size(11.0));
                            });
                        }
                    });

                    ui.add_space(10.0);
                    surface_card(ui, p, |ui| {
                        ui.label(RichText::new("70/30 工作状态账本").color(p.fg).strong().size(13.0));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("fd_led_kind")
                                .width(92.0)
                                .selected_text(if self.new_ledger_kind == "constraint" { "约束 70%" } else { "待决 30%" })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.new_ledger_kind, "constraint".into(), "约束 70%");
                                    ui.selectable_value(&mut self.new_ledger_kind, "question".into(), "待决 30%");
                                });
                            ui.add(egui::TextEdit::singleline(&mut self.new_ledger_text).hint_text("写一条硬规则...").desired_width((ui.available_width() - 56.0).max(100.0)));
                            if btn_primary(ui, p, "+").clicked() && !self.new_ledger_text.trim().is_empty() {
                                let _ = self.orch.add_ledger_rule(&self.new_ledger_kind, &self.new_ledger_text);
                                self.new_ledger_text.clear();
                            }
                        });
                        for e in self.orch.store.list_ledger(true) {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                pill_badge(
                                    ui,
                                    p,
                                    if e.kind == "constraint" { "约束" } else { "待决" },
                                    if e.kind == "constraint" { Tone::Brand } else { Tone::Warning },
                                );
                                ui.label(RichText::new(&e.content).size(12.2));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "结案").clicked() {
                                        let _ = self.orch.resolve_ledger_rule(&e.id);
                                    }
                                });
                            });
                        }
                    });

                    ui.add_space(10.0);
                    surface_card(ui, p, |ui| {
                        ui.label(RichText::new("Dead-End 负样本墓碑").color(p.fg).strong().size(13.0));
                        ui.add_space(4.0);
                        ui.add(egui::TextEdit::singleline(&mut self.new_de_problem).hint_text("问题场景").desired_width(f32::INFINITY));
                        ui.add(egui::TextEdit::singleline(&mut self.new_de_approach).hint_text("已证伪失败路线").desired_width(f32::INFINITY));
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.new_de_reason).hint_text("失败原因").desired_width((ui.available_width() - 64.0).max(120.0)));
                            if btn_primary(ui, p, "立碑").clicked() && !self.new_de_problem.trim().is_empty() && !self.new_de_approach.trim().is_empty() {
                                let _ = self.orch.add_dead_end(&self.new_de_problem, &self.new_de_approach, &self.new_de_reason);
                                self.new_de_problem.clear();
                                self.new_de_approach.clear();
                                self.new_de_reason.clear();
                            }
                        });
                        for de in self.orch.store.list_dead_ends() {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("• {} — 避开「{}」", de.problem, de.attempted_approach)).color(p.fg_muted).size(12.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_ghost(ui, p, "删").clicked() {
                                        let _ = self.orch.store.delete_dead_end(&de.id);
                                    }
                                });
                            });
                        }
                    });
                });
            }
        }
    }

    fn render_dispatch_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::Window::new("+ 派发后台隔离 Worker 任务")
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new("任务标题").color(p.fg_muted).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.d_title).desired_width(f32::INFINITY).hint_text("20 字以内简短目标"));
                ui.add_space(4.0);
                ui.label(RichText::new("无损任务说明（自动注入职业红线 + 70/30 账本 + Dead-End 墓碑）").color(p.fg_muted).size(12.0));
                ui.add(egui::TextEdit::multiline(&mut self.d_prompt).desired_rows(4).desired_width(f32::INFINITY));
                ui.add_space(4.0);
                ui.label(RichText::new("验收标准（独立只读 Verifier 核查依据）").color(p.fg_muted).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.d_criteria).desired_width(f32::INFINITY));
                ui.add_space(4.0);
                ui.label(RichText::new("契约允许修改文件（逗号分隔，防 #01 越界修改）").color(p.fg_muted).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.d_files).desired_width(f32::INFINITY));
                ui.add_space(4.0);
                ui.label(RichText::new("并行 ALL 校验命令（逗号分隔，如 cargo test, cargo clippy）").color(p.fg_muted).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.d_checks).desired_width(f32::INFINITY));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.d_flagship, "强制旗舰模型");
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let ready = !self.d_title.trim().is_empty() && !self.d_prompt.trim().is_empty();
                        if ui.add_enabled(ready, egui::Button::new(RichText::new("立即派发").color(Color32::WHITE).strong()).fill(p.brand).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(92.0, 30.0))).clicked() {
                            let files: Vec<String> = self.d_files.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let checks: Vec<String> = self.d_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let cli = if self.selected_cli.is_empty() { None } else { Some(self.selected_cli.clone()) };
                            let _guard = self.rt.enter();
                            match self.orch.dispatch_task(&self.d_title, &self.d_prompt, &self.d_criteria, files, checks, self.d_flagship, cli, None) {
                                Ok(t) => {
                                    self.set_toast(format!("已派发后台隔离 Worker「{}」(#{})", t.title, t.id));
                                    self.d_title.clear();
                                    self.d_prompt.clear();
                                    self.show_dispatch_modal = false;
                                    self.tab = MainTab::Workers;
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
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1400.0, 880.0])
        .with_min_inner_size([1040.0, 680.0])
        .with_title("FocusDeck Studio — 100% Pure Rust 原生专注工作台");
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
