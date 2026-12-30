//! L2 Focus Cockpit (Task Oracle Radar + Speculative Next-Move Queue + Pyramid Decisions + F2 Drift Guard)
//! & Workers Review Pool.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, btn_tone, chrome_worker_update_card,
    collapsible_section, empty_state, hairline_divider, kpi_tile, page_header, pill_badge,
    rich_markdown_block, studio_text_input, surface_card, tinted_card, truncate_chars, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Rect, RichText, Sense, Vec2};
use focusdeck_core::oracle::{
    format_eta_range, speculative_combo_presets, MoveCondition, MoveStatus, OracleRiskLevel,
};
use focusdeck_core::types::{ContinueMode, Task, TaskStatus};
use std::sync::{atomic::Ordering, Arc};

impl FocusDeckApp {
    pub(super) fn render_cockpit_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        tasks: &[Task],
        unread_l2: &[focusdeck_core::types::OutboxItem],
        roi: &focusdeck_core::types::RealRoiSummary,
    ) {
        page_header(
            ui,
            p,
            "专注拍板台",
            "核心 L2 交付集中拍板放行 · 零打扰后台并发推进 · 耗时预言与提前出招",
            |_| {},
        );

        let races = self.orch.list_arena_races();
        let lb = self.orch.arena_leaderboard();
        // 3s-throttled background probe for Arena contender git diffs & L2 drift checks (zero per-frame git!)
        let need_probe = (!races.is_empty() || !unread_l2.is_empty())
            && self
                .cockpit_cache_at
                .map(|t| t.elapsed() >= std::time::Duration::from_secs(3))
                .unwrap_or(true);
        if need_probe && !self.cockpit_probe_busy.swap(true, Ordering::SeqCst) {
            self.cockpit_cache_at = Some(std::time::Instant::now());
            let orch = Arc::clone(&self.orch);
            let arena_cache = Arc::clone(&self.cockpit_arena_cache);
            let drift_cache = Arc::clone(&self.cockpit_drift_cache);
            let busy_flag = Arc::clone(&self.cockpit_probe_busy);
            let race_contenders: Vec<focusdeck_core::arena::ArenaContender> = races
                .iter()
                .take(2)
                .flat_map(|r| [r.contender_a.clone(), r.contender_b.clone()])
                .collect();
            let outbox_ids: Vec<String> = unread_l2.iter().map(|it| it.id.clone()).collect();
            let ctx_c = ctx.clone();
            self.rt.spawn_blocking(move || {
                let mut next_arena = std::collections::HashMap::new();
                for c in &race_contenders {
                    next_arena.insert(c.task_id.clone(), orch.inspect_arena_contender(c));
                }
                let mut next_drift = std::collections::HashMap::new();
                for oid in &outbox_ids {
                    if let Some(dr) = orch.check_outbox_drift(oid) {
                        next_drift.insert(oid.clone(), dr);
                    }
                }
                if let Ok(mut ac) = arena_cache.lock() {
                    *ac = next_arena;
                }
                if let Ok(mut dc) = drift_cache.lock() {
                    *dc = next_drift;
                }
                busy_flag.store(false, Ordering::SeqCst);
                ctx_c.request_repaint();
            });
        }
        let arena_snap = self.cockpit_arena_cache.lock().map(|g| g.clone()).unwrap_or_default();
        let drift_snap = self.cockpit_drift_cache.lock().map(|g| g.clone()).unwrap_or_default();

        egui::ScrollArea::vertical().id_salt("amber_cockpit_scroll").show(ui, |ui| {
            ui.columns(4, |cols| {
                kpi_tile(
                    &mut cols[0],
                    p,
                    "待你拍板 (L2)",
                    "<=450字",
                    &unread_l2.len().to_string(),
                    if unread_l2.is_empty() { "当前零打扰" } else { "请优先确认放行" },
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

            ui.add_space(12.0);

            // ================================================================
            // 1. PRIORITY FIRST: L2 STEWARD APPROVAL QUEUE (待你拍板置顶，一眼即达!)
            // ================================================================
            self.render_cockpit_l2_decisions(ui, ctx, p, unread_l2, &drift_snap);

            ui.add_space(10.0);

            // ================================================================
            // 2. COLLAPSIBLE: TASK ORACLE RADAR & SPECULATIVE NEXT-MOVE QUEUE
            // ================================================================
            let cal = self.orch.oracle_calibration();
            let all_moves = self.orch.list_speculative_moves(None);
            let pending_cnt = all_moves.iter().filter(|m| m.status == MoveStatus::Pending).count();
            let oracle_sub = format!(
                "校准 {} 次 · 误差 ±{:.0}s · 命中 {}%{}",
                cal.samples,
                cal.mae_secs,
                cal.accuracy_pct(),
                if pending_cnt > 0 { format!(" · 已预排 {} 招", pending_cnt) } else { String::new() }
            );
            let oracle_default_open = unread_l2.is_empty() || pending_cnt > 0 || !self.oracle_draft_prompt.trim().is_empty();
            collapsible_section(ui, p, "xyz_cockpit_oracle", "任务预言机与提前出招", &oracle_sub, Tone::Brand, oracle_default_open, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("任务预言机与提前出招").color(p.fg).strong().size(13.6));
                    ui.label(
                        RichText::new(format!(
                            "· 校准 {} 次 · 误差 ±{:.0}s · 命中 {}%{}",
                            cal.samples,
                            cal.mae_secs,
                            cal.accuracy_pct(),
                            if pending_cnt > 0 { format!(" · 已预排 {} 招", pending_cnt) } else { String::new() }
                        ))
                        .color(p.fg_subtle)
                        .size(11.4),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let frozen_moves: Vec<_> = all_moves
                            .iter()
                            .filter(|m| m.status == MoveStatus::Frozen)
                            .cloned()
                            .collect();
                        let pending_moves: Vec<_> = all_moves
                            .iter()
                            .filter(|m| m.status == MoveStatus::Pending)
                            .cloned()
                            .collect();
                        let is_frozen = !frozen_moves.is_empty();
                        let lock_lbl = if is_frozen {
                            format!("● 已冻结 {} 招 · 全部解冻", frozen_moves.len())
                        } else if !pending_moves.is_empty() {
                            format!("◎ 冻结全部预排 ({})", pending_moves.len())
                        } else {
                            "◎ 队列空".into()
                        };
                        let lock_btn = if is_frozen {
                            btn_accent(ui, p, &lock_lbl)
                        } else {
                            btn_ghost(ui, p, &lock_lbl)
                        };
                        if lock_btn
                            .on_hover_text("真实冻结 / 解冻数据库中全部待触发预排招式，防止编辑期间误发")
                            .clicked()
                        {
                            if is_frozen {
                                let mut n = 0usize;
                                for fm in &frozen_moves {
                                    if self.orch.unfreeze_speculative_move(&fm.id).unwrap_or(false) {
                                        n += 1;
                                    }
                                }
                                self.set_toast(format!("已真实解冻 {} 条预排招式，恢复自动触发", n));
                            } else if !pending_moves.is_empty() {
                                let mut n = 0usize;
                                let now = chrono::Utc::now().to_rfc3339();
                                for mut pm in pending_moves {
                                    pm.status = MoveStatus::Frozen;
                                    pm.trigger_note = Some("用户主动冻结防误发".into());
                                    pm.updated_at = now.clone();
                                    if self.orch.store.save_speculative_move(&pm).is_ok() {
                                        n += 1;
                                    }
                                }
                                self.set_toast(format!("已真实冻结 {} 条预排招式，解冻前绝不自动触发", n));
                            } else {
                                self.set_toast("当前暂无待执行预排招式");
                            }
                        }
                        if cal.samples > 0 && btn_ghost(ui, p, "重置校准").clicked() {
                            let _ = self.orch.reset_oracle_calibration();
                            self.set_toast("已重置预言机 EWMA 校准基线");
                        }
                    });
                });

                // Pre-Flight Draft Oracle (0 LLM Tokens): forecast ETA/Token/Risk BEFORE dispatching!
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    studio_text_input(
                        ui,
                        p,
                        &mut self.oracle_draft_prompt,
                        "派单前 0-Token 草案预言：输入打算执行的任务，立刻预估 ETA、Token 成本与返工风险...",
                        false,
                        (ui.available_width() - 252.0).max(180.0),
                    );
                    studio_text_input(ui, p, &mut self.oracle_draft_files, "涉及文件(逗号分隔)", false, 130.0);
                    if btn_accent(ui, p, "带入派单").clicked() && !self.oracle_draft_prompt.trim().is_empty() {
                        self.d_prompt = self.oracle_draft_prompt.clone();
                        self.d_files = self.oracle_draft_files.clone();
                        self.show_dispatch_modal = true;
                    }
                    if !self.oracle_draft_prompt.trim().is_empty()
                        && btn_ghost(ui, p, "×").on_hover_text("清空草案预言").clicked()
                    {
                        self.oracle_draft_prompt.clear();
                        self.oracle_draft_files.clear();
                    }
                });
                if self.oracle_draft_prompt.trim().is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("示例速测（点击立刻推演 4 阶段耗时与 3 方案对比）:").color(p.fg_subtle).size(10.6));
                        for (lbl, sample_p, sample_f) in [
                            ("重构调度器并补单测", "全面重构并发调度器并补全单元测试", "scheduler.rs, worker.rs, tests.rs"),
                            ("排查并发死锁 panic", "排查异步锁死锁与 panic 报错根因", "engine.rs, store.rs"),
                            ("审阅 API 安全边界", "安全审查 HTTP 网关路径与凭据脱敏边界", "gateway.rs"),
                        ] {
                            if btn_ghost(ui, p, lbl).clicked() {
                                self.oracle_draft_prompt = sample_p.into();
                                self.oracle_draft_files = sample_f.into();
                            }
                        }
                    });
                } else {
                    let f_list: Vec<String> = self
                        .oracle_draft_files
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let draft_pred = self.orch.predict_draft_oracle(
                        &self.oracle_draft_prompt,
                        &f_list,
                        &[],
                        self.orch.default_compute_spec().profile,
                    );
                    let r_tone = match draft_pred.risk_level {
                        OracleRiskLevel::Low => Tone::Success,
                        OracleRiskLevel::Medium => Tone::Warning,
                        OracleRiskLevel::High => Tone::Danger,
                    };
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(
                            ui,
                            p,
                            &format!("预估 ETA {}", format_eta_range(draft_pred.eta_p50_secs, draft_pred.eta_p90_secs)),
                            Tone::Brand,
                        );
                        pill_badge(
                            ui,
                            p,
                            &format!("一次通过率 {}% · {}", draft_pred.predicted_pass_pct, draft_pred.risk_level.label()),
                            r_tone,
                        );
                        pill_badge(
                            ui,
                            p,
                            &format!("~{:.1}k τ · 可信度 {}%", draft_pred.expected_tau as f64 / 1000.0, draft_pred.confidence_pct),
                            Tone::Neutral,
                        );
                        pill_badge(
                            ui,
                            p,
                            &format!("推荐 {} · {}步", draft_pred.recommended_mode, draft_pred.recommended_steps),
                            Tone::Purple,
                        );
                        if let Some(first_reason) = draft_pred.risk_reasons.first() {
                            ui.label(RichText::new(first_reason).color(p.fg_muted).size(11.0));
                        }
                    });
                    // v2.3: 4-Stage ETA Breakdown Strip
                    if !draft_pred.stage_eta.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("阶段耗时拆解:").color(p.fg_subtle).size(10.6));
                            for (st_lbl, st_sec) in &draft_pred.stage_eta {
                                ui.label(
                                    RichText::new(format!("{} ~{}s", st_lbl, st_sec))
                                        .monospace()
                                        .color(p.fg_muted)
                                        .size(10.6),
                                );
                            }
                        });
                    }
                    // v2.3: 3-Strategy What-If Scenario Comparator Cards!
                    let scenarios = self.orch.compare_oracle_scenarios(&self.oracle_draft_prompt, &f_list, &[]);
                    ui.add_space(6.0);
                    ui.columns(3, |cols| {
                        for (idx, sc) in scenarios.iter().enumerate() {
                            if idx >= 3 { break; }
                            let c_ui = &mut cols[idx];
                            egui::Frame::NONE
                                .fill(if idx == 1 { p.accent_surface } else { p.card_elevated })
                                .corner_radius(CornerRadius::same(9))
                                .stroke(egui::Stroke::new(1.0_f32, if idx == 1 { p.accent_border } else { p.border }))
                                .inner_margin(egui::Margin::symmetric(9, 7))
                                .show(c_ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(sc.label).color(p.fg).strong().size(11.6));
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(RichText::new(sc.badge).color(p.accent_fg).size(9.8));
                                        });
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "ETA ~{}s · {:.1}k τ · 通过 {}%",
                                            sc.eta_p50_secs,
                                            sc.expected_tau as f64 / 1000.0,
                                            sc.pass_pct
                                        ))
                                        .monospace()
                                        .color(p.fg_muted)
                                        .size(10.4),
                                    );
                                    ui.label(RichText::new(sc.note).color(p.fg_subtle).size(10.2));
                                    ui.add_space(3.0);
                                    if btn_ghost(ui, p, "按此策略派单").clicked() {
                                        self.d_prompt = self.oracle_draft_prompt.clone();
                                        self.d_files = self.oracle_draft_files.clone();
                                        self.d_compute_profile = sc.compute_profile;
                                        self.d_flagship = sc.flagship;
                                        let _ = self.orch.set_active_role_mode(&draft_pred.recommended_mode);
                                        let _ = self.orch.set_max_agent_steps(draft_pred.recommended_steps);
                                        self.show_dispatch_modal = true;
                                        self.set_toast(format!(
                                            "已按「{}」带入派单（推荐 {} 模式 · {} 步上限）",
                                            sc.label, draft_pred.recommended_mode, draft_pred.recommended_steps
                                        ));
                                    }
                                });
                        }
                    });
                }

                // v2.3: Calibration Error Trend Sparkline (when historical samples exist)
                if !cal.recent_errors.is_empty() {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("校准偏差趋势 (实际-预估):").color(p.fg_subtle).size(10.4));
                        let sp_w = 132.0_f32;
                        let sp_h = 20.0_f32;
                        let (sr, _) = ui.allocate_exact_size(Vec2::new(sp_w, sp_h), Sense::hover());
                        let pnt = ui.painter();
                        pnt.rect_filled(sr, CornerRadius::same(4), p.input_bg);
                        let mid_y = sr.center().y;
                        pnt.line_segment([egui::pos2(sr.left() + 2.0, mid_y), egui::pos2(sr.right() - 2.0, mid_y)], egui::Stroke::new(1.0_f32, p.divider));
                        let n = cal.recent_errors.len();
                        let max_abs = cal.recent_errors.iter().map(|e| e.abs()).max().unwrap_or(10).max(10) as f32;
                        let mut pts = Vec::with_capacity(n);
                        for (i, &err) in cal.recent_errors.iter().enumerate() {
                            let x = if n <= 1 { sr.center().x } else { sr.left() + 6.0 + (sp_w - 12.0) * (i as f32 / (n - 1) as f32) };
                            let y = mid_y - ((err as f32 / max_abs) * (sp_h * 0.42));
                            pts.push(egui::pos2(x, y));
                        }
                        if pts.len() >= 2 {
                            pnt.add(egui::Shape::line(pts.clone(), egui::Stroke::new(1.5_f32, p.accent)));
                        }
                        for pt in pts {
                            pnt.circle_filled(pt, 2.0, p.accent);
                        }
                    });
                }

                // Active / Recent Worker Oracle Predictions
                let active_or_recent: Vec<&Task> = tasks.iter().take(4).collect();
                if !active_or_recent.is_empty() {
                    ui.add_space(8.0);
                    for t in active_or_recent {
                        let pred = self.orch.predict_task_oracle(t);
                        let risk_tone = match pred.risk_level {
                            OracleRiskLevel::Low => Tone::Success,
                            OracleRiskLevel::Medium => Tone::Warning,
                            OracleRiskLevel::High => Tone::Danger,
                        };
                        let q_for_t = all_moves
                            .iter()
                            .filter(|m| m.target_id == t.id && m.status == MoveStatus::Pending)
                            .count();
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(truncate_chars(&t.title, 20)).color(p.fg).strong().size(12.0));
                            pill_badge(
                                ui,
                                p,
                                &format!("ETA {}", format_eta_range(pred.remaining_p50_secs, pred.remaining_p90_secs)),
                                if pred.overtime_alert { Tone::Danger } else { Tone::Neutral },
                            );
                            pill_badge(
                                ui,
                                p,
                                &format!("通过率 {}% · {}", pred.predicted_pass_pct, pred.risk_level.label()),
                                risk_tone,
                            );
                            if q_for_t > 0 {
                                pill_badge(ui, p, &format!("预排 {} 招", q_for_t), Tone::Purple);
                            }
                            ui.label(RichText::new(&pred.expected_outcome).color(p.fg_muted).size(11.0));
                        });
                        // Sleek ETA progress bar
                        let bw = ui.available_width().max(120.0);
                        let (r, _) = ui.allocate_exact_size(Vec2::new(bw, 4.0), Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(2), p.input_bg);
                        let fw = (bw * (pred.progress_pct as f32 / 100.0)).clamp(6.0, bw);
                        let bar_c = match pred.risk_level {
                            OracleRiskLevel::Low => p.success,
                            OracleRiskLevel::Medium => p.warning,
                            OracleRiskLevel::High => p.danger,
                        };
                        ui.painter().rect_filled(Rect::from_min_size(r.min, Vec2::new(fw, 4.0)), CornerRadius::same(2), bar_c);
                        ui.add_space(5.0);
                    }
                }

                ui.add_space(8.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);

                // Pre-Queue Turn +1 / +2 Composer (with conditional branch gate + Context Bank `#` chips!)
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("目标会话:").color(p.fg_muted).size(11.4));
                    let target_lbl = if self.oracle_target_id == "coordinator" {
                        "常驻主线 (Steward)".into()
                    } else {
                        tasks
                            .iter()
                            .find(|t| t.id == self.oracle_target_id)
                            .map(|t| format!("Worker: {}", truncate_chars(&t.title, 14)))
                            .unwrap_or_else(|| self.oracle_target_id.clone())
                    };
                    egui::ComboBox::from_id_salt("oracle_target_combo")
                        .width(150.0)
                        .selected_text(RichText::new(target_lbl).color(p.fg).size(11.4))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.oracle_target_id, "coordinator".into(), "常驻主线 (Steward)");
                            for t in tasks.iter().take(12) {
                                ui.selectable_value(&mut self.oracle_target_id, t.id.clone(), format!("Worker: {}", truncate_chars(&t.title, 18)));
                            }
                        });

                    ui.add_space(12.0);
                    ui.label(RichText::new("触发闸门:").color(p.fg_muted).size(11.4));
                    ui.add_space(4.0);
                    for cond in MoveCondition::all() {
                        let sel = self.oracle_move_cond == cond;
                        let r = if sel { btn_primary(ui, p, cond.short_tag()) } else { btn_ghost(ui, p, cond.short_tag()) };
                        if r.on_hover_text(cond.label()).clicked() {
                            self.oracle_move_cond = cond;
                        }
                    }
                });
                ui.add_space(6.0);
                let target_pending_cnt = all_moves
                    .iter()
                    .filter(|m| {
                        m.target_id == self.oracle_target_id
                            && matches!(m.status, MoveStatus::Pending | MoveStatus::Frozen)
                    })
                    .count();
                ui.horizontal(|ui| {
                    let reserve_w = if target_pending_cnt > 0 { 196.0 } else { 128.0 };
                    studio_text_input(
                        ui,
                        p,
                        &mut self.oracle_move_prompt,
                        "不等本轮结束，提前输入第 N+1 / N+2 轮指令（本轮绿灯自动连招或失败切 B 方案）...",
                        false,
                        (ui.available_width() - reserve_w).max(160.0),
                    );
                    let ready = !self.oracle_move_prompt.trim().is_empty();
                    if btn_primary(ui, p, "+ 提前出招").clicked() && ready {
                        let prompt = std::mem::take(&mut self.oracle_move_prompt);
                        match self.orch.enqueue_speculative_move(&self.oracle_target_id, self.oracle_move_cond, &prompt) {
                            Ok(mv) => self.set_toast(format!("已预排 Step +{} ({})", mv.step_order, mv.condition.label())),
                            Err(e) => self.set_toast(format!("预排失败: {}", e)),
                        }
                    }
                    if target_pending_cnt > 0
                        && btn_ghost(ui, p, "存银行")
                            .on_hover_text("将当前目标会话的预排队列一键打包为上下文银行连招资产")
                            .clicked()
                    {
                        match self.orch.save_speculative_queue_to_bank(&self.oracle_target_id, "") {
                            Ok(e) => self.set_toast(format!("已将预排连招打包存入银行 #{}", e.shortcut)),
                            Err(e) => self.set_toast(e),
                        }
                    }
                });
                // One-Click Multi-Step Speculative Combo Presets (Step +1 -> Step +2)
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("一键多步连招模板:").color(p.fg_subtle).size(10.6));
                    for preset in speculative_combo_presets() {
                        if btn_secondary(ui, p, preset.title)
                            .on_hover_text(preset.subtitle)
                            .clicked()
                        {
                            let mut added = 0;
                            for (cond, ptxt) in preset.steps {
                                if self
                                    .orch
                                    .enqueue_speculative_move(&self.oracle_target_id, *cond, ptxt)
                                    .is_ok()
                                {
                                    added += 1;
                                }
                            }
                            self.set_toast(format!("已一键排入 {} 步连招「{}」", added, preset.title));
                        }
                    }
                });

                // Quick-fill from top Context Bank shortcuts
                let top_bank = self.orch.search_bank_entries("", 4);
                if !top_bank.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("引用上下文银行:").color(p.fg_subtle).size(10.6));
                        for b in top_bank {
                            if btn_ghost(ui, p, &format!("#{}", b.shortcut))
                                .on_hover_text(&b.content)
                                .clicked()
                            {
                                if !self.oracle_move_prompt.trim().is_empty() {
                                    self.oracle_move_prompt.push(' ');
                                }
                                self.oracle_move_prompt.push_str(&b.content);
                            }
                        }
                    });
                }

                // Queued Speculative Moves Display
                let active_moves: Vec<_> = all_moves
                    .iter()
                    .filter(|m| matches!(m.status, MoveStatus::Pending | MoveStatus::Frozen))
                    .take(6)
                    .collect();
                if !active_moves.is_empty() {
                    ui.add_space(8.0);
                    for mv in active_moves {
                        ui.horizontal(|ui| {
                            let c_tone = match mv.condition {
                                MoveCondition::OnSuccess => Tone::Success,
                                MoveCondition::OnFailFallback => Tone::Warning,
                                MoveCondition::DraftHold => Tone::Brand,
                            };
                            pill_badge(ui, p, &format!("Step +{}", mv.step_order), Tone::Neutral);
                            pill_badge(ui, p, mv.condition.short_tag(), c_tone);
                            if mv.status == MoveStatus::Frozen {
                                pill_badge(ui, p, "熔断冻结", Tone::Danger);
                            }
                            ui.label(RichText::new(truncate_chars(&mv.prompt, 48)).color(p.fg).size(11.6));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "撤回").clicked() {
                                    let _ = self.orch.cancel_speculative_move(&mv.id);
                                    self.set_toast("已撤回预排招式");
                                }
                                if mv.status == MoveStatus::Frozen && btn_secondary(ui, p, "解冻").clicked() {
                                    let _ = self.orch.unfreeze_speculative_move(&mv.id);
                                    self.set_toast("已解冻并恢复待触发状态");
                                }
                                if mv.status == MoveStatus::Pending && mv.step_order > 1 && btn_ghost(ui, p, "置顶").clicked() {
                                    let _ = self.orch.promote_speculative_move_first(&mv.id);
                                    self.set_toast("已将此招提升至 Step +1 优先执行");
                                }
                                if mv.status == MoveStatus::Pending && btn_secondary(ui, p, "立即执行").clicked() {
                                    let p_txt = mv.prompt.clone();
                                    let _ = self.orch.cancel_speculative_move(&mv.id);
                                    if mv.target_id == "coordinator" {
                                        self.tab = MainTab::Chat;
                                        self.send_chat_async(p_txt, ctx);
                                        self.set_toast("已将预排招式直发主线执行！");
                                    } else {
                                        self.chat_input = p_txt;
                                        self.tab = MainTab::Chat;
                                        self.set_toast("已载入对话栏等待发出");
                                    }
                                }
                            });
                        });
                        ui.add_space(3.0);
                    }
                }
            });

            ui.add_space(10.0);

            // ================================================================
            // 3. COLLAPSIBLE: MULTI-MODEL ARENA + BOOMERANG PIPELINE LAUNCHER
            // ================================================================
            let arena_sub = format!("{} 场双模型赛马 · 接力棒流水线", races.len());
            let arena_default_open = !races.is_empty();
            collapsible_section(ui, p, "xyz_cockpit_arena", "多模型同题赛马 Arena & 接力棒", &arena_sub, Tone::Purple, arena_default_open, |ui| {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, p, &format!("{} 场赛马", races.len()), Tone::Brand);
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_accent(ui, p, "+ 发起新赛马").clicked() {
                            self.d_arena_mode = true;
                            self.show_dispatch_modal = true;
                        }
                    });
                });
                ui.add_space(6.0);
                // Quick Boomerang Pipeline Launcher (full-width goal input + cohesive 3-preset row below!)
                studio_text_input(
                    ui,
                    p,
                    &mut self.boomerang_goal,
                    "输入目标一键启动 Boomerang 接力流水线（每棒独立权限锁 + 零污染交接）...",
                    false,
                    ui.available_width().max(200.0),
                );
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new("快捷接力预设：").color(p.fg_subtle).size(11.4));
                    for (pid, lbl) in [
                        ("arch_code_review", "Arch → Code → Rev"),
                        ("debug_fix_review", "Debug → Code → Rev"),
                        ("tdd_code_review", "TDD → Code → Rev"),
                    ] {
                        if btn_secondary(ui, p, lbl).clicked() {
                            let goal = std::mem::take(&mut self.boomerang_goal);
                            match self.orch.start_boomerang_pipeline(pid, &goal) {
                                Ok(pipe) => {
                                    self.tab = MainTab::Chat;
                                    self.set_toast(format!("已启动 Boomerang 流水线「{}」", pipe.name));
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });

                if !races.is_empty() {
                    ui.add_space(8.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    for race in races.iter().take(2) {
                        let fallback_m = |c: &focusdeck_core::arena::ArenaContender| {
                            arena_snap.get(&c.task_id).cloned().unwrap_or_else(|| {
                                focusdeck_core::arena::ArenaLiveMetrics {
                                    status: TaskStatus::Running,
                                    weighted_tau: 0,
                                    changed_files: 0,
                                    additions: 0,
                                    deletions: 0,
                                    summary: "后台正在统计 Worktree 改动...".into(),
                                }
                            })
                        };
                        let ma = fallback_m(&race.contender_a);
                        let mb = fallback_m(&race.contender_b);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&race.title).color(p.fg).strong().size(12.2));
                            if let Some(ref w) = race.winner_slot {
                                pill_badge(ui, p, &format!("胜者 {}", w), Tone::Success);
                            } else {
                                pill_badge(ui, p, "双 Worktree 对比中", Tone::Orange);
                            }
                        });
                        ui.add_space(4.0);
                        ui.columns(2, |cols| {
                            for (idx, (cont, met)) in [(&race.contender_a, &ma), (&race.contender_b, &mb)].into_iter().enumerate() {
                                let is_win = race.winner_slot.as_deref() == Some(cont.slot_label.as_str());
                                tinted_card(&mut cols[idx], p, if is_win { Tone::Success } else { Tone::Neutral }, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        pill_badge(ui, p, &format!("槽位 {}", cont.slot_label), Tone::Brand);
                                        ui.label(RichText::new(&cont.model_label).color(p.fg).strong().size(11.6));
                                        pill_badge(ui, p, met.status.as_str(), Tone::Neutral);
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "改动 {} 文件 (+{} -{}) · 成本 {} τ",
                                            met.changed_files, met.additions, met.deletions, met.weighted_tau
                                        ))
                                        .monospace()
                                        .color(p.fg_muted)
                                        .size(10.8),
                                    );
                                    if !met.summary.is_empty() {
                                        ui.label(RichText::new(truncate_chars(&met.summary, 70)).color(p.fg_subtle).size(10.6));
                                    }
                                    if race.winner_slot.is_none() {
                                        ui.add_space(4.0);
                                        if btn_primary(ui, p, &format!("采纳胜者 {} 并清理另一分支", cont.slot_label)).clicked() {
                                            let rid = race.id.clone();
                                            let slot = cont.slot_label.clone();
                                            self.spawn_bg_io(
                                                ctx,
                                                Some(format!("正在合并胜者槽位 {} 并清理另一分支...", slot)),
                                                true,
                                                move |orch| {
                                                    Some(match orch.adopt_arena_winner(&rid, &slot) {
                                                        Ok(msg) => msg,
                                                        Err(e) => format!("采纳胜者失败: {}", e),
                                                    })
                                                },
                                            );
                                        }
                                    }
                                });
                            }
                        });
                        ui.add_space(6.0);
                    }
                }

                if !lb.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("本仓模型排行榜:").color(p.fg_muted).strong().size(11.0));
                        for stat in lb.iter().take(4) {
                            pill_badge(
                                ui,
                                p,
                                &format!("{} · 胜率 {}% ({}/{}) · 均 {}τ", stat.model_label, stat.win_rate_pct(), stat.wins, stat.races, stat.avg_tau()),
                                Tone::Success,
                            );
                        }
                    });
                }
            });
            ui.add_space(24.0);
        });
    }

    fn render_cockpit_l2_decisions(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        unread_l2: &[focusdeck_core::types::OutboxItem],
        drift_snap: &std::collections::HashMap<String, focusdeck_core::types::WorkspaceDriftReport>,
    ) {
        if unread_l2.is_empty() {
            surface_card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, p, "✓ 零打扰", Tone::Success);
                    ui.label(
                        RichText::new("当前无待拍板 L2 交付卡；常驻管家在后台静默推进，完成后自动汇入此处等你拍板。")
                            .color(p.fg_muted)
                            .size(12.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "+ 派发任务").clicked() {
                            self.show_dispatch_modal = true;
                        }
                    });
                });
            });
            return;
        }

        for item in unread_l2 {
            ui.push_id(&item.id, |ui| {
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
                        "预算熔断"
                    } else if item.kind == "l5_proposal" {
                        "L5 自进化"
                    } else {
                        "待拍板"
                    };
                    pill_badge(ui, p, label, tone);
                    ui.label(RichText::new(&item.title).color(p.fg).strong().size(14.0));
                });
                if let Some(ref d) = item.diagnosis {
                    ui.add_space(6.0);
                    tinted_card(ui, p, Tone::Danger, |ui| {
                        ui.label(
                            RichText::new(format!("#{:02} · {} — {}", d.code, d.layer.label(), d.title))
                                .color(p.danger_fg)
                                .strong()
                                .size(12.0),
                        );
                        ui.label(RichText::new(&d.one_click_cure).color(p.fg_muted).size(11.8));
                    });
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt(format!("l2_summary_scroll_{}", item.id))
                    .max_height(190.0)
                    .show(ui, |ui| {
                        rich_markdown_block(ui, p, &item.summary);
                    });

                // F2 (FIG. 03): Live Workspace Drift Guard (W@v1 -> W@v2) & Dual Continuation Semantics
                if let Some(dr) = drift_snap.get(&item.id) {
                    if dr.drifted {
                        ui.add_space(8.0);
                        tinted_card(ui, p, Tone::Orange, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(ui, p, "文件漂移 W@v1 -> W@v2", Tone::Orange);
                                ui.label(
                                    RichText::new(format!(
                                        "暂停期间主干已变更 {} 个文件（{}），请选择续跑方式：",
                                        dr.changed_files.len(),
                                        dr.changed_files.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                                    ))
                                    .color(p.fg)
                                    .size(11.6),
                                );
                            });
                            ui.add_space(6.0);
                            let note_c = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                            ui.horizontal_wrapped(|ui| {
                                if btn_secondary(ui, p, "隔离分支续跑 (W@v1)")
                                    .on_hover_text("在 W@v1 隔离 Worktree 跑完再合并，绝不覆盖主干 W@v2 新改动")
                                    .clicked()
                                {
                                    match self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::ResumeIsolatedV1, &note_c) {
                                        Ok(m) => {
                                            self.set_toast(m);
                                            self.bg_refresh_needed.store(true, Ordering::SeqCst);
                                        }
                                        Err(e) => self.set_toast(format!("续跑失败: {}", e)),
                                    }
                                }
                                if btn_primary(ui, p, "重接最新主干 (W@v2)")
                                    .on_hover_text("基于最新主干 W@v2 启动干净续跑，并自动注入 v1->v2 外部变更摘要")
                                    .clicked()
                                {
                                    match self.orch.continue_outbox_with_semantics(&item.id, ContinueMode::AttachLatestV2, &note_c) {
                                        Ok(m) => {
                                            self.set_toast(m);
                                            self.bg_refresh_needed.store(true, Ordering::SeqCst);
                                        }
                                        Err(e) => self.set_toast(format!("续跑失败: {}", e)),
                                    }
                                }
                            });
                        });
                    }
                }
                ui.add_space(8.0);

                let mut note = self.outbox_notes.get(&item.id).cloned().unwrap_or_default();
                let is_l5 = item.kind == "l5_proposal";
                let approve_lbl = if is_l5 {
                    "采纳提案"
                } else if item.high_stakes_blocked {
                    "确认安全放行并执行"
                } else {
                    "拍板放行"
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                    studio_text_input(ui, p, &mut note, "可选补充意见或返工指示...", false, 260.0);
                    if btn_primary(ui, p, approve_lbl).clicked() {
                        let oid = item.id.clone();
                        let n_clone = note.clone();
                        if item.high_stakes_blocked {
                            match self.orch.act_outbox(&oid, "approve", &n_clone) {
                                Ok(m) => {
                                    self.set_toast(m);
                                    self.bg_refresh_needed.store(true, Ordering::SeqCst);
                                }
                                Err(e) => self.set_toast(format!("放行失败: {}", e)),
                            }
                        } else {
                            self.spawn_bg_io(
                                ctx,
                                Some("正在执行拍板放行与分支合并检查...".into()),
                                true,
                                move |orch| {
                                    Some(match orch.act_outbox(&oid, "approve", &n_clone) {
                                        Ok(m) => m,
                                        Err(e) => format!("拍板失败: {}", e),
                                    })
                                },
                            );
                        }
                    }
                    if item.budget_fuse_tripped {
                        if let Some(ref tid) = item.task_id {
                            if btn_accent(ui, p, "扩容 +150k 续跑").clicked() {
                                match self.orch.grant_budget(tid, 150_000) {
                                    Ok(m) => {
                                        let _ = self.orch.act_outbox(&item.id, "dismiss", "已扩容续跑");
                                        self.set_toast(m);
                                    }
                                    Err(e) => self.set_toast(format!("扩容失败: {}", e)),
                                }
                            }
                        }
                    }
                    if !is_l5 && !item.high_stakes_blocked && btn_tone(ui, p, "打回返工", Tone::Orange).clicked() {
                        let reason = if note.trim().is_empty() { "按验真清单打回" } else { note.trim() };
                        match self.orch.act_outbox(&item.id, "rework", reason) {
                            Ok(m) => self.set_toast(m),
                            Err(e) => self.set_toast(format!("打回返工失败: {}", e)),
                        }
                    }
                    let dismiss_lbl = if is_l5 { "驳回提案" } else { "忽略止损" };
                    if btn_ghost(ui, p, dismiss_lbl).clicked() {
                        match self.orch.act_outbox(&item.id, "dismiss", &note) {
                            Ok(m) => {
                                self.set_toast(m);
                                self.bg_refresh_needed.store(true, Ordering::SeqCst);
                            }
                            Err(e) => self.set_toast(format!("操作失败: {}", e)),
                        }
                    }
                });
                self.outbox_notes.insert(item.id.clone(), note);
                });
            });
            ui.add_space(8.0);
        }
    }

    pub(super) fn render_workers_view(&mut self, ui: &mut egui::Ui, p: &Palette, tasks: &[Task]) {
        page_header(
            ui,
            p,
            "后台任务池 · 并发隔离与预言机 ETA",
            "实时展示每个隔离 Worker 的预估耗时区间、一次通过率与预排后招队列",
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
                let pred = self.orch.predict_task_oracle(t);
                let q_moves = self.orch.list_speculative_moves(Some(&t.id));
                let q_pending = q_moves.iter().filter(|m| m.status == MoveStatus::Pending).count();
                let meta = format!(
                    "{} · ETA {} · 通过预估 {}% · 预排 {} 招 · {} / {} τ",
                    t.routed_model,
                    format_eta_range(pred.remaining_p50_secs, pred.remaining_p90_secs),
                    pred.predicted_pass_pct,
                    q_pending,
                    t.token_ledger.weighted_tau,
                    t.token_cap_tau
                );
                chrome_worker_update_card(
                    ui,
                    p,
                    &t.title,
                    &meta,
                    if t.last_summary.is_empty() { &pred.expected_outcome } else { &t.last_summary },
                    st_col,
                );
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if t.status.is_active()
                            && btn_tone(ui, p, "中止", Tone::Danger)
                                .on_hover_text("安全中止该后台隔离 Worker")
                                .clicked()
                        {
                            if self.orch.cancel_worker_task(&t.id) {
                                self.set_toast(format!("已发送中止信号给后台任务「{}」", t.title));
                            } else {
                                self.set_toast("该任务未处于可中止运行态");
                            }
                        }
                        if btn_ghost(ui, p, "+ 为此会话预排下招").clicked() {
                            self.oracle_target_id = t.id.clone();
                            self.tab = MainTab::Cockpit;
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });
    }
}
