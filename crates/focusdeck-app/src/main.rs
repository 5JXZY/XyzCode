//! FocusDeck Studio — 100% Pure Rust Native GPU Desktop Workbench (`eframe` / `egui`).
//! Zero Electron · Zero Node · Zero JS/TS/HTML/CSS · Single Native Binary (~12MB, ~25MB RAM).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use focusdeck_core::agent::{discover_cli_drivers, test_provider_connectivity};
use focusdeck_core::git::{
    get_workspace_diff, list_workspace_entries, revert_single_file, FileDiff, WorkspaceEntry,
};
use focusdeck_core::goldmines::{stage_permission_boundary, PipelineStage};
use focusdeck_core::notify::{all_channel_specs, send_channel_message, send_desktop_popup};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::professions::{all_professions, get_profession};
use focusdeck_core::types::{
    provider_presets, InteractionMode, ProviderKind, TaskStatus, VerbatimRecallHit,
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
    dark_mode: bool,
    tab: MainTab,
    drawer_open: bool,
    drawer_tab: DrawerTab,
    toast: Arc<Mutex<Option<String>>>,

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

    // Right drawer cached state
    diff_cache: (bool, String, Vec<FileDiff>),
    rel_dir: String,
    file_entries: Vec<WorkspaceEntry>,
    preview_file: Option<(String, String)>,
    // Orca-style diff line annotation
    annotate_target: Option<(String, String)>, // (file_path, line_text)
    annotate_note: String,
    // Terminal
    term_cmd: String,
    // Memory / FTS5 / Ledger / Dead-End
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
}

