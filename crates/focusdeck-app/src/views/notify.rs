//! XyzCode Notification Hub View — Policy & Quiet Hours + In-App Inbox + 14 Open-API Channels.
//! Modular Glacier Porcelain & Seafoam Mint layout with balanced 2-column grid.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, btn_tone, hairline_divider, kpi_tile,
    page_header, pill_badge, studio_text_input, studio_toggle_row, surface_card, truncate_chars,
    Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke};
use focusdeck_core::notify::{all_channel_specs, send_channel_message, NotifyEventKind};
use std::sync::Arc;

impl FocusDeckApp {
    pub(super) fn render_notify_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
    ) {
        let mut pol = self.orch.notify_policy();
        let inbox = self.orch.list_notifications();
        let unread_n = inbox.iter().filter(|n| !n.read).count();
        let channels = self.orch.store.list_notify_channels();
        let enabled_chs = channels.iter().filter(|c| c.enabled).count();
        let gh_actionable = self.orch.github_actionable_count();

        page_header(
            ui,
            p,
            "消息提醒中心",
            "站内实时通知箱 · GitHub PR/Issue 智能防漏雷达 · 免打扰时段 · 14 开放渠道双向推送",
            |ui| {
                if btn_primary(ui, p, "全链路自测").clicked() {
                    let rec = self.orch.dispatch_notification(
                        NotifyEventKind::SystemTest,
                        "XyzCode 提醒链路自测",
                        "站内通知箱、原生桌面弹窗与已启用外部渠道均已按当前策略完成派发。",
                    );
                    self.set_toast(format!(
                        "自测已发出（{}）",
                        rec.delivery_results.join(" / ")
                    ));
                }
                if unread_n > 0 && btn_secondary(ui, p, "全部标记已读").clicked() {
                    let _ = self.orch.mark_all_notifications_read();
                    self.set_toast("已将全部站内通知标记为已读");
                }
            },
        );

        egui::ScrollArea::vertical()
            .id_salt("xyzcode_notify_hub_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Segmented Mode Switcher: Classic Notify Hub | v3.3 GitHub PR/Issue Smart Radar
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let inbox_lbl = if unread_n > 0 {
                        format!("◈ 通知箱 & 14 渠道 ({})", unread_n)
                    } else {
                        "◈ 通知箱 & 14 渠道".into()
                    };
                    if !self.notify_show_github {
                        let _ = btn_accent(ui, p, &inbox_lbl);
                    } else if btn_secondary(ui, p, &inbox_lbl).clicked() {
                        self.notify_show_github = false;
                    }
                    let gh_lbl = if gh_actionable > 0 {
                        format!("◆ GitHub PR/Issue 防漏雷达 ({})", gh_actionable)
                    } else {
                        "◆ GitHub PR/Issue 防漏雷达".into()
                    };
                    if self.notify_show_github {
                        let _ = btn_accent(ui, p, &gh_lbl);
                    } else if btn_secondary(ui, p, &gh_lbl).clicked() {
                        self.notify_show_github = true;
                    }
                });
                ui.add_space(10.0);
                if self.notify_show_github {
                    self.render_github_radar_panel(ui, ctx, p);
                    return;
                }

                // Top 4 KPI Tiles
                ui.columns(4, |cols| {
                    kpi_tile(
                        &mut cols[0],
                        p,
                        "未读站内提醒",
                        &format!("共 {} 条", inbox.len()),
                        &unread_n.to_string(),
                        if unread_n == 0 { "全部已读" } else { "建议及时查看回执" },
                        (unread_n as f32 / 8.0).min(1.0),
                        if unread_n == 0 { Tone::Success } else { Tone::Orange },
                    );
                    kpi_tile(
                        &mut cols[1],
                        p,
                        "已启用外部渠道",
                        &format!("共 {} 个", channels.len()),
                        &enabled_chs.to_string(),
                        "飞书/企微/钉钉/QQ/邮件等",
                        (enabled_chs as f32 / 3.0).min(1.0),
                        Tone::Brand,
                    );
                    let quiet_tag = if pol.quiet_hours_enabled {
                        format!("{:02}:00–{:02}:00", pol.quiet_start_hour, pol.quiet_end_hour)
                    } else {
                        "未开启".into()
                    };
                    kpi_tile(
                        &mut cols[2],
                        p,
                        "免打扰时段",
                        &quiet_tag,
                        if pol.quiet_hours_enabled { "开启" } else { "关闭" },
                        if pol.urgent_bypass_quiet { "高危红线允许穿透" } else { "全量静默" },
                        if pol.quiet_hours_enabled { 0.85 } else { 0.15 },
                        if pol.quiet_hours_enabled { Tone::Purple } else { Tone::Neutral },
                    );
                    kpi_tile(
                        &mut cols[3],
                        p,
                        "原生系统弹窗",
                        "OS Toast",
                        if pol.desktop_popup_enabled { "开启" } else { "静音" },
                        "免打扰期间自动静默入箱",
                        if pol.desktop_popup_enabled { 1.0 } else { 0.0 },
                        if pol.desktop_popup_enabled { Tone::Success } else { Tone::Neutral },
                    );
                });

                ui.add_space(12.0);

                ui.columns(2, |cols| {
                    // ================================================================
                    // LEFT COLUMN: Event Routing & Quiet Hours + In-App Inbox
                    // ================================================================
                    surface_card(&mut cols[0], p, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("提醒路由与免打扰策略").color(p.fg).strong().size(13.6));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                pill_badge(ui, p, "即时落盘生效", Tone::Success);
                            });
                        });
                        ui.add_space(6.0);

                        let mut dirty = false;
                        if studio_toggle_row(ui, p, "系统原生桌面弹窗", "任务待拍板或高危拦截时弹出 Windows Toast 通知", &mut pol.desktop_popup_enabled) {
                            dirty = true;
                        }
                        if studio_toggle_row(ui, p, "待拍板 (L2) 交付提醒", "后台 Worker 验收就绪产生 L2 卡片时推送", &mut pol.on_l2_decision) {
                            dirty = true;
                        }
                        if studio_toggle_row(ui, p, "高危红线拦截强提醒", "命中不可逆删库/越界/测试锁红线时立即告警", &mut pol.on_high_stakes) {
                            dirty = true;
                        }
                        if studio_toggle_row(ui, p, "预算熔断与预言机超时预警", "触发 Token 保险丝或超出 P90 预计耗时触发", &mut pol.on_budget_or_overtime) {
                            dirty = true;
                        }
                        if studio_toggle_row(ui, p, "GitHub PR/Issue 智能防漏提醒", "命中 P0 安全/Review/失败PR 强提醒，P1 聚合为简报", &mut pol.on_github_radar) {
                            dirty = true;
                        }
                        hairline_divider(ui, p);
                        ui.add_space(4.0);
                        if studio_toggle_row(ui, p, "启用夜间免打扰时段", "免打扰期间静默收入站内箱，不弹窗、不外推", &mut pol.quiet_hours_enabled) {
                            dirty = true;
                        }
                        if pol.quiet_hours_enabled {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("免打扰时间段:").color(p.fg_muted).size(11.4));
                                if btn_ghost(ui, p, &format!("起 {:02}:00 ▾", pol.quiet_start_hour)).clicked() {
                                    pol.quiet_start_hour = (pol.quiet_start_hour + 1) % 24;
                                    dirty = true;
                                }
                                ui.label(RichText::new("至").color(p.fg_subtle).size(11.2));
                                if btn_ghost(ui, p, &format!("止 {:02}:00 ▾", pol.quiet_end_hour)).clicked() {
                                    pol.quiet_end_hour = (pol.quiet_end_hour + 1) % 24;
                                    dirty = true;
                                }
                                ui.checkbox(&mut pol.urgent_bypass_quiet, "高危穿透");
                            });
                            ui.add_space(4.0);
                        }
                        if dirty {
                            let _ = self.orch.save_notify_policy(&pol);
                        }
                    });

                    cols[0].add_space(10.0);

                    surface_card(&mut cols[0], p, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("站内通知收件箱").color(p.fg).strong().size(13.6));
                            if unread_n > 0 {
                                pill_badge(ui, p, &format!("{} 未读", unread_n), Tone::Orange);
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if !inbox.is_empty() && btn_ghost(ui, p, "清空").clicked() {
                                    let _ = self.orch.clear_notifications();
                                    self.set_toast("已清空站内通知记录");
                                }
                                let flt_lbl = if self.notify_only_unread { "显示全部" } else { "仅看未读" };
                                if btn_ghost(ui, p, flt_lbl).clicked() {
                                    self.notify_only_unread = !self.notify_only_unread;
                                }
                            });
                        });
                        ui.add_space(6.0);

                        let shown: Vec<_> = inbox
                            .iter()
                            .filter(|n| !self.notify_only_unread || !n.read)
                            .take(14)
                            .collect();
                        if shown.is_empty() {
                            ui.label(
                                RichText::new("暂无通知记录。点击右上角「全链路自测」可立即验证桌面弹窗与推送回执。")
                                    .color(p.fg_subtle)
                                    .size(11.6),
                            );
                        } else {
                            for item in shown {
                                Frame::NONE
                                    .fill(if item.read { p.card_elevated } else { p.card_selected })
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(1.0_f32, if item.read { p.border } else { p.accent }))
                                    .inner_margin(Margin::symmetric(10, 7))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                let k_tone = match item.kind {
                                                    NotifyEventKind::HighStakes | NotifyEventKind::GitHubUrgent => Tone::Danger,
                                                    NotifyEventKind::BudgetOrOvertime => Tone::Warning,
                                                    NotifyEventKind::L2Decision => Tone::Orange,
                                                    NotifyEventKind::TaskDone => Tone::Success,
                                                    NotifyEventKind::GitHubDigest | NotifyEventKind::SystemTest => Tone::Brand,
                                                };
                                                pill_badge(ui, p, item.kind.label_zh(), k_tone);
                                                ui.label(RichText::new(truncate_chars(&item.title, 26)).color(p.fg).strong().size(11.8));
                                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                    let t_short: String = item.created_at.chars().skip(11).take(5).collect();
                                                    ui.label(RichText::new(t_short).monospace().color(p.fg_subtle).size(10.4));
                                                });
                                            });
                                            ui.add_space(3.0);
                                            ui.label(RichText::new(truncate_chars(&item.body, 110)).color(p.fg_muted).size(11.0));
                                            if !item.delivery_results.is_empty() {
                                                ui.label(
                                                    RichText::new(format!("回执：{}", item.delivery_results.join(" · ")))
                                                        .color(p.fg_subtle)
                                                        .size(10.2),
                                                );
                                            }
                                        });
                                    });
                                ui.add_space(5.0);
                            }
                        }
                    });

                    // ================================================================
                    // RIGHT COLUMN: 14 Open-API Channel Builder + Active Channels List
                    // ================================================================
                    let specs = all_channel_specs();
                    surface_card(&mut cols[1], p, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("接入外部提醒渠道 (14 个开放接口)").color(p.fg).strong().size(13.6));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                pill_badge(ui, p, "HMAC 签名", Tone::Brand);
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (i, sp) in specs.iter().enumerate() {
                                let label = if sp.supports_two_way {
                                    format!("{} · 双向", sp.label)
                                } else {
                                    sp.label.to_string()
                                };
                                let resp = if self.ch_spec_idx == i {
                                    btn_accent(ui, p, &label)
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
                        let sp = &specs[self.ch_spec_idx];
                        ui.add_space(8.0);
                        ui.label(RichText::new(sp.hint).color(p.fg_muted).size(11.4));
                        ui.add_space(6.0);
                        ui.label(RichText::new("渠道自定义名称").color(p.fg_muted).size(11.0));
                        studio_text_input(ui, p, &mut self.ch_name, "如：研发飞书告警群", false, f32::INFINITY);
                        ui.add_space(4.0);
                        for (fk, fl, secret) in sp.fields {
                            let val = self.ch_fields.entry((*fk).to_string()).or_default();
                            ui.label(RichText::new(*fl).color(p.fg_muted).size(11.0));
                            studio_text_input(ui, p, val, *fl, *secret, f32::INFINITY);
                            ui.add_space(4.0);
                        }
                        ui.add_space(6.0);
                        if btn_primary(ui, p, "保存并启用渠道").clicked() {
                            let _ = self.orch.save_notify_channel(
                                self.ch_name.clone(),
                                sp.channel_type.into(),
                                self.ch_two_way,
                                self.ch_fields.clone(),
                            );
                            self.set_toast(format!("已保存并启用提醒渠道「{}」", self.ch_name));
                        }
                    });

                    cols[1].add_space(10.0);

                    surface_card(&mut cols[1], p, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("已接入渠道 ({})", channels.len())).color(p.fg).strong().size(13.6));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if enabled_chs > 0 && btn_secondary(ui, p, "广播测试全部渠道").clicked() {
                                    let active_list: Vec<_> = channels.iter().filter(|c| c.enabled).cloned().collect();
                                    let toast = Arc::clone(&self.toast);
                                    let c = ctx.clone();
                                    self.rt.spawn(async move {
                                        let mut ok_n = 0usize;
                                        let total = active_list.len();
                                        for ch in active_list {
                                            if send_channel_message(&ch, "XyzCode 全渠道广播测试", "100% 纯 Rust 通知通道状态正常！").await.is_ok() {
                                                ok_n += 1;
                                            }
                                        }
                                        if let Ok(mut t) = toast.lock() {
                                            *t = Some(format!("全渠道广播完成：{}/{} 送达成功", ok_n, total));
                                        }
                                        c.request_repaint();
                                    });
                                }
                            });
                        });
                        ui.add_space(6.0);
                        if channels.is_empty() {
                            ui.label(RichText::new("尚未接入外部渠道；上方选好平台填完 Webhook 保存即可生效。").color(p.fg_subtle).size(11.4));
                        } else {
                            for ch in channels {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&ch.name).color(p.fg).strong().size(11.8));
                                    pill_badge(ui, p, &ch.channel_type, Tone::Neutral);
                                    pill_badge(
                                        ui,
                                        p,
                                        if ch.enabled { "已启用" } else { "已暂停" },
                                        if ch.enabled { Tone::Success } else { Tone::Warning },
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_tone(ui, p, "删除", Tone::Danger).clicked() {
                                            let _ = self.orch.store.delete_notify_channel(&ch.id);
                                        }
                                        let tog_lbl = if ch.enabled { "暂停" } else { "启用" };
                                        if btn_ghost(ui, p, tog_lbl).clicked() {
                                            let _ = self.orch.toggle_notify_channel_enabled(&ch.id);
                                        }
                                        if btn_secondary(ui, p, "测试").clicked() {
                                            let ch_c = ch.clone();
                                            let toast = Arc::clone(&self.toast);
                                            let c = ctx.clone();
                                            self.rt.spawn(async move {
                                                let r = send_channel_message(&ch_c, "XyzCode 联调测试", "100% 纯 Rust 通知链路正常！").await;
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
                                ui.add_space(4.0);
                            }
                        }
                    });
                });
                ui.add_space(14.0);
            });
    }
}
