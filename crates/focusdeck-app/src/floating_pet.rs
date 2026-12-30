//! Bottom-Right Floating Electronic Egg Pet (Toggleable True OS Desktop Overlay & Window Corner Mode).
//!
//! - `FloatingPetMode::DesktopCorner`: Spawns a frameless, transparent, always-on-top native OS window
//!   pinned to the bottom-right corner of the desktop so the collectible egg accompanies you even when
//!   working in other apps. Draggable anywhere, clickable to pet (+2 XP), hover to Hatch / Open Hall / Close (`×`).
//! - `FloatingPetMode::WindowCorner`: Floats cleanly at the bottom-right corner inside XyzCode.
//! - `FloatingPetMode::Off`: Completely hidden (re-enable anytime from Sidebar or Pet Hall).

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, egg_craft_badge, hairline_divider,
    paint_pet_overlays, paint_species_creature_tiered, paint_sunlit_meadow, pill_badge,
    studio_text_input, truncate_chars, Tone,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
    ViewportBuilder, ViewportCommand, ViewportId,
};
use focusdeck_core::companion::{CompanionAction, EvolutionStage, FloatingPetMode};
use focusdeck_core::pet_retention::PetAccessory;
use focusdeck_core::types::OutboxItem;
use std::sync::atomic::Ordering;

