//! XyzCode v3.3 GitHub Issue & PR Smart Triage & Overlooked Radar UI.
//! Renders inside the Notification Hub (`消息提醒中心 → GitHub 防漏雷达`) with:
//! - 4 KPI Tiles (`P0 立即处理 / P1 今日必看 / 已自动降噪 / 监控状态`)
//! - Left Column: Token & Repo Watch setup + 7-Dimension Judgment & Auto-Poll Policy
//! - Right Column: Priority-Filtered Triaged PR/Issue Queue with transparent judgment rationale,
//!   1-click Steward Handover (`→ 派主控处理`), Browser Open, Snooze 24h, and Mute/Restore!

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, hairline_divider, kpi_tile, pill_badge,
    studio_text_input, studio_toggle_row, surface_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::github_radar::{
    detect_github_repo_from_git, GitHubItemKind, GitHubPriorityBucket,
};
use std::sync::Arc;

impl FocusDeckApp {
    pub(crate) fn trigger_github_radar_sync(&mut self, ctx: &egui::Context, dispatch_alerts: bool) {
        if self.gh_sync_busy {
            return;
        }
        self.gh_sync_busy = true;
        self.gh_last_auto_poll = Some(std::time::Instant::now());
        let (tx, rx) = std::sync::mpsc::channel();
        self.gh_sync_rx = Some(rx);
        let orch = Arc::clone(&self.orch);
        let ctx_c = ctx.clone();
        self.rt.spawn(async move {
            let res = orch
                .sync_github_radar(dispatch_alerts)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(res);
            ctx_c.request_repaint();
        });
    }

    pub(crate) fn poll_github_radar_background(&mut self, ctx: &egui::Context) {
        // 1. Drain completed async sync result
        let mut finished: Option<Result<focusdeck_core::github_radar::GitHubRadarSnapshot, String>> = None;
        if let Some(ref rx) = self.gh_sync_rx {
            if let Ok(res) = rx.try_recv() {
                finished = Some(res);
            }
        }
        if let Some(res) = finished {
            self.gh_sync_busy = false;
            self.gh_sync_rx = None;
            match res {
                Ok(snap) => {
                    self.set_toast(format!(
                        "GitHub 雷达同步完成：P0 {} · P1 {} · 智能降噪 {}（新增提醒 {}）",
                        snap.p0_count,
                        snap.p1_count,
                        snap.muted_count,
                        snap.new_alert_keys.len()
                    ));
                }
                Err(e) => {
                    self.set_toast(format!("GitHub 同步提示: {}", e));
                }
            }
        }

        // 2. Gentle periodic background auto-poll (only when enabled, token configured, and not in snapshot mode)
        if self.snapshot_out.is_some() || self.gh_sync_busy {
            return;
        }
        let cfg = self.orch.github_radar_config();
        if !cfg.enabled || cfg.auto_poll_minutes == 0 {
            return;
        }
        let (has_tok, _, _) = self.orch.github_token_status();
        if !has_tok {
            return;
        }
        let interval = std::time::Duration::from_secs((cfg.auto_poll_minutes as u64).max(5) * 60);
        let due = self
            .gh_last_auto_poll
            .map(|t| t.elapsed() >= interval)
            .unwrap_or(false);
        if due {
            self.trigger_github_radar_sync(ctx, true);
        } else if self.gh_last_auto_poll.is_none() {
            // Defer first auto-poll until interval passes (or user clicks manual sync)
            self.gh_last_auto_poll = Some(std::time::Instant::now());
        }
    }