impl FocusDeckApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_system_cjk_fonts(&cc.egui_ctx);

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

        let app = Self {
            rt,
            orch,
            dark_mode: true,
            tab: MainTab::Chat,
            drawer_open: true,
            drawer_tab: DrawerTab::Diff,
            toast: Arc::new(Mutex::new(None)),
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
        };
        app.apply_theme(&cc.egui_ctx);
        app
    }

    fn set_toast(&self, msg: impl Into<String>) {
        if let Ok(mut t) = self.toast.lock() {
            *t = Some(msg.into());
        }
    }

    fn refresh_workspace_views(&mut self) {
        let cwd = self.orch.workspace_dir();
        self.diff_cache = get_workspace_diff(&cwd);
        self.file_entries = list_workspace_entries(&cwd, &self.rel_dir);
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark_mode {
            let mut v = egui::Visuals::dark();
            v.panel_fill = egui::Color32::from_rgb(12, 14, 18);
            v.window_fill = egui::Color32::from_rgb(22, 26, 35);
            v.extreme_bg_color = egui::Color32::from_rgb(16, 19, 26);
            v.selection.bg_fill = egui::Color32::from_rgb(37, 99, 235);
            v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(20, 24, 33);
            v.widgets.inactive.bg_fill = egui::Color32::from_rgb(26, 31, 43);
            v.widgets.hovered.bg_fill = egui::Color32::from_rgb(34, 41, 56);
            v
        } else {
            let mut v = egui::Visuals::light();
            v.panel_fill = egui::Color32::from_rgb(245, 246, 248);
            v.window_fill = egui::Color32::from_rgb(255, 255, 255);
            v.selection.bg_fill = egui::Color32::from_rgb(37, 99, 235);
            v
        };
        visuals.window_corner_radius = egui::CornerRadius::same(10);
        ctx.set_visuals(visuals);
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
            match orch.send_chat(&prompt, cli.as_deref(), None).await {
                Ok(_) => {}
                Err(e) => {
                    if let Ok(mut t) = toast.lock() {
                        *t = Some(format!("发送失败: {}", e));
                    }
                }
            }
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for FocusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let is_busy = self.orch.coordinator_busy.load(Ordering::SeqCst);
        let tasks = self.orch.store.list_tasks();
        let active_workers = tasks.iter().filter(|t| t.status.is_active()).count();
        let unread_l2 = self.orch.store.list_outbox(true);

        if is_busy || active_workers > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        // 1. LEFT SIDEBAR
        egui::SidePanel::left("fd_left_sidebar")
            .resizable(false)
            .exact_width(246.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("FocusDeck Studio").strong().size(16.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(if self.dark_mode { "浅色" } else { "深色" }).clicked() {
                            self.dark_mode = !self.dark_mode;
                            self.apply_theme(ctx);
                        }
                    });
                });
                let (dot_color, status_txt) = if !is_busy && active_workers == 0 {
                    (egui::Color32::from_rgb(34, 197, 94), "● 休眠待命 · 0 Token")
                } else {
                    (egui::Color32::from_rgb(245, 158, 11), "● 后台推进中")
                };
                ui.label(egui::RichText::new(format!("{} · Pure Rust", status_txt)).color(dot_color).size(11.5));
                ui.separator();

                let nav_items = [
                    (MainTab::Chat, "常驻管家主线".to_string()),
                    (MainTab::Cockpit, format!("专注拍板台 (L2: {})", unread_l2.len())),
                    (MainTab::Workers, format!("受管会话池 ({}/{})", active_workers, tasks.len())),
                    (MainTab::Goldmines, "7 大金矿 & 故障体检".to_string()),
                    (MainTab::Workflows, "14 职业包 & 工作流".to_string()),
                    (MainTab::Notify, format!("14 渠道提醒 ({})", self.orch.store.list_notify_channels().len())),
                    (MainTab::Providers, format!("模型 & CLI & 护栏 ({})", self.orch.store.list_providers().len())),
                ];
                for (t, label) in nav_items {
                    let selected = self.tab == t;
                    if ui.selectable_label(selected, egui::RichText::new(label).size(13.5)).clicked() {
                        self.tab = t;
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("当前工作区").weak().size(11.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("浏览选择").clicked() {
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
                let ws_str = self.orch.workspace_dir().to_string_lossy().to_string();
                ui.label(egui::RichText::new(&ws_str).monospace().size(11.0).weak())
                    .on_hover_text(&ws_str);

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let roi = self.orch.compute_roi();
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("MITNC-1.0 · 100% Pure Rust v1.1.0").weak().size(11.0));
                    ui.label(
                        egui::RichText::new(format!(
                            "一次通过 {}% · ACI 省 {} 字",
                            roi.first_pass_rate_pct, roi.aci_chars_saved
                        ))
                        .color(egui::Color32::from_rgb(134, 239, 172))
                        .size(11.5),
                    );
                    ui.separator();
                });
            });

        // 2. RIGHT COLLAPSIBLE ENGINEERING DRAWER
        if self.drawer_open {
            egui::SidePanel::right("fd_right_drawer")
                .resizable(true)
                .default_width(370.0)
                .min_width(290.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.drawer_tab, DrawerTab::Diff, "Diff 批注");
                        ui.selectable_value(&mut self.drawer_tab, DrawerTab::FilesAndCkpt, "文件/快照");
                        ui.selectable_value(&mut self.drawer_tab, DrawerTab::Terminal, "沙盒终端");
                        ui.selectable_value(&mut self.drawer_tab, DrawerTab::Memory, "记忆/墓碑");
                    });
                    ui.separator();
                    self.render_right_drawer(ui, ctx);
                });
        }

        // 3. TOP BAR
        egui::TopBottomPanel::top("fd_topbar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mode = self.orch.mode();
                if ui
                    .selectable_label(mode == InteractionMode::Steward, "常驻管家 (K>=3 并发)")
                    .clicked()
                {
                    let _ = self.orch.set_mode(InteractionMode::Steward);
                    self.set_toast("已切换为「常驻管家模式 (K>=3 并发拆单)」");
                }
                if ui
                    .selectable_label(mode == InteractionMode::Direct, "单线直聊 (K=1 零税)")
                    .clicked()
                {
                    let _ = self.orch.set_mode(InteractionMode::Direct);
                    self.set_toast("已切换为「单线直聊模式 (K=1 零协调税)」");
                }
                ui.separator();
                let prof = get_profession(&self.orch.profession_id());
                if ui.button(format!("职业: {}", prof.name)).clicked() {
                    self.tab = MainTab::Workflows;
                }
                if ui.button("0.6E 软压").clicked() {
                    let n = self.orch.store.soft_compact(COORDINATOR_SESSION_ID, 10);
                    self.set_toast(format!("0.6E 后台软压完成：折叠 {} 条早期消息（FTS5 原文永久保留）", n));
                }
                if ui.button("零 Token 日报").clicked() {
                    self.digest_modal = Some(self.orch.generate_zero_token_digest());
                }
                if ui
                    .button(egui::RichText::new("+ 派发后台任务").strong().color(egui::Color32::from_rgb(147, 197, 253)))
                    .clicked()
                {
                    self.show_dispatch_modal = true;
                }
                if ui
                    .button(if self.drawer_open { "收起右栏 >" } else { "< 展开右栏" })
                    .clicked()
                {
                    self.drawer_open = !self.drawer_open;
                }
            });
            ui.add_space(4.0);
        });

        // 4. CENTER MAIN STAGE
        egui::CentralPanel::default().show(ctx, |ui| {
            // Optional Toast banner
            let toast_txt = self.toast.lock().ok().and_then(|t| t.clone());
            if let Some(msg) = toast_txt {
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(30, 58, 138))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&msg).color(egui::Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("关闭").clicked() {
                                    if let Ok(mut t) = self.toast.lock() {
                                        *t = None;
                                    }
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }

            match self.tab {
                MainTab::Chat => self.render_chat_view(ui, ctx, is_busy),
                MainTab::Cockpit => self.render_cockpit_view(ui, &unread_l2),
                MainTab::Workers => self.render_workers_view(ui, &tasks),
                MainTab::Goldmines => self.render_goldmines_view(ui),
                MainTab::Workflows => self.render_workflows_view(ui),
                MainTab::Notify => self.render_notify_view(ui, ctx),
                MainTab::Providers => self.render_providers_view(ui, ctx),
            }
        });

        // Dispatch Modal Window
        if self.show_dispatch_modal {
            egui::Window::new("+ 派发后台隔离 Worker 任务")
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ctx, |ui| {
                    ui.label("任务标题:");
                    ui.text_edit_singleline(&mut self.d_title);
                    ui.label("任务要求（自动注入职业红线 + 70/30 账本 + Dead-End 避坑墓碑）:");
                    ui.add(egui::TextEdit::multiline(&mut self.d_prompt).desired_rows(4).desired_width(f32::INFINITY));
                    ui.label("验收标准（独立只读 Verifier 核查依据）:");
                    ui.text_edit_singleline(&mut self.d_criteria);
                    ui.label("契约允许修改文件（逗号分隔，防 #01 越界修改）:");
                    ui.text_edit_singleline(&mut self.d_files);
                    ui.label("并行 ALL 校验命令（逗号分隔，如 cargo test, cargo clippy，防 #09 震荡）:");
                    ui.text_edit_singleline(&mut self.d_checks);
                    ui.checkbox(&mut self.d_flagship, "强制旗舰模型");
                    ui.horizontal(|ui| {
                        if ui.button("取消").clicked() {
                            self.show_dispatch_modal = false;
                        }
                        if ui.button("立即派发").clicked() && !self.d_title.trim().is_empty() && !self.d_prompt.trim().is_empty() {
                            let files: Vec<String> = self.d_files.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let checks: Vec<String> = self.d_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                            let cli = if self.selected_cli.is_empty() { None } else { Some(self.selected_cli.clone()) };
                            let _guard = self.rt.enter();
                            match self.orch.dispatch_task(
                                &self.d_title,
                                &self.d_prompt,
                                &self.d_criteria,
                                files,
                                checks,
                                self.d_flagship,
                                cli,
                                None,
                            ) {
                                Ok(t) => {
                                    self.set_toast(format!("已派发后台任务「{}」(#{})", t.title, t.id));
                                    self.d_title.clear();
                                    self.d_prompt.clear();
                                    self.show_dispatch_modal = false;
                                    self.tab = MainTab::Workers;
                                }
                                Err(e) => self.set_toast(format!("派单失败: {}", e)),
                            }
                        }
                    });
                });
        }

        // Digest Modal
        if let Some(md) = self.digest_modal.clone() {
            egui::Window::new("零 Token 工作日报")
                .collapsible(false)
                .default_width(560.0)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut md.clone()).desired_width(f32::INFINITY));
                    });
                    ui.horizontal(|ui| {
                        if ui.button("复制全文").clicked() {
                            ctx.copy_text(md.clone());
                            self.set_toast("已复制日报 Markdown 到剪贴板");
                        }
                        if ui.button("关闭").clicked() {
                            self.digest_modal = None;
                        }
                    });
                });
        }
    }
}