impl FocusDeckApp {
    /// Renders the bottom-right floating electronic egg pet according to `CompanionState::floating_mode`.
    /// P2-8: Includes a toggleable micro-command drawer for 1-click desktop L2 approval & `/side` quick-ask!
    pub(crate) fn render_floating_desktop_egg(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        active_workers: usize,
        unread_l2: &[OutboxItem],
    ) {
        let unread_l2_count = unread_l2.len();
        let st = self.frame_cache.comp_state.clone();
        let mode = if self.snapshot_force_floating_overlay {
            FloatingPetMode::WindowCorner
        } else if self.snapshot_out.is_some() {
            // Avoid spawning secondary OS viewports during headless/main-window snapshot capture
            return;
        } else {
            st.floating_mode
        };

        if mode == FloatingPetMode::Off {
            return;
        }

        let is_busy = self.orch.coordinator_busy.load(Ordering::SeqCst);
        let time_secs = ctx.input(|i| i.time);

        let (live_action, live_bubble, show_heart, evolve_flash, focus_rem) = self
            .orch
            .companion_rt
            .lock()
            .map(|rt| {
                let now = std::time::Instant::now();
                let mut act = rt.current_action(is_busy);
                if act == CompanionAction::Idle && unread_l2_count > 0 {
                    act = CompanionAction::NeedsApproval;
                }
                (
                    act,
                    rt.current_bubble().map(String::from),
                    rt.heart_pop_until.map(|t| now < t).unwrap_or(false),
                    rt.evolve_flash_until.map(|t| now < t).unwrap_or(false),
                    rt.focus_remaining_secs(),
                )
            })
            .unwrap_or((CompanionAction::Idle, None, false, false, None));

        // Lightweight repaint scheduling: smooth when animating, ultra-low-power when idle!
        if is_busy || show_heart || evolve_flash || active_workers > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(66));
        } else if focus_rem.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(900));
        }

        match mode {
            FloatingPetMode::Off => {}
            FloatingPetMode::WindowCorner => {
                egui::Area::new(egui::Id::new("xyzcode_window_floating_egg"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        self.render_floating_egg_pod_ui(
                            ui,
                            ctx,
                            p,
                            &st,
                            live_action,
                            live_bubble.as_deref(),
                            show_heart,
                            evolve_flash,
                            focus_rem,
                            active_workers,
                            unread_l2,
                            time_secs,
                            false,
                        );
                    });
            }
            FloatingPetMode::DesktopCorner => {
                // Anchor to bottom-right of user's primary desktop monitor (leaves comfortable margin above taskbar)
                let mon = ctx
                    .input(|i| i.viewport().monitor_size)
                    .unwrap_or(Vec2::new(1920.0, 1080.0));
                let pod_size = if self.floating_pet_expanded {
                    Vec2::new(258.0, 328.0)
                } else if unread_l2_count > 0 {
                    Vec2::new(222.0, 224.0)
                } else {
                    Vec2::new(166.0, 188.0)
                };
                let init_pos = Pos2::new((mon.x - pod_size.x - 24.0).max(20.0), (mon.y - pod_size.y - 68.0).max(20.0));

                let vp_id = ViewportId::from_hash_of("xyzcode_desktop_floating_egg_vp");
                let builder = ViewportBuilder::default()
                    .with_title("XyzCode 电子宠物")
                    .with_inner_size(pod_size)
                    .with_position(init_pos)
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_always_on_top()
                    .with_taskbar(false)
                    .with_resizable(false);

                ctx.show_viewport_immediate(vp_id, builder, |vp_ctx, _class| {
                    if vp_ctx.input(|i| i.viewport().close_requested()) {
                        let _ = self.orch.set_floating_pet_mode(FloatingPetMode::Off);
                        return;
                    }
                    // Resize live OS floating window whenever micro-command drawer expands/collapses!
                    let size_key = egui::Id::new("xyzcode_float_pet_last_size");
                    let prev_sz = vp_ctx.data(|d| d.get_temp::<Vec2>(size_key));
                    if prev_sz != Some(pod_size) {
                        vp_ctx.data_mut(|d| d.insert_temp(size_key, pod_size));
                        vp_ctx.send_viewport_cmd(ViewportCommand::InnerSize(pod_size));
                    }
                    egui::CentralPanel::default()
                        .frame(Frame::NONE.fill(Color32::TRANSPARENT).inner_margin(Margin::same(6)))
                        .show(vp_ctx, |ui| {
                            let drag_started = self.render_floating_egg_pod_ui(
                                ui,
                                ctx,
                                p,
                                &st,
                                live_action,
                                live_bubble.as_deref(),
                                show_heart,
                                evolve_flash,
                                focus_rem,
                                active_workers,
                                unread_l2,
                                time_secs,
                                true,
                            );
                            if drag_started {
                                vp_ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                            }
                        });
                });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_floating_egg_pod_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        st: &focusdeck_core::companion::CompanionState,
        action: CompanionAction,
        bubble: Option<&str>,
        show_heart: bool,
        evolve_flash: bool,
        focus_rem: Option<u64>,
        active_workers: usize,
        unread_l2: &[OutboxItem],
        time_secs: f64,
        is_desktop_vp: bool,
    ) -> bool {
        let unread_l2_count = unread_l2.len();
        let sp = st.current_species();
        let stage = st.stage();
        let prog = st.stage_progress();
        let mut start_drag = false;

        // Sleek frosted porcelain / obsidian floating electronic pet capsule
        let pod_bg = if p.is_dark {
            Color32::from_rgba_unmultiplied(18, 25, 33, 244)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 248)
        };
        let pod_border = if evolve_flash {
            p.accent
        } else if unread_l2_count > 0 {
            p.orange
        } else {
            p.border_strong
        };
        let pod_w = if self.floating_pet_expanded { 226.0 } else { 134.0 };

        // v3.5: Desktop Steward Radar Callout Bubble above the floating egg when L2 items await approval!
        if unread_l2_count > 0 && !self.floating_pet_expanded {
            let has_high_stakes = unread_l2.iter().any(|it| it.high_stakes_blocked);
            let callout_bg = if has_high_stakes { p.danger_surface } else { p.card };
            let callout_border = if has_high_stakes { p.danger } else { p.orange };
            let callout_fg = if has_high_stakes { p.danger_fg } else { p.fg };
            let radar_txt = if has_high_stakes {
                let t = unread_l2
                    .iter()
                    .find(|it| it.high_stakes_blocked)
                    .map(|it| truncate_chars(&it.title, 14))
                    .unwrap_or_default();
                format!("● 高危待批：{} →", t)
            } else {
                format!("● 管家来报：{} 项等你拍板 →", unread_l2_count)
            };
            let callout = Frame::NONE
                .fill(callout_bg)
                .corner_radius(CornerRadius::same(11))
                .stroke(Stroke::new(1.1_f32, callout_border))
                .inner_margin(Margin::symmetric(9, 5))
                .show(ui, |ui| {
                    ui.set_width(196.0);
                    ui.add(
                        egui::Label::new(RichText::new(&radar_txt).color(callout_fg).strong().size(10.6))
                            .truncate(),
                    );
                });
            let c_resp = callout
                .response
                .interact(Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("点击立即打开「专注拍板台」查看改动 Diff 并拍板");
            if c_resp.clicked() {
                self.tab = MainTab::Cockpit;
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            ui.add_space(4.0);
        }

        Frame::NONE
            .fill(pod_bg)
            .corner_radius(CornerRadius::same(18))
            .stroke(Stroke::new(1.2_f32, pod_border))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(pod_w);
                // Top micro-bar: status dot + drag handle + instant `×` close button!
                ui.horizontal(|ui| {
                    let dot_col = if unread_l2_count > 0 {
                        p.orange
                    } else if action == CompanionAction::Idle {
                        p.success
                    } else {
                        p.accent
                    };
                    let (dr, drag_r) = ui.allocate_exact_size(Vec2::new(82.0, 16.0), Sense::drag());
                    ui.painter().circle_filled(Pos2::new(dr.left() + 5.0, dr.center().y), 3.2, dot_col);
                    let cap_txt = if let Some(rem) = focus_rem {
                        format!("专注 {:02}:{:02}", rem / 60, rem % 60)
                    } else if unread_l2_count > 0 {
                        format!("待拍板 {}", unread_l2_count)
                    } else {
                        truncate_chars(&sp.name, 6)
                    };
                    ui.painter().text(
                        Pos2::new(dr.left() + 13.0, dr.center().y),
                        egui::Align2::LEFT_CENTER,
                        cap_txt,
                        egui::FontId::proportional(10.8),
                        p.fg,
                    );
                    if is_desktop_vp && drag_r.drag_started() {
                        start_drag = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×")
                            .on_hover_text("关闭右下角悬浮电子宠物（可在侧栏或宠物殿堂随时重新开启）")
                            .clicked()
                        {
                            let _ = self.orch.set_floating_pet_mode(FloatingPetMode::Off);
                            self.set_toast("已关闭悬浮电子宠物，可在左下角随时重新开启");
                        }
                    });
                });

                ui.add_space(4.0);

                // Center Luxury Collectible Egg / Living Pet Habitat Canvas
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(pod_w, 82.0), Sense::click_and_drag());
                paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs, true);
                paint_species_creature_tiered(
                    ui.painter(),
                    Pos2::new(rect.center().x, rect.center().y + 3.0),
                    29.0,
                    &sp,
                    if stage == EvolutionStage::Egg { prog.max(0.28) } else { prog },
                    action,
                    st.motion_tier,
                    time_secs,
                    active_workers,
                    resp.hovered(),
                    show_heart,
                    evolve_flash,
                );
                let shown_acc = if focus_rem.is_some() {
                    Some(PetAccessory::Headphones)
                } else {
                    st.equipped_accessory
                };
                paint_pet_overlays(
                    ui.painter(),
                    Pos2::new(rect.center().x, rect.center().y + 3.0),
                    29.0,
                    shown_acc,
                    st.shiny_species.contains(&sp.id),
                    time_secs,
                );
                if is_desktop_vp && resp.drag_started() {
                    start_drag = true;
                }
                if resp.on_hover_text("轻点互动 (+2 XP) · 拖拽可移动到桌面任意角落").clicked() {
                    let msg = self.orch.pet_companion();
                    self.set_toast(msg);
                }

                ui.add_space(4.0);

                // Compact live status / speech whisper + XP progress bar
                let whisper = bubble
                    .map(|b| truncate_chars(b, 16))
                    .unwrap_or_else(|| {
                        if stage == EvolutionStage::Egg {
                            format!("{} · {}/100", egg_craft_badge(st.family), st.xp.min(100))
                        } else {
                            truncate_chars(action.status_text(), 15)
                        }
                    });
                ui.label(RichText::new(whisper).color(p.fg_muted).size(10.2));

                let bw = ui.available_width().max(80.0);
                let (br, _) = ui.allocate_exact_size(Vec2::new(bw, 3.5), Sense::hover());
                ui.painter().rect_filled(br, CornerRadius::same(2), p.border);
                let fw = (bw * prog.clamp(0.06, 1.0)).min(bw);
                ui.painter().rect_filled(
                    Rect::from_min_size(br.min, Vec2::new(fw, 3.5)),
                    CornerRadius::same(2),
                    p.accent,
                );

                ui.add_space(4.0);
                // Bottom micro-actions: Hatch / Pet · ⚡ 速办 (/side + L2审批) · 殿堂
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if stage == EvolutionStage::Egg {
                        if btn_accent(ui, p, "孵化").clicked() {
                            match self.orch.hatch_companion_egg(true) {
                                Ok(hsp) => {
                                    self.show_companion_hall = true;
                                    self.set_toast(format!("破壳成功！诞生了 #{:03}「{}」", hsp.id, hsp.name));
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                    } else if btn_ghost(ui, p, "轻抚").clicked() {
                        let msg = self.orch.pet_companion();
                        self.set_toast(msg);
                    }
                    let exp_lbl = if self.floating_pet_expanded { "收起" } else if unread_l2_count > 0 { "⚡ 审批" } else { "⚡ 速问" };
                    let exp_btn = if !self.floating_pet_expanded && unread_l2_count > 0 {
                        btn_accent(ui, p, exp_lbl)
                    } else if self.floating_pet_expanded {
                        btn_secondary(ui, p, exp_lbl)
                    } else {
                        btn_ghost(ui, p, exp_lbl)
                    };
                    if exp_btn.on_hover_text("P2-8 悬浮蛋微入口：直接桌面审批 L2 或零污染 /side 速问").clicked() {
                        self.floating_pet_expanded = !self.floating_pet_expanded;
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "殿堂").clicked() {
                            if st.adopted {
                                self.show_companion_hall = true;
                            } else {
                                self.show_companion_adopt = true;
                            }
                        }
                    });
                });

                // P2-8 Expanded Micro-Command Popover (Desktop L2 Approval + 0-Pollution /side Quick-Ask!)
                if self.floating_pet_expanded {
                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(5.0);
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, p, &format!("Lv.{} · 心情{}%", st.bond_level(), st.mood), if st.flow_resonance_active() { Tone::Success } else { Tone::Brand });
                        pill_badge(
                            ui,
                            p,
                            &format!("待拍板 {}", unread_l2_count),
                            if unread_l2_count > 0 { Tone::Orange } else { Tone::Success },
                        );
                        if btn_ghost(ui, p, "专注25m").on_hover_text("一键开启 25 分钟免打扰宠物陪读钟").clicked() {
                            self.orch.start_companion_focus_timer(25);
                            self.set_toast("已开启 25 分钟宠物陪读专注钟");
                        }
                        if btn_ghost(ui, p, "招访客").on_hover_text("检查食盆招待串门访客").clicked() {
                            match self.orch.check_companion_visitor() {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                    if let Some(top_l2) = unread_l2.first() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(truncate_chars(&top_l2.title, 26)).color(p.fg).strong().size(10.8));
                        ui.horizontal(|ui| {
                            if btn_primary(ui, p, "✓ 同意").clicked() {
                                let oid = top_l2.id.clone();
                                self.spawn_bg_io(
                                    ctx,
                                    Some("悬浮蛋正在拍板放行…".into()),
                                    true,
                                    move |orch| {
                                        Some(match orch.act_outbox(&oid, "approve", "悬浮蛋桌面一键拍板") {
                                            Ok(m) => m,
                                            Err(e) => format!("拍板失败: {}", e),
                                        })
                                    },
                                );
                            }
                            if btn_secondary(ui, p, "看 Diff").clicked() {
                                self.tab = MainTab::Cockpit;
                                self.cockpit_l2_diff_open.insert(top_l2.id.clone());
                                ctx.send_viewport_cmd(ViewportCommand::Focus);
                            }
                            if btn_ghost(ui, p, "忽略").clicked() {
                                let res = self.orch.act_outbox(&top_l2.id, "dismiss", "悬浮蛋桌面忽略");
                                self.set_toast(res.unwrap_or_else(|e| e.to_string()));
                            }
                        });
                    }
                    ui.add_space(5.0);
                    let side_busy = self.side_busy.load(Ordering::SeqCst);
                    ui.horizontal(|ui| {
                        let qe = studio_text_input(
                            ui,
                            p,
                            &mut self.floating_pet_quick_q,
                            "/side 桌面速问...",
                            false,
                            (pod_w - 50.0).max(90.0),
                        );
                        let fire = (qe.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                            || btn_accent(ui, p, if side_busy { "…" } else { "问" }).clicked();
                        if fire && !side_busy && !self.floating_pet_quick_q.trim().is_empty() {
                            let q = std::mem::take(&mut self.floating_pet_quick_q);
                            self.ask_side_async(q, ctx);
                        }
                    });
                    if let Ok(list) = self.side_qa.lock() {
                        if let Some((_, ans)) = list.last() {
                            ui.add_space(3.0);
                            ui.label(RichText::new(truncate_chars(ans, 68)).color(p.fg_muted).size(10.2));
                        }
                    }
                }
            });

        start_drag
    }
}
