//! Bottom-Right Floating Electronic Egg Pet (Toggleable True OS Desktop Overlay & Window Corner Mode).
//!
//! - `FloatingPetMode::DesktopCorner`: Spawns a frameless, transparent, always-on-top native OS window
//!   pinned to the bottom-right corner of the desktop so the collectible egg accompanies you even when
//!   working in other apps. Draggable anywhere, clickable to pet (+2 XP), hover to Hatch / Open Hall / Close (`×`).
//! - `FloatingPetMode::WindowCorner`: Floats cleanly at the bottom-right corner inside XyzCode.
//! - `FloatingPetMode::Off`: Completely hidden (re-enable anytime from Sidebar or Pet Hall).

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, egg_craft_badge, paint_pet_overlays, paint_species_creature_tiered,
    paint_sunlit_meadow, truncate_chars,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
    ViewportBuilder, ViewportCommand, ViewportId,
};
use focusdeck_core::companion::{CompanionAction, EvolutionStage, FloatingPetMode};
use focusdeck_core::pet_retention::PetAccessory;
use std::sync::atomic::Ordering;

impl FocusDeckApp {
    /// Renders the bottom-right floating electronic egg pet according to `CompanionState::floating_mode`.
    pub(crate) fn render_floating_desktop_egg(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        active_workers: usize,
        unread_l2_count: usize,
    ) {
        let st = self.orch.companion_state();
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
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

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

        match mode {
            FloatingPetMode::Off => {}
            FloatingPetMode::WindowCorner => {
                egui::Area::new(egui::Id::new("xyzcode_window_floating_egg"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        self.render_floating_egg_pod_ui(
                            ui,
                            p,
                            &st,
                            live_action,
                            live_bubble.as_deref(),
                            show_heart,
                            evolve_flash,
                            focus_rem,
                            active_workers,
                            unread_l2_count,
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
                let pod_size = Vec2::new(166.0, 186.0);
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
                    egui::CentralPanel::default()
                        .frame(Frame::NONE.fill(Color32::TRANSPARENT).inner_margin(Margin::same(6)))
                        .show(vp_ctx, |ui| {
                            let drag_started = self.render_floating_egg_pod_ui(
                                ui,
                                p,
                                &st,
                                live_action,
                                live_bubble.as_deref(),
                                show_heart,
                                evolve_flash,
                                focus_rem,
                                active_workers,
                                unread_l2_count,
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
        p: &Palette,
        st: &focusdeck_core::companion::CompanionState,
        action: CompanionAction,
        bubble: Option<&str>,
        show_heart: bool,
        evolve_flash: bool,
        focus_rem: Option<u64>,
        active_workers: usize,
        unread_l2_count: usize,
        time_secs: f64,
        is_desktop_vp: bool,
    ) -> bool {
        let sp = st.current_species();
        let stage = st.stage();
        let prog = st.stage_progress();
        let mut start_drag = false;

        // Sleek frosted porcelain / obsidian floating electronic pet capsule
        let pod_bg = if p.is_dark {
            Color32::from_rgba_unmultiplied(18, 25, 33, 242)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 246)
        };
        let pod_border = if evolve_flash {
            p.accent
        } else if unread_l2_count > 0 {
            p.orange
        } else {
            p.border_strong
        };

        Frame::NONE
            .fill(pod_bg)
            .corner_radius(CornerRadius::same(18))
            .stroke(Stroke::new(1.2_f32, pod_border))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(134.0);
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
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(134.0, 82.0), Sense::click_and_drag());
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
                // Bottom micro-actions: Hatch / Pet / Open Hall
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
            });

        start_drag
    }
}
