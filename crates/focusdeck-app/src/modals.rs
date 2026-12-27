//! Floating Modals: Dispatch Worker, New Git Worktree, `Ctrl+P` Spotlight Command Palette & Digest.

use crate::state::{CompanionHallTab, FocusDeckApp, LeftPaneMode, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_ghost, btn_primary, btn_primary_kbd, btn_secondary, hairline_divider, pill_badge,
    rich_markdown_block, studio_multiline_input, studio_text_input, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::FloatingPetMode;
use focusdeck_core::git::create_named_worktree;
use focusdeck_core::oracle::{format_eta_range, OracleRiskLevel};
use focusdeck_core::types::{ComputeProfile, ComputeSpec, InteractionMode, COORDINATOR_SESSION_ID};

impl FocusDeckApp {
    pub(crate) fn render_dispatch_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::Window::new("dispatch_worker_sheet")
            .title_bar(false)
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("+ 派发后台隔离 Worker 任务").color(p.fg).strong().size(15.0));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").clicked() {
                            self.show_dispatch_modal = false;
                        }
                    });
                });
                ui.add_space(6.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);
                ui.label(RichText::new("任务标题").color(p.fg_muted).size(11.8));
                studio_text_input(ui, p, &mut self.d_title, "20 字以内简短目标", false, f32::INFINITY);
                ui.add_space(6.0);
                ui.label(RichText::new("无损任务说明（自动注入职业红线 + 70/30 账本 + Dead-End 墓碑）").color(p.fg_muted).size(11.8));
                studio_multiline_input(ui, p, &mut self.d_prompt, "描述清晰目标与约束...", 3);
                // Quick-inject from Context Bank directly into background Worker dispatch!
                let top_bank = self.orch.search_bank_entries("", 4);
                if !top_bank.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("从上下文银行注入:").color(p.fg_subtle).size(10.8));
                        for b in top_bank {
                            if btn_ghost(ui, p, &format!("#{}", b.shortcut))
                                .on_hover_text(&b.content)
                                .clicked()
                            {
                                if let Some(w) = self.orch.withdraw_bank_entry(&b.id) {
                                    if !self.d_prompt.trim().is_empty() {
                                        self.d_prompt.push('\n');
                                    }
                                    self.d_prompt.push_str(&w.content);
                                }
                            }
                        }
                    });
                }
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
                // Live 0-Token Embedded Pre-Flight Task Oracle Forecast!
                if !self.d_prompt.trim().is_empty() {
                    let f_list: Vec<String> = self.d_files.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                    let c_list: Vec<String> = self.d_checks.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                    let pred = self.orch.predict_draft_oracle(&self.d_prompt, &f_list, &c_list, self.d_compute_profile);
                    let r_tone = match pred.risk_level {
                        OracleRiskLevel::Low => Tone::Success,
                        OracleRiskLevel::Medium => Tone::Warning,
                        OracleRiskLevel::High => Tone::Danger,
                    };
                    ui.add_space(8.0);
                    Frame::NONE
                        .fill(p.card_elevated)
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(ui, p, "预言机 0-Token", Tone::Brand);
                                pill_badge(ui, p, &format!("ETA {}", format_eta_range(pred.eta_p50_secs, pred.eta_p90_secs)), Tone::Neutral);
                                pill_badge(ui, p, &format!("通过率 {}% · {}", pred.predicted_pass_pct, pred.risk_level.label()), r_tone);
                                pill_badge(ui, p, &format!("~{:.1}k τ", pred.expected_tau as f64 / 1000.0), Tone::Neutral);
                            });
                            if let Some(reason) = pred.risk_reasons.first() {
                                ui.add_space(3.0);
                                ui.label(RichText::new(reason).color(p.fg_muted).size(10.8));
                            }
                        });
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

    pub(crate) fn render_worktree_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::Window::new("new_worktree_sheet")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .default_width(450.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("+ 新建隔离 Git Worktree 分支").color(p.fg).strong().size(14.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").clicked() {
                            self.show_worktree_modal = false;
                        }
                    });
                });
                ui.add_space(6.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);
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
    pub(crate) fn render_command_palette(&mut self, ctx: &egui::Context, p: &Palette) {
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

        egui::Window::new("XyzCode Quick Command Palette")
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
                    ("toggle_side", "开关零污染临时旁白抽屉 (/side)", "/side"),
                    ("new_part", "开启新对话分节（保留 FTS5 原文与 70/30 记忆）", "/new-part"),
                    ("cycle_float_pet", "切换右下角悬浮电子宠物（桌面悬浮 ↔ 窗内 ↔ 关闭）", "FLOAT"),
                    ("new_worktree", "新建隔离 Git Worktree 分支（支持 Setup 脚本）", "+ 分支"),
                    ("toggle_term", "切换左侧窗格：对话 Chat ↔ 原生终端", "Ctrl J"),
                    ("toggle_diff", "展开 / 收起 All Changes 语法着色 Diff 分屏", "Ctrl \\"),
                    ("toggle_sidebar", "展开 / 收起左侧 Agents & Projects 边栏", "Ctrl B"),
                    ("fork_latest", "F1 原子分叉当前 Turn + 隔离 Worktree", "/fork"),
                    ("flat_gc", "F5 执行隐式检查点扁平 GC 瘦身", "/gc"),
                    ("soft_compact", "执行 0.6E 热缓软压（FTS5 原文永存）", "/compact"),
                    ("l5_evolve", "运行 L5 护栏自进化分析", "/evolve"),
                    ("digest", "生成零 Token 工作日报", "/digest"),
                    ("export_settings", "导出无密便携配置 (settings.json)", "JSON"),
                    ("toggle_mode", "切换模式：常驻管家 K≥3 ↔ 单线直聊 K=1", "/mode"),
                    ("toggle_theme", "切换明暗主题：晴空瓷白 ↔ 星夜冰川（含双主题徽标）", "/theme"),
                    ("open_cockpit", "打开专注拍板台与任务预言机", "Ctrl 2"),
                    ("open_goldmines", "打开质量与安全体检", "Ctrl 4"),
                    ("open_notify", "打开消息提醒中心（站内箱 · 免打扰 · 14 渠道）", "Ctrl 6"),
                    ("open_providers", "打开模型与驱动配置", "Ctrl 7"),
                    ("open_bank", "打开上下文银行 · 快捷输入与提纯", "Ctrl 8"),
                    ("open_gateway", "打开安全保险箱 · 能力包 · 本地网关与远端配对", "Ctrl 9"),
                    ("open_pet", "打开典藏数码蛋孵化殿与宠物伙伴", "PET"),
                    ("open_pet_dex", "浏览全部 240 种宠物图鉴", "DEX"),
                    ("open_pet_studio", "打开工坊软装、随身配饰与盲盒礼盒", "DECOR"),
                    ("open_pet_pasture", "打开 3 宠牧场、抛球解压、小黄鸭排错与技能", "PASTURE"),
                    ("open_pet_recipes", "打开 12 条奇遇配方与离线联展分享", "JOGRESS"),
                    ("hatch_pet", "破壳孵化当前数码蛋", "HATCH"),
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
                        "toggle_side" => {
                            self.tab = MainTab::Chat;
                            self.show_side_drawer = !self.show_side_drawer;
                        }
                        "new_part" => match self.orch.start_new_conversation_part(None) {
                            Ok(_) => self.set_toast("已开启新分节 (/new-part)，长期记忆与 FTS5 完整保留"),
                            Err(e) => self.set_toast(format!("新分节失败: {}", e)),
                        },
                        "cycle_float_pet" => {
                            let cur = self.orch.companion_state().floating_mode;
                            let next = match cur {
                                FloatingPetMode::DesktopCorner => FloatingPetMode::WindowCorner,
                                FloatingPetMode::WindowCorner => FloatingPetMode::Off,
                                FloatingPetMode::Off => FloatingPetMode::DesktopCorner,
                            };
                            let _ = self.orch.set_floating_pet_mode(next);
                            self.set_toast(format!("悬浮电子宠物已切换为：{}", next.label_zh()));
                        }
                        "new_worktree" => self.show_worktree_modal = true,
                        "export_settings" => match self.orch.export_portable_settings(None) {
                            Ok(path) => self.set_toast(format!("已导出无密配置: {}", path.display())),
                            Err(e) => self.set_toast(format!("导出失败: {}", e)),
                        },
                        "open_notify" => self.tab = MainTab::Notify,
                        "open_providers" => self.tab = MainTab::Providers,
                        "open_bank" => self.tab = MainTab::Bank,
                        "open_gateway" => self.tab = MainTab::Gateway,
                        "open_pet" => {
                            self.companion_hall_tab = CompanionHallTab::Partner;
                            if self.orch.companion_state().adopted {
                                self.show_companion_hall = true;
                            } else {
                                self.show_companion_adopt = true;
                            }
                        }
                        "open_pet_dex" => {
                            self.companion_hall_tab = CompanionHallTab::Dex240;
                            self.show_companion_hall = true;
                        }
                        "open_pet_studio" => {
                            self.companion_hall_tab = CompanionHallTab::StudioDecor;
                            self.show_companion_hall = true;
                        }
                        "open_pet_pasture" => {
                            self.companion_hall_tab = CompanionHallTab::PastureSkills;
                            self.show_companion_hall = true;
                        }
                        "open_pet_recipes" => {
                            self.companion_hall_tab = CompanionHallTab::RecipesJogress;
                            self.show_companion_hall = true;
                        }
                        "hatch_pet" => match self.orch.hatch_companion_egg(true) {
                            Ok(sp) => {
                                self.companion_hall_tab = CompanionHallTab::Partner;
                                self.show_companion_hall = true;
                                self.set_toast(format!("破壳成功！诞生了 #{:03}「{}」", sp.id, sp.name));
                            }
                            Err(e) => self.set_toast(e),
                        },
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

    pub(crate) fn render_digest_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if let Some(md) = self.digest_modal.clone() {
            egui::Window::new("零 Token 工作日报")
                .collapsible(false)
                .resizable(true)
                .default_width(580.0)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        rich_markdown_block(ui, p, &md);
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if btn_primary(ui, p, "复制 Markdown").clicked() {
                            ctx.copy_text(md.clone());
                            self.set_toast("已复制日报 Markdown 到剪贴板");
                        }
                        if btn_secondary(ui, p, "关闭").clicked() {
                            self.digest_modal = None;
                        }
                    });
                });
        }
    }
}