impl FocusDeckApp {
    fn render_chat_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, is_busy: bool) {
        let msgs = self.orch.store.list_messages(COORDINATOR_SESSION_ID, false, 120);
        let avail_h = (ui.available_height() - 125.0).max(180.0);

        egui::ScrollArea::vertical()
            .max_height(avail_h)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for m in &msgs {
                    let bg = if m.role == "user" {
                        if self.dark_mode { egui::Color32::from_rgb(24, 38, 66) } else { egui::Color32::from_rgb(232, 240, 254) }
                    } else {
                        ui.visuals().widgets.noninteractive.bg_fill
                    };
                    egui::Frame::group(ui.style()).fill(bg).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let who = if m.role == "user" {
                                "你".to_string()
                            } else {
                                m.model_label.clone().unwrap_or_else(|| "常驻管家".into())
                            };
                            ui.label(egui::RichText::new(format!("{} · Turn #{}", who, m.turn)).strong().size(12.0));
                            if m.compacted {
                                ui.label(egui::RichText::new("[已软压归档 · FTS5 可回查]").weak().size(11.0));
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(&m.content);
                        if !m.tool_calls.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for tc in &m.tool_calls {
                                    let saved = tc.raw_output_chars.saturating_sub(tc.compressed_chars);
                                    let chip = if saved > 0 {
                                        format!("[{}] {} (ACI 省 {} 字)", tc.status, tc.name, saved)
                                    } else {
                                        format!("[{}] {} ({})", tc.status, tc.name, tc.result_summary)
                                    };
                                    ui.label(egui::RichText::new(chip).monospace().weak().size(11.0));
                                }
                            });
                        }
                    });
                    ui.add_space(6.0);
                }

                if is_busy {
                    let preview = self.orch.streaming_preview.lock().map(|s| s.clone()).unwrap_or_default();
                    let beat = self.orch.live_heartbeat.lock().map(|s| s.clone()).unwrap_or_default();
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(format!("执行中... {}", beat)).strong().color(egui::Color32::from_rgb(252, 211, 77)));
                        if !preview.is_empty() {
                            ui.label(&preview);
                        }
                    });
                }
            });

        ui.separator();
        ui.add(
            egui::TextEdit::multiline(&mut self.chat_input)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("永久连续主线（无新建对话按钮）：交代目标、多线拆单或直聊改代码..."),
        );
        ui.horizontal(|ui| {
            let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
            egui::ComboBox::from_id_salt("cli_engine_pick")
                .selected_text(if self.selected_cli.is_empty() {
                    "引擎: 内置纯 Rust BYOK".to_string()
                } else {
                    format!("外部 CLI: {}", self.selected_cli)
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.selected_cli, String::new(), "内置纯 Rust BYOK（默认）");
                    for d in drivers.iter().filter(|d| d.installed) {
                        ui.selectable_value(&mut self.selected_cli, d.id.clone(), format!("CLI: {}", d.name));
                    }
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let can_send = !is_busy && !self.chat_input.trim().is_empty();
                if ui.add_enabled(can_send, egui::Button::new("发送消息")).clicked() {
                    let text = std::mem::take(&mut self.chat_input);
                    self.send_chat_async(text, ctx);
                }
            });
        });
    }

    fn render_cockpit_view(&mut self, ui: &mut egui::Ui, unread_l2: &[focusdeck_core::types::OutboxItem]) {
        let roi = self.orch.compute_roi();
        ui.heading("专注拍板台 (L2 金字塔门禁)");
        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, "待你拍板 (L2)", &unread_l2.len().to_string(), "每卡 <=450 字");
            kpi_card(ui, "一次通过率", &format!("{}%", roi.first_pass_rate_pct), &format!("已验收 {} 项", roi.accepted_tasks));
            kpi_card(ui, "单次成功真实成本", &format!("{} τ", roi.avg_tau_per_accepted), &format!("浪费占比 {}%", roi.waste_ratio_pct));
            kpi_card(ui, "ACI 压缩省量", &format!("{} 字", roi.aci_chars_saved), &format!("墓碑避坑 {} 次", roi.dead_end_prune_hits));
        });
        ui.add_space(8.0);

        if unread_l2.is_empty() {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.heading("当前零打扰，专注当下");
                    ui.label("后台 Worker 正在隔离推进；只有通过验真的交付、16 故障归因停滞、高危红线或 L5 自进化提案才会浮现到这里。");
                });
                ui.add_space(18.0);
            });
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in unread_l2 {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&item.title).strong().size(14.5));
                        if let Some(ref d) = item.diagnosis {
                            ui.label(
                                egui::RichText::new(format!("[{} · {}]", d.layer.label(), d.title))
                                    .color(egui::Color32::from_rgb(252, 165, 165))
                                    .size(12.0),
                            );
                        }
                    });
                    ui.label(&item.summary);
                    let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                    let mut need_refresh = false;
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut note).hint_text("可选：放行备注或返工修正意见...").desired_width(260.0));
                        let _guard = self.rt.enter();
                        if ui.button("拍板放行").clicked() {
                            if let Ok(msg) = self.orch.act_outbox(&item.id, "approve", &note) {
                                self.set_toast(msg);
                                need_refresh = true;
                            }
                        }
                        if item.budget_fuse_tripped {
                            if let Some(ref tid) = item.task_id {
                                if ui.button("扩容 +150K τ").clicked() {
                                    if let Ok(msg) = self.orch.grant_budget(tid, 150_000) {
                                        self.set_toast(msg);
                                    }
                                }
                            }
                        }
                        if ui.button("升模返工").clicked() {
                            if let Ok(msg) = self.orch.act_outbox(&item.id, "rework", &note) {
                                self.set_toast(msg);
                            }
                        }
                        if let Some(ref cid) = item.checkpoint_id {
                            if ui.button("无痕回滚").clicked() {
                                match self.orch.rollback_checkpoint(cid) {
                                    Ok(m) => {
                                        self.set_toast(m);
                                        need_refresh = true;
                                    }
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        }
                        if ui.button("忽略").clicked() {
                            let _ = self.orch.act_outbox(&item.id, "dismiss", "");
                            self.set_toast("已忽略该提醒");
                        }
                    });
                    self.outbox_notes.insert(item.id.clone(), note);
                    if need_refresh {
                        self.refresh_workspace_views();
                    }
                });
                ui.add_space(6.0);
            }
        });
    }

    fn render_workers_view(&mut self, ui: &mut egui::Ui, tasks: &[focusdeck_core::types::Task]) {
        ui.horizontal(|ui| {
            ui.heading(format!("受管后台会话池 ({})", tasks.len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("+ 派发新任务").clicked() {
                    self.show_dispatch_modal = true;
                }
            });
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if tasks.is_empty() {
                ui.label("暂无后台任务。点击右上角「+ 派发新任务」体验 Worktree 隔离、防作弊测试锁与 16 故障归因。");
            }
            for t in tasks {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let status_color = match t.status {
                            TaskStatus::Done => egui::Color32::from_rgb(134, 239, 172),
                            TaskStatus::Stalled | TaskStatus::Failed => egui::Color32::from_rgb(252, 165, 165),
                            _ => egui::Color32::from_rgb(252, 211, 77),
                        };
                        ui.label(egui::RichText::new(format!("[{}]", t.status.as_str())).color(status_color).strong());
                        ui.label(egui::RichText::new(&t.title).strong());
                        ui.label(egui::RichText::new(&t.routed_model).weak().size(11.5));
                        ui.label(egui::RichText::new(format!("{} τ · 缺陷曲线 {:?}", t.token_ledger.weighted_tau, t.defect_history)).weak().size(11.5));
                    });
                    if let Some(ref wt) = t.worktree {
                        ui.label(egui::RichText::new(format!("隔离 Worktree 分支: {}", wt.branch)).color(egui::Color32::from_rgb(147, 197, 253)).size(11.5));
                    }
                    if let Some(ref d) = t.last_diagnosis {
                        ui.label(egui::RichText::new(format!("三层诊断: {} -> {} ({})", d.layer.label(), d.title, d.one_click_cure)).color(egui::Color32::from_rgb(252, 165, 165)).size(12.0));
                    }
                    if !t.last_summary.is_empty() {
                        ui.label(egui::RichText::new(&t.last_summary).weak().size(12.0));
                    }
                });
                ui.add_space(6.0);
            }
        });
    }

    fn render_goldmines_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("7 大逆向金矿 · 故障诊断器 & 规则防腐体检 & L5 自进化");
        egui::ScrollArea::vertical().show(ui, |ui| {
            // Goldmine #5: Harness Decay + L5 Evolution triggers
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("金矿 #5：规则防腐减法体检 (Harness Decay) + L5 自进化提案").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("触发 L5 聚类生成护栏升级提案").clicked() {
                            match self.orch.trigger_l5_evolution() {
                                Some(p) => self.set_toast(format!("已生成 L5 提案「{}」并推入 L2 人工拍板！", p.title)),
                                None => self.set_toast("当前无足够失败 Trace，系统运行非常健康！"),
                            }
                        }
                    });
                });
                let decay_items = self.orch.run_decay_audit();
                if decay_items.is_empty() {
                    ui.label(egui::RichText::new("体检全绿：当前无过期或零命中的冗余自然语言规则。").color(egui::Color32::from_rgb(134, 239, 172)));
                } else {
                    for d in decay_items {
                        ui.horizontal(|ui| {
                            ui.label(format!("[{}天 · 命中{}次] {} -> {}", d.age_days, d.hit_count, d.label, d.recommendation));
                            if d.target_kind == "ledger_rule" && ui.small_button("一键精简结案").clicked() {
                                let _ = self.orch.resolve_ledger_rule(&d.target_id);
                                self.set_toast("已清理冗余旧规则，减少新强模型干扰");
                            }
                        });
                    }
                }
            });
            ui.add_space(8.0);

            // Goldmine #6: 4-Stage Lethal-Trifecta-Proof Security Matrix
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("金矿 #6：4 步安全隔离矩阵（结构级打破 Simon Willison 致命三角）").strong());
                for st in [PipelineStage::Triage, PipelineStage::Fix, PipelineStage::Verify, PipelineStage::Review] {
                    let b = stage_permission_boundary(st);
                    ui.label(format!(
                        "• {:?}: 只读={} | Shell={} | 外发={} | 接触不可信原文={}",
                        b.stage, b.read_only, b.allow_shell, b.allow_external_comms, b.sees_raw_untrusted_input
                    ));
                }
            });
            ui.add_space(8.0);

            // Goldmine #4: 5-Minute Readable Traces
            let traces = self.orch.store.list_traces(30);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(format!("金矿 #4：5 分钟可读结构化执行轨迹 ({})", traces.len())).strong());
                if traces.is_empty() {
                    ui.label("暂无轨迹记录；执行后台任务后每轮校验自动留痕供 Layer Doctor 与 L5 进化分析。");
                }
                for tr in traces {
                    let tag = if tr.passed {
                        "PASS".to_string()
                    } else {
                        format!(
                            "FAIL #{} ({})",
                            tr.fail_code.unwrap_or(7),
                            tr.layer.map(|l| l.label()).unwrap_or("LOOP")
                        )
                    };
                    ui.label(egui::RichText::new(format!("[{}] {} #{} ({}ms · {} τ) — {}", tag, tr.task_id, tr.attempt, tr.duration_ms, tr.weighted_tau, tr.detail)).monospace().size(11.5));
                }
            });
        });
    }

    fn render_workflows_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("14 现实职业场景包 & 自定义工作流工坊");
        egui::ScrollArea::vertical().show(ui, |ui| {
            let active_id = self.orch.profession_id();
            ui.horizontal_wrapped(|ui| {
                for p in all_professions() {
                    if ui.selectable_label(p.id == active_id, p.name).clicked() {
                        let _ = self.orch.set_profession_id(p.id);
                        self.set_toast(format!("已切换职业场景：{}", p.name));
                    }
                }
            });
            let active = get_profession(&active_id);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(format!("{} — {}", active.name, active.tagline)).strong());
                for c in active.hard_constraints {
                    ui.label(format!("• 红线约束：{}", c));
                }
                ui.horizontal_wrapped(|ui| {
                    for tpl in active.templates {
                        if ui.button(format!("套用模板: {}", tpl.title)).clicked() {
                            self.d_title = tpl.title.into();
                            self.d_prompt = tpl.prompt.into();
                            self.d_criteria = tpl.criteria.into();
                            self.show_dispatch_modal = true;
                        }
                    }
                });
            });

            ui.add_space(8.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("创建自定义工作流（支持绑定并行 ALL 校验命令）").strong());
                ui.text_edit_singleline(&mut self.wf_title).on_hover_text("工作流标题");
                ui.add(egui::TextEdit::multiline(&mut self.wf_prompt).desired_rows(2).desired_width(f32::INFINITY).hint_text("工作流提示词骨架..."));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.wf_criteria).hint_text("验收标准"));
                    ui.add(egui::TextEdit::singleline(&mut self.wf_checks).hint_text("校验命令（逗号分隔）"));
                    if ui.button("保存工作流").clicked() && !self.wf_title.trim().is_empty() && !self.wf_prompt.trim().is_empty() {
                        let checks = self.wf_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                        let _ = self.orch.save_custom_workflow(self.wf_title.clone(), self.wf_prompt.clone(), self.wf_criteria.clone(), vec![], checks, false);
                        self.wf_title.clear();
                        self.wf_prompt.clear();
                        self.set_toast("已保存自定义工作流");
                    }
                });
                for wf in self.orch.store.list_workflows() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&wf.title).strong());
                        if ui.small_button("启动").clicked() {
                            self.d_title = wf.title.clone();
                            self.d_prompt = wf.prompt_skeleton.clone();
                            self.d_criteria = wf.acceptance_criteria.clone();
                            self.d_checks = wf.check_commands.join(", ");
                            self.show_dispatch_modal = true;
                        }
                        if ui.small_button("删").clicked() {
                            let _ = self.orch.store.delete_workflow(&wf.id);
                        }
                    });
                }
            });
        });
    }

    fn render_notify_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.heading("14 渠道提醒 & 原生系统弹窗");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("测试原生系统弹窗").clicked() {
                    let _ = send_desktop_popup("FocusDeck Studio (Pure Rust)", "原生桌面通知链路正常，L2 拍板卡将第一时间送达！");
                    self.set_toast("已发送原生系统弹窗测试");
                }
            });
        });
        let specs = all_channel_specs();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    for (i, sp) in specs.iter().enumerate() {
                        if ui.selectable_label(self.ch_spec_idx == i, sp.label).clicked() {
                            self.ch_spec_idx = i;
                            self.ch_name = sp.label.into();
                            self.ch_fields.clear();
                            self.ch_two_way = sp.supports_two_way;
                        }
                    }
                });
                let sp = &specs[self.ch_spec_idx];
                ui.label(egui::RichText::new(sp.hint).weak().size(12.0));
                ui.horizontal(|ui| {
                    ui.label("备注名:");
                    ui.text_edit_singleline(&mut self.ch_name);
                });
                for (key, label, is_sec) in sp.fields {
                    let val = self.ch_fields.entry((*key).to_string()).or_default();
                    ui.horizontal(|ui| {
                        ui.label(format!("{}:", label));
                        ui.add(egui::TextEdit::singleline(val).password(*is_sec).desired_width(320.0));
                    });
                }
                if sp.supports_two_way {
                    ui.checkbox(&mut self.ch_two_way, "启用免公网 IP 双向远程审批");
                }
                if ui.button("保存并启用渠道").clicked() {
                    let _ = self.orch.save_notify_channel(
                        self.ch_name.clone(),
                        sp.channel_type.into(),
                        self.ch_two_way,
                        self.ch_fields.clone(),
                    );
                    self.ch_fields.clear();
                    self.set_toast(format!("已接入提醒渠道「{}」", self.ch_name));
                }
            });
            ui.add_space(8.0);
            for ch in self.orch.store.list_notify_channels() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{} [{}]", ch.name, ch.channel_type)).strong());
                        if ui.small_button("发送测试").clicked() {
                            let ch_clone = ch.clone();
                            let toast = Arc::clone(&self.toast);
                            let c = ctx.clone();
                            self.rt.spawn(async move {
                                let res = send_channel_message(&ch_clone, "通道测试", "FocusDeck Studio 纯 Rust 引擎提醒测试成功！").await;
                                if let Ok(mut t) = toast.lock() {
                                    *t = Some(match res {
                                        Ok(ok) => ok,
                                        Err(e) => format!("测试失败: {}", e),
                                    });
                                }
                                c.request_repaint();
                            });
                        }
                        if ui.small_button("删除").clicked() {
                            let _ = self.orch.store.delete_notify_channel(&ch.id);
                        }
                    });
                });
            }
        });
    }

    fn render_providers_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("BYOK 模型提供商 · 本机外部 CLI 驱动 · 护栏配置");
        let presets = provider_presets();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("1. 配置 BYOK 模型提供商（密钥全程走外部代理隔离）").strong());
                ui.horizontal_wrapped(|ui| {
                    for (i, p) in presets.iter().enumerate() {
                        if ui.selectable_label(self.prov_preset_idx == i, p.name).clicked() {
                            self.prov_preset_idx = i;
                            self.prov_name = p.name.into();
                            self.prov_base_url = p.base_url.into();
                            self.prov_model = p.default_model.into();
                            self.prov_fast_model = p.fast_model.into();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("名称:");
                    ui.text_edit_singleline(&mut self.prov_name);
                    ui.label("API Key:");
                    ui.add(egui::TextEdit::singleline(&mut self.prov_api_key).password(true));
                });
                ui.horizontal(|ui| {
                    ui.label("Base URL:");
                    ui.add(egui::TextEdit::singleline(&mut self.prov_base_url).desired_width(340.0));
                });
                ui.horizontal(|ui| {
                    ui.label("10% 旗舰模型:");
                    ui.text_edit_singleline(&mut self.prov_model);
                    ui.label("90% 轻量模型:");
                    ui.text_edit_singleline(&mut self.prov_fast_model);
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.prov_is_default, "设为默认主力提供商");
                    if ui.button("保存提供商").clicked() {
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

            ui.add_space(6.0);
            for p in self.orch.store.list_providers() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{} ({} / {})", p.name, p.default_model, p.masked_key())).strong());
                        if p.is_default {
                            ui.label(egui::RichText::new("[默认主力]").color(egui::Color32::from_rgb(147, 197, 253)));
                        }
                        if ui.small_button("测速连通").clicked() {
                            let p_clone = p.clone();
                            let toast = Arc::clone(&self.toast);
                            let c = ctx.clone();
                            self.rt.spawn(async move {
                                let msg = match test_provider_connectivity(&p_clone).await {
                                    Ok(ok) => ok,
                                    Err(e) => e,
                                };
                                if let Ok(mut t) = toast.lock() {
                                    *t = Some(msg);
                                }
                                c.request_repaint();
                            });
                        }
                        if ui.small_button("删除").clicked() {
                            let _ = self.orch.store.delete_provider(&p.id);
                        }
                    });
                });
            }

            ui.add_space(8.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("2. 本机外部 CLI 驱动（T3 Code / Orca 同款多订阅统管）").strong());
                    if ui.small_button("重新探测").clicked() {
                        if let Ok(mut d) = self.orch.cli_drivers.lock() {
                            *d = discover_cli_drivers();
                        }
                    }
                });
                let drivers = self.orch.cli_drivers.lock().map(|d| d.clone()).unwrap_or_default();
                for d in drivers {
                    ui.label(format!(
                        "• {} — [{}] {}",
                        d.name,
                        if d.installed { "已就绪" } else { "未安装" },
                        d.resolved_path.unwrap_or_default()
                    ));
                }
            });

            ui.add_space(8.0);
            let mut g = self.orch.store.get_guardrails();
            let mut changed = false;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("3. 核心护栏开关（含防作弊测试锁与契约越界机检）").strong());
                changed |= ui.checkbox(&mut g.protect_existing_tests, "金矿 #1：既有测试硬锁（禁止修改 Git HEAD 老测试，反 Reward Hacking #10）").changed();
                changed |= ui.checkbox(&mut g.enforce_contract_files, "金矿 #1：契约越界机检（拦截修改预期范围之外的文件 #01）").changed();
                changed |= ui.checkbox(&mut g.enforce_high_stakes, "高危红线硬拦截（阻止 rm -rf / force push / publish / 凭据读取）").changed();
                changed |= ui.checkbox(&mut g.auto_worktree_on_overlap, "并发同仓自动 Git Worktree 物理隔离（防 #16 踩踏）").changed();
                changed |= ui.checkbox(&mut g.desktop_popup_enabled, "L2 拍板卡弹出原生 OS 桌面通知").changed();
            });
            if changed {
                let _ = self.orch.store.save_guardrails(&g);
                self.set_toast("已保存护栏配置");
            }
        });
    }

    fn render_right_drawer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        match self.drawer_tab {
            DrawerTab::Diff => {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Git Diff ({}) · {}", self.diff_cache.2.len(), self.diff_cache.1)).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("刷新").clicked() {
                            self.refresh_workspace_views();
                        }
                    });
                });
                ui.label(egui::RichText::new("点击任意变动行可像 Orca 一样写行级批注直发 Agent 精修！").weak().size(11.0));

                // Inline Orca-style diff annotation box
                if let Some((f_path, l_txt)) = self.annotate_target.clone() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(format!("行级批注 -> {}", f_path)).strong().size(12.0));
                        ui.label(egui::RichText::new(&l_txt).monospace().weak().size(11.0));
                        ui.text_edit_singleline(&mut self.annotate_note);
                        ui.horizontal(|ui| {
                            if ui.small_button("发送给 Agent 精修").clicked() && !self.annotate_note.trim().is_empty() {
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
                            if ui.small_button("取消").clicked() {
                                self.annotate_target = None;
                            }
                        });
                    });
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    if !self.diff_cache.0 {
                        ui.label("当前目录不是 Git 仓库。");
                    } else if self.diff_cache.2.is_empty() {
                        ui.label("工作区干净，暂无未提交改动。");
                    } else {
                        let files = self.diff_cache.2.clone();
                        for f in files {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("[{}] {} (+{}/-{})", f.status, f.path, f.additions, f.deletions)).monospace().strong().size(11.5));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("撤销").clicked() {
                                            match revert_single_file(&self.orch.workspace_dir(), &f.path) {
                                                Ok(m) => {
                                                    self.set_toast(m);
                                                    self.refresh_workspace_views();
                                                }
                                                Err(e) => self.set_toast(e),
                                            }
                                        }
                                    });
                                });
                                for dl in f.lines.iter().take(60) {
                                    let col = match dl.kind {
                                        '+' => egui::Color32::from_rgb(134, 239, 172),
                                        '-' => egui::Color32::from_rgb(252, 165, 165),
                                        '@' => egui::Color32::from_rgb(147, 197, 253),
                                        _ => ui.visuals().text_color(),
                                    };
                                    if ui.add(egui::Label::new(egui::RichText::new(&dl.text).monospace().size(11.0).color(col)).sense(egui::Sense::click())).clicked() {
                                        self.annotate_target = Some((f.path.clone(), dl.text.clone()));
                                    }
                                }
                            });
                            ui.add_space(4.0);
                        }
                    }
                });
            }
            DrawerTab::FilesAndCkpt => {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("目录: /{}", self.rel_dir)).monospace().size(11.5));
                    if !self.rel_dir.is_empty() && ui.small_button("上级").clicked() {
                        if let Some(pos) = self.rel_dir.rfind('/') {
                            self.rel_dir.truncate(pos);
                        } else {
                            self.rel_dir.clear();
                        }
                        self.refresh_workspace_views();
                    }
                    if ui.small_button("刷新").clicked() {
                        self.refresh_workspace_views();
                    }
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let entries = self.file_entries.clone();
                    for e in entries {
                        let prefix = if e.is_dir { "[DIR] " } else { "      " };
                        let tag = e.git_status.as_deref().map(|s| format!(" [{}]", s)).unwrap_or_default();
                        if ui.selectable_label(false, egui::RichText::new(format!("{}{}{}", prefix, e.name, tag)).monospace().size(12.0)).clicked() {
                            if e.is_dir {
                                self.rel_dir = e.rel_path.clone();
                                self.refresh_workspace_views();
                            } else if let Ok(txt) = fs::read_to_string(self.orch.workspace_dir().join(&e.rel_path)) {
                                self.preview_file = Some((e.rel_path.clone(), txt.chars().take(12_000).collect()));
                            }
                        }
                    }
                    if let Some((p, content)) = self.preview_file.clone() {
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&p).monospace().strong());
                            if ui.small_button("关闭预览").clicked() {
                                self.preview_file = None;
                            }
                        });
                        ui.label(egui::RichText::new(content).monospace().size(11.0));
                    }
                    ui.separator();
                    let ckpts = self.orch.store.list_checkpoints(None);
                    ui.label(egui::RichText::new(format!("Hidden Git Ref 隐式快照 ({})", ckpts.len())).strong());
                    for c in ckpts {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("t{} · {} ({})", c.turn, &c.commit_hash[..c.commit_hash.len().min(7)], c.summary)).monospace().size(11.0));
                            if ui.small_button("无痕恢复").clicked() {
                                match self.orch.rollback_checkpoint(&c.id) {
                                    Ok(m) => {
                                        self.set_toast(m);
                                        self.refresh_workspace_views();
                                    }
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        });
                    }
                });
            }
            DrawerTab::Terminal => {
                ui.label(egui::RichText::new("沙盒终端（密钥隔离代理 + 100% 原始完整输出）").weak().size(11.5));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.term_cmd).desired_width(240.0));
                    if ui.button("运行").clicked() && !self.term_cmd.trim().is_empty() {
                        let cmd = self.term_cmd.clone();
                        let _ = self.orch.run_terminal(&cmd);
                    }
                });
                ui.horizontal(|ui| {
                    for preset in ["git status", "git log -n 5 --oneline", "cargo test"] {
                        if ui.small_button(preset).clicked() {
                            self.term_cmd = preset.into();
                            let _ = self.orch.run_terminal(preset);
                        }
                    }
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let hist = self.orch.terminal_history.lock().map(|h| h.clone()).unwrap_or_default();
                    for (cmd, out, code) in hist {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(egui::RichText::new(format!("$ {}  [exit {}]", cmd, code)).monospace().strong().size(11.5));
                            ui.label(egui::RichText::new(out.chars().take(6000).collect::<String>()).monospace().size(11.0));
                        });
                    }
                });
            }
            DrawerTab::Memory => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(egui::RichText::new("SQLite FTS5 跨月原文回查").strong());
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.recall_query).hint_text("搜索历史关键词...").desired_width(240.0));
                        if ui.button("检索").clicked() {
                            self.recall_hits = self.orch.store.search_recall(&self.recall_query, None, 2);
                        }
                    });
                    for h in &self.recall_hits {
                        ui.label(egui::RichText::new(format!("[Turn #{}] {}", h.turn, h.snippet)).monospace().size(11.0));
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("70/30 工作状态账本").strong());
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("led_kind")
                            .selected_text(if self.new_ledger_kind == "constraint" { "硬约束 70%" } else { "待决 30%" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.new_ledger_kind, "constraint".into(), "硬约束 70%");
                                ui.selectable_value(&mut self.new_ledger_kind, "question".into(), "待决 30%");
                            });
                        ui.add(egui::TextEdit::singleline(&mut self.new_ledger_text).desired_width(140.0));
                        if ui.small_button("添").clicked() && !self.new_ledger_text.trim().is_empty() {
                            let _ = self.orch.add_ledger_rule(&self.new_ledger_kind, &self.new_ledger_text);
                            self.new_ledger_text.clear();
                        }
                    });
                    for e in self.orch.store.list_ledger(true) {
                        ui.horizontal(|ui| {
                            ui.label(format!("[{}·命中{}] {}", if e.kind == "constraint" { "约束" } else { "待决" }, e.hit_count, e.content));
                            if ui.small_button("结案").clicked() {
                                let _ = self.orch.resolve_ledger_rule(&e.id);
                            }
                        });
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Dead-End 负样本墓碑").strong());
                    ui.add(egui::TextEdit::singleline(&mut self.new_de_problem).hint_text("问题场景"));
                    ui.add(egui::TextEdit::singleline(&mut self.new_de_approach).hint_text("已证伪失败路线"));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.new_de_reason).hint_text("原因/替代方案").desired_width(220.0));
                        if ui.small_button("立碑").clicked() && !self.new_de_problem.trim().is_empty() && !self.new_de_approach.trim().is_empty() {
                            let _ = self.orch.add_dead_end(&self.new_de_problem, &self.new_de_approach, &self.new_de_reason);
                            self.new_de_problem.clear();
                            self.new_de_approach.clear();
                            self.new_de_reason.clear();
                        }
                    });
                    for de in self.orch.store.list_dead_ends() {
                        ui.horizontal(|ui| {
                            ui.label(format!("• {} — 避开「{}」", de.problem, de.attempted_approach));
                            if ui.small_button("删").clicked() {
                                let _ = self.orch.store.delete_dead_end(&de.id);
                            }
                        });
                    }
                });
            }
        }
    }
}

fn kpi_card(ui: &mut egui::Ui, label: &str, value: &str, sub: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(155.0);
        ui.label(egui::RichText::new(label).weak().size(11.5));
        ui.label(egui::RichText::new(value).strong().size(20.0));
        ui.label(egui::RichText::new(sub).weak().size(11.0));
    });
}

/// Automatically loads native Windows/macOS/Linux CJK fonts into egui so Chinese text renders razor-sharp!
fn install_system_cjk_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\msyhbd.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "system_cjk".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system_cjk".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("system_cjk".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 880.0])
            .with_min_inner_size([1024.0, 660.0])
            .with_title("FocusDeck Studio — 100% Pure Rust 原生 AI 专注工作台"),
        ..Default::default()
    };
    eframe::run_native(
        "FocusDeck Studio",
        options,
        Box::new(|cc| Ok(Box::new(FocusDeckApp::new(cc)))),
    )
}