    pub(super) fn render_github_radar_panel(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
    ) {
        let mut cfg = self.orch.github_radar_config();
        let (has_tok, tok_src, tok_preview) = self.orch.github_token_status();
        let snap = self.orch.latest_github_radar_snapshot();
        let ws_repo = detect_github_repo_from_git(&self.orch.workspace_dir());

        let p0_n = snap.as_ref().map(|s| s.p0_count).unwrap_or(0);
        let p1_n = snap.as_ref().map(|s| s.p1_count).unwrap_or(0);
        let p2_n = snap.as_ref().map(|s| s.p2_count).unwrap_or(0);
        let muted_n = snap.as_ref().map(|s| s.muted_count).unwrap_or(0);
        let total_n = snap.as_ref().map(|s| s.items.len()).unwrap_or(0);

        // Top 4 GitHub Radar KPI Tiles
        ui.columns(4, |cols| {
            kpi_tile(
                &mut cols[0],
                p,
                "P0 立即处理",
                if p0_n == 0 { "零阻断" } else { "强提醒穿透" },
                &p0_n.to_string(),
                "安全红线 · 点名Review · 失败PR",
                (p0_n as f32 / 5.0).min(1.0),
                if p0_n > 0 { Tone::Danger } else { Tone::Success },
            );
            kpi_tile(
                &mut cols[1],
                p,
                "P1 今日必看",
                "球在你这边",
                &p1_n.to_string(),
                "指派/@提及/0回复外部贡献",
                (p1_n as f32 / 8.0).min(1.0),
                if p1_n > 0 { Tone::Warning } else { Tone::Neutral },
            );
            kpi_tile(
                &mut cols[2],
                p,
                "智能过滤噪音",
                &format!("共扫描 {} 条", total_n),
                &muted_n.to_string(),
                "Bot/Draft/对方回合自动静默",
                if total_n > 0 {
                    (muted_n as f32 / total_n as f32).min(1.0)
                } else {
                    0.0
                },
                Tone::Purple,
            );
            let poll_val = if cfg.auto_poll_minutes > 0 {
                format!("{}m", cfg.auto_poll_minutes)
            } else {
                "手动".to_string()
            };
            kpi_tile(
                &mut cols[3],
                p,
                "雷达连接与轮询",
                if has_tok { tok_src } else { "离线/演示" },
                &poll_val,
                &format!("凭证: {}", tok_preview),
                if has_tok { 1.0 } else { 0.25 },
                if has_tok { Tone::Brand } else { Tone::Neutral },
            );
        });

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // ====================================================================
            // LEFT COLUMN: Auth + Watched Repos + 7-Dimension Judgment Policy
            // ====================================================================
            surface_card(&mut cols[0], p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◆ 账号连接与监控范围").color(p.fg).strong().size(13.2));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        pill_badge(
                            ui,
                            p,
                            if has_tok { "已认证" } else { "支持 gh CLI / PAT" },
                            if has_tok { Tone::Success } else { Tone::Warning },
                        );
                    });
                });
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "当前凭证来源：{} ({}) · 优先读取本机保险箱 / 环境变量 / `gh auth token`，绝不外泄给模型。",
                            tok_src, tok_preview
                        ))
                        .color(p.fg_muted)
                        .size(11.0),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);

                let row_w = ui.available_width();
                let btn_col_w = if has_tok && tok_src == "saved_pat" { 132.0 } else { 88.0 };
                ui.horizontal(|ui| {
                    studio_text_input(
                        ui,
                        p,
                        &mut self.gh_token_input,
                        "粘贴 GitHub PAT (ghp_ / github_pat_)...",
                        true,
                        (row_w - btn_col_w).max(120.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if has_tok && tok_src == "saved_pat" && btn_ghost(ui, p, "清除").clicked() {
                            let _ = self.orch.clear_github_token();
                            self.set_toast("已清除本地保存的 GitHub PAT");
                        }
                        if btn_primary(ui, p, "安全保存").clicked() {
                            let tok = self.gh_token_input.trim().to_string();
                            match self.orch.save_github_token(&tok) {
                                Ok(masked) => {
                                    self.gh_token_input.clear();
                                    self.set_toast(format!("GitHub PAT 已安全加密入库 ({})", masked));
                                }
                                Err(e) => self.set_toast(format!("{}", e)),
                            }
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    studio_text_input(
                        ui,
                        p,
                        &mut self.gh_user_input,
                        "GitHub 用户名（留空自动通过 /user 识别）",
                        false,
                        (row_w - 88.0).max(120.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "保存账号").clicked() {
                            cfg.username = self.gh_user_input.trim().trim_start_matches('@').to_string();
                            let _ = self.orch.save_github_radar_config(&cfg);
                            let _ = self.orch.retriage_cached_github_snapshot();
                            self.set_toast(if cfg.username.is_empty() {
                                "已恢复为自动识别 GitHub 用户名".into()
                            } else {
                                format!("已保存 GitHub 用户名 @{}", cfg.username)
                            });
                        }
                    });
                });

                ui.add_space(8.0);
                hairline_divider(ui, p);
                ui.add_space(6.0);

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("当前工作区自动识别：").color(p.fg_muted).size(11.2));
                    pill_badge(
                        ui,
                        p,
                        ws_repo.as_deref().unwrap_or("未检测到 GitHub origin"),
                        if ws_repo.is_some() { Tone::Brand } else { Tone::Neutral },
                    );
                });
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    studio_text_input(
                        ui,
                        p,
                        &mut self.gh_repo_input,
                        "追加重点监控仓库（如 owner/repo）",
                        false,
                        (row_w - 88.0).max(120.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "+ 监控").clicked() {
                            let r = self.gh_repo_input.trim().to_string();
                            match self.orch.watch_github_repo(&r) {
                                Ok(next) => {
                                    cfg = next;
                                    self.gh_repo_input.clear();
                                    self.set_toast(format!("已加入监控仓库: {}", r));
                                }
                                Err(e) => self.set_toast(format!("{}", e)),
                            }
                        }
                    });
                });
                if !cfg.watched_repos.is_empty() {
                    ui.add_space(5.0);
                    let mut to_remove: Option<String> = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                        for r in &cfg.watched_repos {
                            if btn_ghost(ui, p, &format!("{} ×", r)).clicked() {
                                to_remove = Some(r.clone());
                            }
                        }
                    });
                    if let Some(rm) = to_remove {
                        if let Ok(next) = self.orch.unwatch_github_repo(&rm) {
                            cfg = next;
                            self.set_toast(format!("已取消监控 {}", rm));
                        }
                    }
                }
            });

            cols[0].add_space(10.0);

            surface_card(&mut cols[0], p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✦ 7 维智能判断与防漏规则").color(p.fg).strong().size(13.2));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        pill_badge(ui, p, "0-Token 确定性分诊", Tone::Brand);
                    });
                });
                ui.add_space(6.0);

                let mut dirty = false;
                if studio_toggle_row(
                    ui,
                    p,
                    "全账号名下仓库自动巡检 (user:@me)",
                    "自动兜底捕获你名下所有开源/私有仓的新进外部 PR 与 Issue，零漏网",
                    &mut cfg.include_owned_repos,
                ) {
                    dirty = true;
                }
                if studio_toggle_row(
                    ui,
                    p,
                    "点名 Review & 指派强追踪",
                    "优先捕获 `review-requested:@me` 与 `assignee:@me`，防阻塞队友",
                    &mut cfg.include_review_requests,
                ) {
                    cfg.include_assigned = cfg.include_review_requests;
                    dirty = true;
                }
                if studio_toggle_row(
                    ui,
                    p,
                    "智能过滤 Bot 噪音（安全/CVE 红线豁免）",
                    "自动静默 dependabot/renovate 常规更新，但安全/漏洞必穿透",
                    &mut cfg.ignore_bots,
                ) {
                    dirty = true;
                }
                if studio_toggle_row(
                    ui,
                    p,
                    "Draft 草稿 PR 暂不打扰",
                    "未满 7 天且未 @提及的草稿 PR 自动归入降噪区",
                    &mut cfg.ignore_draft_prs,
                ) {
                    dirty = true;
                }
                if studio_toggle_row(
                    ui,
                    p,
                    "P0 高危直推桌面弹窗 + 14 渠道",
                    "命中安全红线 / PR 冲突失败 / 超时未审立即推送强提醒",
                    &mut cfg.p0_interrupt_notify,
                ) {
                    dirty = true;
                }
                if studio_toggle_row(
                    ui,
                    p,
                    "P1 条目聚合为单条防漏简报",
                    "避免 10 条连环轰炸，合并为 1 条结构化今日必看摘要",
                    &mut cfg.p1_digest_notify,
                ) {
                    dirty = true;
                }

                hairline_divider(ui, p);
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.label(RichText::new("后台轮询:").color(p.fg_muted).size(11.2));
                    for &(mins, lbl) in &[(0u32, "仅手动"), (15, "15分"), (30, "30分"), (60, "60分")] {
                        let clicked = if cfg.auto_poll_minutes == mins {
                            btn_accent(ui, p, lbl).clicked()
                        } else {
                            btn_ghost(ui, p, lbl).clicked()
                        };
                        if clicked {
                            cfg.auto_poll_minutes = mins;
                            dirty = true;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.label(RichText::new("遗忘升级 SLA:").color(p.fg_muted).size(11.2));
                    for &(hrs, lbl) in &[(24u64, "24h 升级"), (48, "48h 升级"), (72, "72h 升级")] {
                        let clicked = if cfg.stale_escalate_hours == hrs {
                            btn_accent(ui, p, lbl).clicked()
                        } else {
                            btn_ghost(ui, p, lbl).clicked()
                        };
                        if clicked {
                            cfg.stale_escalate_hours = hrs;
                            dirty = true;
                        }
                    }
                });

                if dirty {
                    let _ = self.orch.save_github_radar_config(&cfg);
                    let _ = self.orch.retriage_cached_github_snapshot();
                }
            });

            // ====================================================================
            // RIGHT COLUMN: Prioritized Action Queue (with Rationale & 1-Click Actions)
            // ====================================================================
            surface_card(&mut cols[1], p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                    ui.label(RichText::new("★ 智能分诊防漏队列").color(p.fg).strong().size(13.2));
                    let sync_lbl = if self.gh_sync_busy { "扫描中..." } else { "↻ 立即扫描" };
                    if !self.gh_sync_busy && btn_primary(ui, p, sync_lbl).clicked() {
                        if has_tok {
                            self.trigger_github_radar_sync(ctx, true);
                        } else {
                            self.set_toast("请先配置 GitHub PAT / `gh auth login`，或点击「体验演示」预览分诊效果");
                        }
                    }
                    if btn_secondary(ui, p, "体验演示")
                        .on_hover_text("加载 6 条含安全PR/失败CI/外部Bug/Bot/Draft 的真实场景演练 7 维判断")
                        .clicked()
                    {
                        match self.orch.load_github_radar_demo(true) {
                            Ok(s) => self.set_toast(format!(
                                "已加载演示：P0 {} · P1 {} · 智能降噪 {}（已触发站内提醒）",
                                s.p0_count, s.p1_count, s.muted_count
                            )),
                            Err(e) => self.set_toast(format!("演练失败: {}", e)),
                        }
                    }
                    if p0_n >= 2
                        && btn_secondary(ui, p, "→ 全部 P0 派主控")
                            .on_hover_text("一键打包所有 P0 高危 PR/Issue 交给主控统一梳理与起草回复")
                            .clicked()
                    {
                        if let Some(ref s) = snap {
                            let p0s: Vec<_> = s
                                .items
                                .iter()
                                .filter(|x| x.bucket == GitHubPriorityBucket::P0Critical)
                                .collect();
                            let prompt = self.orch.build_github_batch_p0_prompt(&p0s);
                            self.tab = MainTab::Chat;
                            self.send_chat_async(prompt, ctx);
                            self.set_toast(format!("已批量派发 {} 条 P0 条目给主控处理！", p0s.len()));
                        }
                    }
                });
                ui.add_space(6.0);

                // Bucket Filter Tabs + Instant Search Box
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    for &(id, lbl) in &[
                        ("actionable", &format!("待处理 ({})", p0_n + p1_n)),
                        ("p0", &format!("仅 P0 ({})", p0_n)),
                        ("p2", &format!("P2 跟进 ({})", p2_n)),
                        ("all", &format!("全部 ({})", total_n)),
                        ("muted", &format!("已降噪 ({})", muted_n)),
                    ] {
                        let sel = self.gh_bucket_filter == id;
                        let clicked = if sel {
                            btn_accent(ui, p, lbl).clicked()
                        } else {
                            btn_ghost(ui, p, lbl).clicked()
                        };
                        if clicked {
                            self.gh_bucket_filter = id.to_string();
                        }
                    }
                    if self.gh_bucket_filter == "muted" && muted_n > 0 && btn_ghost(ui, p, "↻ 恢复静音").clicked() {
                        let _ = self.orch.reset_github_mutes_and_snoozes();
                        self.set_toast("已重置所有延后与静音标记");
                    }
                });
                ui.add_space(5.0);
                studio_text_input(
                    ui,
                    p,
                    &mut self.gh_search,
                    "筛选仓库、#编号、标题或作者...",
                    false,
                    ui.available_width().max(160.0),
                );
                ui.add_space(7.0);

                let Some(ref snap_data) = snap else {
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "尚未执行 GitHub 防漏扫描。配置 PAT（或直接复用本机 `gh auth login`）后点击「↻ 立即扫描」，或点击「体验演示」立即预览 7 维判断引擎与 1 键接管效果。",
                            )
                            .color(p.fg_subtle)
                            .size(11.4),
                        )
                        .wrap(),
                    );
                    return;
                };

                if !snap_data.api_warnings.is_empty() {
                    Frame::NONE
                        .fill(p.warning_surface)
                        .corner_radius(CornerRadius::same(7))
                        .stroke(Stroke::new(1.0_f32, p.warning_fg.gamma_multiply(0.35)))
                        .inner_margin(Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("提示：{}", snap_data.api_warnings.join(" | ")))
                                        .color(p.warning_fg)
                                        .size(10.5),
                                )
                                .wrap(),
                            );
                        });
                    ui.add_space(6.0);
                }

                let q_low = self.gh_search.trim().to_ascii_lowercase();
                let shown: Vec<_> = snap_data
                    .items
                    .iter()
                    .filter(|it| match self.gh_bucket_filter.as_str() {
                        "p0" => it.bucket == GitHubPriorityBucket::P0Critical,
                        "p2" => it.bucket == GitHubPriorityBucket::P2FollowUp,
                        "muted" => it.bucket == GitHubPriorityBucket::Muted,
                        "all" => true,
                        _ => matches!(
                            it.bucket,
                            GitHubPriorityBucket::P0Critical | GitHubPriorityBucket::P1ActionNeeded
                        ),
                    })
                    .filter(|it| {
                        q_low.is_empty()
                            || it.key.to_ascii_lowercase().contains(&q_low)
                            || it.item.title.to_ascii_lowercase().contains(&q_low)
                            || it.item.author.to_ascii_lowercase().contains(&q_low)
                    })
                    .take(12)
                    .collect();

                if shown.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new("✓ 当前筛选分组已清空！没有被遗漏的高优 PR 或 Issue。")
                                .color(p.success_fg)
                                .size(11.6),
                        )
                        .wrap(),
                    );
                } else {
                    for t in shown {
                        let b_tone = match t.bucket {
                            GitHubPriorityBucket::P0Critical => Tone::Danger,
                            GitHubPriorityBucket::P1ActionNeeded => Tone::Warning,
                            GitHubPriorityBucket::P2FollowUp => Tone::Brand,
                            GitHubPriorityBucket::Muted => Tone::Neutral,
                        };
                        let border_col = match t.bucket {
                            GitHubPriorityBucket::P0Critical => p.danger_fg.gamma_multiply(0.45),
                            GitHubPriorityBucket::P1ActionNeeded => p.warning_fg.gamma_multiply(0.4),
                            _ => p.border,
                        };
                        Frame::NONE
                            .fill(p.input_bg)
                            .corner_radius(CornerRadius::same(9))
                            .stroke(Stroke::new(1.0_f32, border_col))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
                                        pill_badge(ui, p, &format!("{} · {}分", t.bucket.short_tag(), t.score), b_tone);
                                        pill_badge(
                                            ui,
                                            p,
                                            t.item.kind.zh_label(),
                                            if t.item.kind == GitHubItemKind::PullRequest {
                                                Tone::Purple
                                            } else {
                                                Tone::Brand
                                            },
                                        );
                                        pill_badge(
                                            ui,
                                            p,
                                            &t.overlook_risk_label,
                                            if t.ball_in_my_court { Tone::Warning } else { Tone::Neutral },
                                        );
                                    });
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(format!("{} · @{} · 静置 {}h", t.key, t.item.author, t.idle_hours))
                                            .monospace()
                                            .color(p.fg_subtle)
                                            .size(10.2),
                                    );
                                    ui.add_space(4.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(truncate_chars(&t.item.title, 76))
                                                .color(p.fg)
                                                .strong()
                                                .size(11.6),
                                        )
                                        .wrap(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("判定依据：{}", t.reasons.join("；")))
                                                .color(p.fg_muted)
                                                .size(10.6),
                                        )
                                        .wrap(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("建议动作：{}", t.suggested_action))
                                                .color(p.accent_fg)
                                                .size(10.6),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(5.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                                        if btn_primary(ui, p, "→ 派主控处理").clicked() {
                                            let prompt = self.orch.build_github_steward_prompt(t);
                                            self.tab = MainTab::Chat;
                                            self.send_chat_async(prompt, ctx);
                                            self.set_toast(format!("已将 {} 派发给主控接管分析！", t.key));
                                        }
                                        if !t.item.html_url.is_empty() && btn_secondary(ui, p, "↗ 打开").clicked() {
                                            ctx.open_url(egui::OpenUrl::new_tab(&t.item.html_url));
                                        }
                                        if t.bucket != GitHubPriorityBucket::Muted {
                                            if btn_ghost(ui, p, "⏱ 延后24h").clicked() {
                                                let _ = self.orch.snooze_github_item(&t.key, 24);
                                                self.set_toast(format!("已将 {} 延后 24 小时提醒", t.key));
                                            }
                                            if btn_ghost(ui, p, "× 静音").clicked() {
                                                let _ = self.orch.mute_github_item(&t.key, true);
                                                self.set_toast(format!("已永久静音 {}", t.key));
                                            }
                                        } else if btn_ghost(ui, p, "↻ 恢复监控").clicked() {
                                            let _ = self.orch.mute_github_item(&t.key, false);
                                            self.set_toast(format!("已恢复监控 {}", t.key));
                                        }
                                    });
                                });
                            });
                        ui.add_space(6.0);
                    }
                }
            });
        });
    }
}
