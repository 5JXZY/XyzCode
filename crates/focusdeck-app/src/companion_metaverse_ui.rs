//! XyzCode Digital Egg Metaverse Plaza UI (100% Pure Rust 60fps Procedural GPU Canvas).
//!
//! Features:
//! - 5 switchable/unlockable Metaverse Biomes with bespoke procedural scenery & weather particles
//! - Click-to-walk & WASD/Arrow live avatar navigation on the 2D plaza
//! - Clickable roaming Metaverse residents & imported friends (Wave -> +Stardust, +XP, +Friendship)
//! - Interactive Homestead Landmark crafting & real-time rendering on the plaza
//! - Real-Work Resonance World Boss Cooperative Raid & Rare Relic collection
//! - Zero-Server `XYZMETA:...` Passport copy & friend teleportation

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, hairline_divider, paint_species_creature,
    pill_badge, studio_text_input, truncate_chars, Tone,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use focusdeck_core::companion::{CompanionAction, CompanionState};
use focusdeck_core::pet_dex::get_species_by_id;
use focusdeck_core::pet_metaverse::{LandmarkKind, MetaverseBiome};

impl FocusDeckApp {
    pub(crate) fn render_companion_metaverse_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        st: &CompanionState,
        time_secs: f64,
    ) {
        let ms = self.orch.metaverse_state();
        let prosperity = ms.prosperity_score();
        let daily_yield = ms.daily_stardust_yield();
        let today_str = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let can_harvest = ms.last_daily_harvest_date.as_deref() != Some(today_str.as_str());

        // Sync smooth visual avatar position toward persisted target
        if !self.meta_pos_initialized {
            self.meta_avatar_pos = (ms.avatar_x, ms.avatar_y);
            self.meta_avatar_target = (ms.avatar_x, ms.avatar_y);
            self.meta_pos_initialized = true;
        }
        // Keyboard WASD / Arrow movement when no text field owns focus (throttled SQLite flush: <=2Hz or on key release!)
        let mut moved_this_frame = false;
        if !ctx.wants_keyboard_input() {
            let step = 0.014_f32;
            ctx.input(|i| {
                if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
                    self.meta_avatar_target.1 = (self.meta_avatar_target.1 - step).clamp(0.18, 0.88);
                    moved_this_frame = true;
                }
                if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
                    self.meta_avatar_target.1 = (self.meta_avatar_target.1 + step).clamp(0.18, 0.88);
                    moved_this_frame = true;
                }
                if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
                    self.meta_avatar_target.0 = (self.meta_avatar_target.0 - step).clamp(0.08, 0.92);
                    moved_this_frame = true;
                }
                if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
                    self.meta_avatar_target.0 = (self.meta_avatar_target.0 + step).clamp(0.08, 0.92);
                    moved_this_frame = true;
                }
            });
        }
        let sync_id = egui::Id::new("xyz_meta_move_sync");
        let (mut move_dirty, mut last_save_t) = ctx
            .data(|d| d.get_temp::<(bool, f64)>(sync_id))
            .unwrap_or((false, 0.0));
        if moved_this_frame {
            move_dirty = true;
        }
        if move_dirty && (!moved_this_frame || (time_secs - last_save_t) >= 0.5) {
            let _ = self
                .orch
                .metaverse_move_avatar(self.meta_avatar_target.0, self.meta_avatar_target.1);
            move_dirty = false;
            last_save_t = time_secs;
        }
        ctx.data_mut(|d| d.insert_temp(sync_id, (move_dirty, last_save_t)));
        self.meta_avatar_pos.0 += (self.meta_avatar_target.0 - self.meta_avatar_pos.0) * 0.16;
        self.meta_avatar_pos.1 += (self.meta_avatar_target.1 - self.meta_avatar_pos.1) * 0.16;

        // 1. Top Row: 5 Metaverse Biomes Switcher + Prosperity / Resonance / Daily Harvest
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
            for biome in MetaverseBiome::ALL {
                let unlocked = ms.unlocked_biomes.contains(&biome);
                let active = ms.current_biome == biome;
                let lbl = if unlocked {
                    biome.label_zh().to_string()
                } else {
                    format!("{} ({}★)", biome.label_zh(), biome.unlock_cost_stardust())
                };
                let r = if active {
                    btn_primary(ui, p, &lbl)
                } else if unlocked {
                    btn_secondary(ui, p, &lbl)
                } else {
                    btn_ghost(ui, p, &lbl)
                };
                if r.on_hover_text(biome.tagline_zh()).clicked() {
                    match self.orch.metaverse_travel(biome) {
                        Ok(m) => self.set_toast(m),
                        Err(e) => self.set_toast(e),
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if can_harvest {
                    if btn_accent(ui, p, &format!("领家园红利 +{}★", daily_yield)).clicked() {
                        match self.orch.metaverse_harvest_daily() {
                            Ok(m) => self.set_toast(m),
                            Err(e) => self.set_toast(e),
                        }
                    }
                } else {
                    pill_badge(ui, p, "今日红利已领", Tone::Success);
                }
                pill_badge(ui, p, &format!("共鸣 {}/100", ms.resonance_energy), Tone::Brand);
                pill_badge(ui, p, &format!("繁荣 {}", prosperity), Tone::Purple);
            });
        });
        ui.add_space(6.0);

        // 2. Centerpiece: Live 60fps Interactive 2D Metaverse Plaza Canvas
        let canvas_w = ui.available_width().max(420.0);
        let canvas_h = 228.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::click());
        let pnt = ui.painter_at(rect);

        paint_metaverse_biome_backdrop(&pnt, rect, ms.current_biome, p.is_dark, time_secs);

        // Draw placed landmarks belonging to the current biome (dark translucent pill for high contrast on all 5 biomes!)
        for lm in ms.landmarks.iter().filter(|l| l.biome == ms.current_biome) {
            let pos = Pos2::new(
                rect.left() + lm.nx * rect.width(),
                rect.top() + lm.ny * rect.height(),
            );
            paint_metaverse_landmark(&pnt, pos, lm.kind, time_secs);
            let lbl = lm.kind.label_zh();
            let lbl_w = (lbl.chars().count() as f32 * 9.5 + 12.0).clamp(44.0, 120.0);
            let lbl_rect = Rect::from_center_size(Pos2::new(pos.x, pos.y + 23.0), Vec2::new(lbl_w, 15.0));
            pnt.rect_filled(
                lbl_rect,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(18, 24, 34, 190),
            );
            pnt.rect_stroke(
                lbl_rect,
                CornerRadius::same(7),
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
                egui::StrokeKind::Inside,
            );
            pnt.text(
                lbl_rect.center(),
                egui::Align2::CENTER_CENTER,
                lbl,
                egui::FontId::proportional(9.4),
                Color32::from_rgb(248, 250, 252),
            );
        }

        // Compute live strolling positions for peers visible in current biome (plus imported friends!)
        let visible_peers: Vec<_> = ms
            .peers
            .iter()
            .filter(|pr| pr.home_biome == ms.current_biome || pr.is_friend_import)
            .collect();
        let mut clicked_peer_id: Option<String> = None;
        let pointer_pos = resp.hover_pos();

        for (i, peer) in visible_peers.iter().enumerate() {
            let phase = time_secs * 0.45 + (i as f64) * 1.7;
            let dx = (phase.sin() as f32) * 0.038;
            let dy = ((phase * 0.7).cos() as f32) * 0.025;
            let px = rect.left() + (peer.home_x + dx).clamp(0.10, 0.90) * rect.width();
            let py = rect.top() + (peer.home_y + dy).clamp(0.24, 0.84) * rect.height();
            let center = Pos2::new(px, py);
            let hovered = pointer_pos
                .map(|mp| mp.distance(center) <= 24.0)
                .unwrap_or(false);
            if hovered && resp.clicked() {
                clicked_peer_id = Some(peer.id.clone());
            }

            // Ground shadow
            pnt.circle_filled(
                Pos2::new(px, py + 15.0),
                13.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, 48),
            );
            let p_sp = get_species_by_id(peer.species_id);
            paint_species_creature(
                &pnt,
                center,
                16.0,
                &p_sp,
                0.65,
                CompanionAction::Idle,
                time_secs + (i as f64) * 0.9,
                0,
                hovered,
                peer.is_friend_import,
                false,
            );
            let tag = if peer.is_friend_import {
                format!("★ {} · 好友", peer.nickname)
            } else {
                format!("{} · {}", peer.nickname, peer.role_title)
            };
            let pill_w = (tag.chars().count() as f32 * 6.8 + 14.0).clamp(64.0, 150.0);
            let pill_rect = Rect::from_center_size(Pos2::new(px, py + 24.0), Vec2::new(pill_w, 15.0));
            pnt.rect_filled(
                pill_rect,
                CornerRadius::same(7),
                if p.is_dark {
                    Color32::from_rgba_unmultiplied(46, 38, 34, if hovered { 235 } else { 195 })
                } else {
                    Color32::from_rgba_unmultiplied(255, 250, 240, if hovered { 245 } else { 218 })
                },
            );
            pnt.rect_stroke(
                pill_rect,
                CornerRadius::same(7),
                Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(88, 68, 56, 130)),
                egui::StrokeKind::Inside,
            );
            pnt.text(
                pill_rect.center(),
                egui::Align2::CENTER_CENTER,
                truncate_chars(&tag, 16),
                egui::FontId::proportional(9.4),
                if p.is_dark { Color32::from_rgb(248, 240, 228) } else { Color32::from_rgb(66, 49, 43) },
            );
            if hovered {
                let bubble_txt = format!("「{}」· 点我打招呼 +3★", truncate_chars(&peer.motto, 26));
                let bw = (bubble_txt.chars().count() as f32 * 7.2 + 18.0).clamp(110.0, 260.0);
                let brect = Rect::from_center_size(Pos2::new(px, py - 26.0), Vec2::new(bw, 20.0));
                pnt.rect_filled(brect, CornerRadius::same(8), p.card);
                pnt.rect_stroke(brect, CornerRadius::same(8), Stroke::new(1.0_f32, p.accent), egui::StrokeKind::Inside);
                pnt.text(
                    brect.center(),
                    egui::Align2::CENTER_CENTER,
                    bubble_txt,
                    egui::FontId::proportional(9.8),
                    p.fg,
                );
            }
        }

        // Handle plaza click: wave at peer OR walk player's Digital Egg to clicked spot!
        if let Some(pid) = clicked_peer_id {
            match self.orch.metaverse_wave_peer(&pid) {
                Ok(m) => self.set_toast(m),
                Err(e) => self.set_toast(e),
            }
        } else if resp.clicked() {
            if let Some(cp) = resp.interact_pointer_pos() {
                let nx = ((cp.x - rect.left()) / rect.width()).clamp(0.08, 0.92);
                let ny = ((cp.y - rect.top()) / rect.height()).clamp(0.20, 0.86);
                self.meta_avatar_target = (nx, ny);
                let _ = self.orch.metaverse_move_avatar(nx, ny);
            }
        }

        // Draw target walk ripple when moving
        let dist_to_target = ((self.meta_avatar_target.0 - self.meta_avatar_pos.0).powi(2)
            + (self.meta_avatar_target.1 - self.meta_avatar_pos.1).powi(2))
        .sqrt();
        if dist_to_target > 0.01 {
            let tpos = Pos2::new(
                rect.left() + self.meta_avatar_target.0 * rect.width(),
                rect.top() + self.meta_avatar_target.1 * rect.height(),
            );
            let pulse = ((time_secs * 5.0).sin() as f32 * 0.5 + 0.5) * 6.0;
            pnt.circle_stroke(
                tpos,
                7.0 + pulse,
                Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(45, 212, 191, 180)),
            );
        }

        // Draw Player's Own Playable Digital Egg / Evolved Avatar
        let my_x = rect.left() + self.meta_avatar_pos.0 * rect.width();
        let my_y = rect.top() + self.meta_avatar_pos.1 * rect.height();
        let my_center = Pos2::new(my_x, my_y);
        let my_sp = st.current_species();
        let walk_bob = if dist_to_target > 0.01 {
            ((time_secs * 16.0).sin().abs() as f32) * -4.0
        } else {
            0.0
        };
        // Warm player stepping halo (storybook cream-mint ring)
        pnt.circle_stroke(
            Pos2::new(my_x, my_y + 15.0),
            16.5,
            Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(248, 220, 146, 220)),
        );
        pnt.circle_filled(
            Pos2::new(my_x, my_y + 15.0),
            14.0,
            Color32::from_rgba_unmultiplied(116, 178, 136, 65),
        );
        paint_species_creature(
            &pnt,
            Pos2::new(my_center.x, my_center.y + walk_bob),
            19.0,
            &my_sp,
            0.82,
            if dist_to_target > 0.01 { CompanionAction::Exploring } else { CompanionAction::Idle },
            time_secs,
            0,
            true,
            true,
            false,
        );
        let my_tag = format!("● {} ({})", st.nickname, st.stage().label());
        let my_pw = (my_tag.chars().count() as f32 * 7.2 + 16.0).clamp(76.0, 160.0);
        let my_prect = Rect::from_center_size(Pos2::new(my_x, my_y + 26.0), Vec2::new(my_pw, 16.0));
        pnt.rect_filled(my_prect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(68, 128, 98, 232));
        pnt.rect_stroke(
            my_prect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 248, 234, 165)),
            egui::StrokeKind::Inside,
        );
        pnt.text(
            my_prect.center(),
            egui::Align2::CENTER_CENTER,
            my_tag,
            egui::FontId::proportional(9.8),
            Color32::WHITE,
        );

        // Cozy parchment biome caption overlay at top-left of canvas
        let cap_rect = Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.top() + 8.0), Vec2::new(268.0, 22.0));
        pnt.rect_filled(
            cap_rect,
            CornerRadius::same(8),
            if p.is_dark {
                Color32::from_rgba_unmultiplied(44, 38, 34, 200)
            } else {
                Color32::from_rgba_unmultiplied(255, 250, 240, 215)
            },
        );
        pnt.rect_stroke(
            cap_rect,
            CornerRadius::same(8),
            Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(88, 68, 56, 110)),
            egui::StrokeKind::Inside,
        );
        pnt.text(
            Pos2::new(cap_rect.left() + 8.0, cap_rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{} · 点击空地/WASD漫游 · 点伙伴打招呼", ms.current_biome.label_zh()),
            egui::FontId::proportional(9.8),
            if p.is_dark { Color32::from_rgb(248, 240, 228) } else { Color32::from_rgb(66, 49, 43) },
        );
        pnt.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0_f32, p.border_strong), egui::StrokeKind::Inside);

        ui.add_space(8.0);

        // 3. Lower Interactive 2-Column Console: World Boss Raid (Left) + Homestead Builder & P2P Passport (Right)
        egui::ScrollArea::vertical().id_salt("xyz_metaverse_console_scroll").show(ui, |ui| {
            ui.columns(2, |cols| {
                // LEFT: Real-Work Resonance World Boss Raid + Relics
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(11))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(&mut cols[0], |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("世界 Boss 协同讨伐").color(p.fg).strong().size(12.8));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    pill_badge(ui, p, &format!("Tier {} · 已斩 {}", ms.boss.tier, ms.boss.defeated_count), Tone::Orange);
                                });
                            });
                            ui.add_space(4.0);
                            ui.label(RichText::new(&ms.boss.name).color(p.danger_fg).strong().size(12.0));
                            ui.label(RichText::new(&ms.boss.subtitle).color(p.fg_muted).size(10.6));
                            ui.add_space(5.0);

                            // Boss HP Bar
                            let hp_ratio = (ms.boss.current_hp as f32 / ms.boss.max_hp.max(1) as f32).clamp(0.0, 1.0);
                            let (bar_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.0), Sense::hover());
                            ui.painter().rect_filled(bar_r, CornerRadius::same(6), p.card_elevated);
                            ui.painter().rect_filled(
                                Rect::from_min_size(bar_r.min, Vec2::new(bar_r.width() * hp_ratio, bar_r.height())),
                                CornerRadius::same(6),
                                p.danger,
                            );
                            ui.painter().text(
                                bar_r.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("HP {} / {}", ms.boss.current_hp, ms.boss.max_hp),
                                egui::FontId::monospace(9.4),
                                Color32::WHITE,
                            );
                            ui.add_space(6.0);

                            ui.horizontal_wrapped(|ui| {
                                if btn_primary(ui, p, "⚡ 协同攻击").clicked() {
                                    let r = self.orch.metaverse_strike_boss(false);
                                    self.set_toast(r.summary);
                                }
                                let ult_ready = ms.resonance_energy >= 50;
                                let ult_lbl = format!("★ 终极共鸣斩 ({}/50)", ms.resonance_energy);
                                let r_ult = if ult_ready {
                                    btn_accent(ui, p, &ult_lbl)
                                } else {
                                    btn_ghost(ui, p, &ult_lbl)
                                };
                                if r_ult
                                    .on_hover_text("写代码/提交/休息自动积攒共鸣，满 50 可释放 2.6 倍暴击！")
                                    .clicked()
                                    && ult_ready
                                {
                                    let r = self.orch.metaverse_strike_boss(true);
                                    self.set_toast(r.summary);
                                }
                            });

                            ui.add_space(6.0);
                            hairline_divider(ui, p);
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new(format!("限定遗物藏馆 ({})", ms.relics.len()))
                                    .color(p.fg)
                                    .strong()
                                    .size(11.4),
                            );
                            if ms.relics.is_empty() {
                                ui.label(
                                    RichText::new("击败世界 Boss 即可掉落传说级限定遗物，永久提升家园繁荣度。")
                                        .color(p.fg_subtle)
                                        .size(10.5),
                                );
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    for rel in ms.relics.iter().take(6) {
                                        pill_badge(ui, p, &format!("{} · {}", rel.name, rel.rarity), Tone::Purple);
                                    }
                                });
                            }
                        });
                    });

                // RIGHT: Homestead Landmark Builder + Offline P2P Metaverse Passport
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(11))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(&mut cols[1], |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("家园地标建造").color(p.fg).strong().size(12.8));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    pill_badge(ui, p, &format!("已建 {} 处 · 产 {}★/日", ms.landmarks.len(), daily_yield), Tone::Success);
                                });
                            });
                            ui.add_space(5.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                                for kind in LandmarkKind::ALL {
                                    let lbl = format!("+ {} ({}★)", kind.label_zh(), kind.cost_stardust());
                                    if btn_secondary(ui, p, &lbl)
                                        .on_hover_text(kind.buff_desc())
                                        .clicked()
                                    {
                                        match self.orch.metaverse_build_landmark(kind) {
                                            Ok(m) => self.set_toast(m),
                                            Err(e) => self.set_toast(e),
                                        }
                                    }
                                }
                            });

                            ui.add_space(6.0);
                            hairline_divider(ui, p);
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("跨设备元宇宙通行证 (好友串门)").color(p.fg).strong().size(11.6));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_accent(ui, p, "复制我的通行证").clicked() {
                                        let code = self.orch.metaverse_export_passport();
                                        ctx.copy_text(code);
                                        self.set_toast("已复制你的 XYZMETA 通行证码，发给好友即可跨设备串门！");
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                studio_text_input(
                                    ui,
                                    p,
                                    &mut self.meta_passport_input,
                                    "粘贴好友 XYZMETA:... 通行证码",
                                    false,
                                    (ui.available_width() - 96.0).max(100.0),
                                );
                                if btn_primary(ui, p, "传送好友").clicked() && !self.meta_passport_input.trim().is_empty() {
                                    let raw = std::mem::take(&mut self.meta_passport_input);
                                    match self.orch.metaverse_import_friend(&raw) {
                                        Ok(m) => self.set_toast(m),
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                            });
                        });
                    });
            });

            if let Some(latest) = ms.recent_logs.first() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("最新动态：{}", latest))
                        .color(p.fg_subtle)
                        .size(10.8),
                );
            }
        });
    }
}

/// Procedural 60fps Storybook Cozy Indie Diorama Backdrop for all 5 Biomes (100% Pure Rust).
fn paint_metaverse_biome_backdrop(
    pnt: &egui::Painter,
    rect: Rect,
    biome: MetaverseBiome,
    is_dark: bool,
    t: f64,
) {
    use std::f32::consts::PI;
    let tf = t as f32;
    let w = rect.width();
    let h = rect.height();
    let horizon = rect.top() + h * 0.42;

    let (sky_top, sky_mid, sky_hor, hill_far, hill_near, meadow, stone_col, tree_fol, particle_col) = match biome {
        MetaverseBiome::MeadowHub => {
            if is_dark {
                (
                    Color32::from_rgb(24, 38, 46),
                    Color32::from_rgb(36, 54, 60),
                    Color32::from_rgb(48, 70, 68),
                    Color32::from_rgb(44, 72, 60),
                    Color32::from_rgb(36, 62, 52),
                    Color32::from_rgb(30, 52, 44),
                    Color32::from_rgb(76, 88, 80),
                    Color32::from_rgb(56, 90, 74),
                    Color32::from_rgba_unmultiplied(248, 232, 178, 175),
                )
            } else {
                (
                    Color32::from_rgb(186, 220, 226), // Crisp pastel morning sky blue
                    Color32::from_rgb(218, 236, 232), // Soft mint mid-sky
                    Color32::from_rgb(250, 242, 220), // Warm cream horizon glow
                    Color32::from_rgb(182, 208, 174), // Far pastel sage hill
                    Color32::from_rgb(154, 188, 146), // Near matcha rolling hill
                    Color32::from_rgb(138, 176, 130), // Cozy meadow lawn
                    Color32::from_rgb(242, 232, 212), // Warm sandstone cobblestone
                    Color32::from_rgb(122, 162, 118), // Storybook distant trees
                    Color32::from_rgba_unmultiplied(255, 250, 232, 205),
                )
            }
        }
        MetaverseBiome::GlacierObservatory => (
            Color32::from_rgb(28, 46, 74),
            Color32::from_rgb(54, 88, 122),
            Color32::from_rgb(122, 176, 192),
            Color32::from_rgb(168, 196, 214),
            Color32::from_rgb(198, 220, 232),
            Color32::from_rgb(218, 234, 242),
            Color32::from_rgb(174, 214, 232),
            Color32::from_rgb(112, 152, 176),
            Color32::from_rgba_unmultiplied(238, 250, 255, 205),
        ),
        MetaverseBiome::ForgeBazaar => (
            Color32::from_rgb(68, 44, 44),
            Color32::from_rgb(136, 82, 62),
            Color32::from_rgb(214, 146, 98),
            Color32::from_rgb(146, 98, 76),
            Color32::from_rgb(122, 82, 64),
            Color32::from_rgb(108, 78, 64),
            Color32::from_rgb(184, 148, 120),
            Color32::from_rgb(98, 68, 56),
            Color32::from_rgba_unmultiplied(255, 212, 148, 185),
        ),
        MetaverseBiome::NeonArcade => (
            Color32::from_rgb(44, 34, 72),
            Color32::from_rgb(82, 58, 112),
            Color32::from_rgb(142, 98, 152),
            Color32::from_rgb(74, 58, 102),
            Color32::from_rgb(60, 48, 88),
            Color32::from_rgb(52, 46, 78),
            Color32::from_rgb(112, 96, 146),
            Color32::from_rgb(92, 74, 128),
            Color32::from_rgba_unmultiplied(248, 196, 222, 185),
        ),
        MetaverseBiome::SkySanctuary => (
            Color32::from_rgb(132, 170, 216),
            Color32::from_rgb(196, 218, 238),
            Color32::from_rgb(252, 238, 214),
            Color32::from_rgb(246, 244, 248),
            Color32::from_rgb(236, 240, 248),
            Color32::from_rgb(228, 236, 246),
            Color32::from_rgb(248, 240, 218),
            Color32::from_rgb(214, 226, 240),
            Color32::from_rgba_unmultiplied(254, 238, 166, 205),
        ),
    };

    // 1. Crisp 3-step Storybook Sky Gradient + Warm Morning Sun!
    pnt.rect_filled(rect, CornerRadius::same(12), sky_top);
    pnt.rect_filled(
        Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.16), Pos2::new(rect.right(), horizon + 4.0)),
        CornerRadius::ZERO,
        sky_mid,
    );
    pnt.rect_filled(
        Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.30), Pos2::new(rect.right(), horizon + 12.0)),
        CornerRadius::ZERO,
        sky_hor,
    );
    let sun_pos = Pos2::new(rect.right() - w * 0.14, rect.top() + h * 0.17);
    pnt.circle_filled(sun_pos, 24.0, Color32::from_rgba_unmultiplied(255, 240, 188, 55));
    pnt.circle_filled(sun_pos, 11.0, Color32::from_rgba_unmultiplied(255, 242, 192, 215));

    // 2. Puffy Storybook Clouds (or Aurora Ribbons in Glacier!)
    if biome == MetaverseBiome::GlacierObservatory {
        let aurora: Vec<Pos2> = (0..=18)
            .map(|i| {
                let u = i as f32 / 18.0;
                Pos2::new(
                    rect.left() + u * w,
                    rect.top() + h * 0.16 + (u * PI * 2.2 + tf * 0.6).sin() * 10.0,
                )
            })
            .collect();
        pnt.add(egui::Shape::line(
            aurora,
            Stroke::new(7.5_f32, Color32::from_rgba_unmultiplied(142, 234, 204, 95)),
        ));
    } else {
        let cloud_col = if is_dark && biome == MetaverseBiome::MeadowHub {
            Color32::from_rgba_unmultiplied(226, 236, 232, 42)
        } else {
            Color32::from_rgba_unmultiplied(255, 253, 246, 235)
        };
        for c_idx in 0..3 {
            let cx = rect.left() + (((c_idx as f32 * 0.34 + 0.08) * w + tf * (3.5 + c_idx as f32)) % (w + 90.0)) - 45.0;
            let cy = rect.top() + h * (0.14 + (c_idx % 2) as f32 * 0.08);
            pnt.circle_filled(Pos2::new(cx, cy), 11.0, cloud_col);
            pnt.circle_filled(Pos2::new(cx + 12.0, cy - 4.0), 14.5, cloud_col);
            pnt.circle_filled(Pos2::new(cx + 25.0, cy), 10.5, cloud_col);
        }
    }

    // 3. Silky Mathematically-Convex Rolling Hills (zero polygon flatten artifacts!)
    let mut far_arch = Vec::with_capacity(24);
    far_arch.push(Pos2::new(rect.left(), rect.bottom()));
    for i in 0..=20 {
        let u = i as f32 / 20.0;
        let d = (u - 0.24) / 0.72;
        let lift = (1.0 - d * d).max(0.0) * 32.0;
        far_arch.push(Pos2::new(rect.left() + u * w, horizon + 2.0 - lift));
    }
    far_arch.push(Pos2::new(rect.right(), rect.bottom()));
    pnt.add(egui::Shape::convex_polygon(far_arch, hill_far, Stroke::NONE));

    // Cozy miniature storybook trees dotted along the distant ridge
    for (tx, ty_off, sc) in [(0.11_f32, -16.0_f32, 1.0_f32), (0.15, -13.0, 0.78), (0.84, -10.0, 0.92), (0.88, -14.0, 1.12)] {
        let base = Pos2::new(rect.left() + w * tx, horizon + ty_off);
        pnt.rect_filled(
            Rect::from_center_size(Pos2::new(base.x, base.y + 4.0 * sc), Vec2::new(3.2 * sc, 8.0 * sc)),
            CornerRadius::same(1),
            Color32::from_rgb(122, 92, 72),
        );
        pnt.circle_filled(Pos2::new(base.x, base.y - 3.0 * sc), 7.5 * sc, tree_fol);
        pnt.circle_filled(Pos2::new(base.x - 4.0 * sc, base.y), 5.2 * sc, tree_fol);
        pnt.circle_filled(Pos2::new(base.x + 4.0 * sc, base.y), 5.2 * sc, tree_fol);
    }

    let mut near_arch = Vec::with_capacity(24);
    near_arch.push(Pos2::new(rect.left(), rect.bottom()));
    for i in 0..=20 {
        let u = i as f32 / 20.0;
        let d = (u - 0.76) / 0.78;
        let lift = (1.0 - d * d).max(0.0) * 24.0;
        near_arch.push(Pos2::new(rect.left() + u * w, horizon + 12.0 - lift));
    }
    near_arch.push(Pos2::new(rect.right(), rect.bottom()));
    pnt.add(egui::Shape::convex_polygon(near_arch, hill_near, Stroke::NONE));

    // 4. Cozy Plaza Lawn Floor
    let floor_top = horizon + 16.0;
    pnt.rect_filled(
        Rect::from_min_max(Pos2::new(rect.left(), floor_top), rect.max),
        CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 },
        meadow,
    );

    // 5. Refined Warm Sandstone Cobblestone Courtyard + Stepping Stones!
    let pc = Pos2::new(rect.center().x, floor_top + (rect.bottom() - floor_top) * 0.50);
    let prx = w * 0.19;
    let pry = (rect.bottom() - floor_top) * 0.34;
    let plaza_pts: Vec<Pos2> = (0..28)
        .map(|i| {
            let a = (i as f32 / 28.0) * std::f32::consts::TAU;
            Pos2::new(pc.x + a.cos() * prx, pc.y + a.sin() * pry)
        })
        .collect();
    pnt.add(egui::Shape::convex_polygon(
        plaza_pts,
        Color32::from_rgba_unmultiplied(stone_col.r(), stone_col.g(), stone_col.b(), 175),
        Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(88, 68, 56, 95)),
    ));
    let inner_pts: Vec<Pos2> = (0..24)
        .map(|i| {
            let a = (i as f32 / 24.0) * std::f32::consts::TAU;
            Pos2::new(pc.x + a.cos() * prx * 0.76, pc.y + a.sin() * pry * 0.76)
        })
        .collect();
    pnt.add(egui::Shape::closed_line(
        inner_pts,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 250, 238, 120)),
    ));
    for sign in [-1.0_f32, 1.0_f32] {
        for step in 1..=3 {
            let sx = pc.x + sign * (prx + step as f32 * 26.0);
            let sy = pc.y + (step as f32 * 5.0) * if sign > 0.0 { 1.0 } else { -0.5 };
            let sr = 7.2 - step as f32 * 0.8;
            pnt.circle_filled(
                Pos2::new(sx, sy),
                sr,
                Color32::from_rgba_unmultiplied(stone_col.r(), stone_col.g(), stone_col.b(), 168),
            );
            pnt.circle_stroke(
                Pos2::new(sx, sy),
                sr,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(88, 68, 56, 65)),
            );
        }
    }

    // 6. Tiny Illustrated Wildflower Clusters along the meadow margins
    for (fx, fy, c_i) in [
        (0.08_f32, 0.56_f32, 0usize),
        (0.16, 0.86, 1),
        (0.28, 0.62, 0),
        (0.74, 0.58, 1),
        (0.86, 0.84, 0),
        (0.92, 0.64, 1),
    ] {
        let fp = Pos2::new(rect.left() + w * fx, rect.top() + h * fy);
        let pcol = if c_i == 0 {
            Color32::from_rgba_unmultiplied(255, 250, 236, 225)
        } else {
            Color32::from_rgba_unmultiplied(248, 198, 200, 215)
        };
        pnt.circle_filled(fp, 3.0, pcol);
        pnt.circle_filled(fp, 1.3, Color32::from_rgb(246, 208, 108));
    }

    // 7. Gentle Floating Ambient Motes (pollen / snowflakes / lantern bokeh / stars)
    for idx in 0..12 {
        let seed = idx as f64 * 1.37;
        let fx = ((seed * 0.61 + t * 0.032) % 1.0) as f32;
        let fy = ((seed * 0.39 + (t * 0.025 + seed).sin() * 0.035).abs() % 0.90) as f32;
        let pos = Pos2::new(rect.left() + fx * w, rect.top() + fy * h);
        let r = if idx % 3 == 0 { 2.3 } else { 1.4 };
        pnt.circle_filled(pos, r, particle_col);
    }
}

/// Hand-outlined storybook vector renderer for all 8 craftable Homestead Landmarks.
fn paint_metaverse_landmark(pnt: &egui::Painter, pos: Pos2, kind: LandmarkKind, t: f64) {
    let pulse = ((t * 4.0).sin() as f32) * 0.5 + 0.5;
    let ink = Stroke::new(1.2_f32, Color32::from_rgb(66, 49, 43));
    pnt.circle_filled(
        Pos2::new(pos.x, pos.y + 11.0),
        13.5,
        Color32::from_rgba_unmultiplied(64, 52, 42, 44),
    );
    match kind {
        LandmarkKind::Campfire => {
            let log = Rect::from_center_size(Pos2::new(pos.x, pos.y + 8.0), Vec2::new(20.0, 6.0));
            pnt.rect_filled(log, CornerRadius::same(3), Color32::from_rgb(154, 104, 72));
            pnt.rect_stroke(log, CornerRadius::same(3), ink, egui::StrokeKind::Outside);
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 1.0), 10.0 + pulse * 2.5, Color32::from_rgba_unmultiplied(252, 186, 112, 75));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 2.0), 6.5 + pulse * 1.2, Color32::from_rgb(245, 146, 86));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 3.0), 3.4, Color32::from_rgb(254, 236, 162));
        }
        LandmarkKind::CoffeeCart => {
            let body = Rect::from_center_size(Pos2::new(pos.x, pos.y + 3.0), Vec2::new(22.0, 14.0));
            pnt.rect_filled(body, CornerRadius::same(4), Color32::from_rgb(232, 198, 158));
            pnt.rect_stroke(body, CornerRadius::same(4), ink, egui::StrokeKind::Outside);
            let roof = Rect::from_center_size(Pos2::new(pos.x, pos.y - 6.0), Vec2::new(26.0, 7.0));
            pnt.rect_filled(roof, CornerRadius::same(4), Color32::from_rgb(122, 178, 148));
            pnt.rect_stroke(roof, CornerRadius::same(4), ink, egui::StrokeKind::Outside);
        }
        LandmarkKind::StarTelescope => {
            pnt.line_segment([Pos2::new(pos.x - 6.0, pos.y + 11.0), Pos2::new(pos.x, pos.y + 1.0)], Stroke::new(2.0_f32, Color32::from_rgb(138, 110, 88)));
            pnt.line_segment([Pos2::new(pos.x + 6.0, pos.y + 11.0), Pos2::new(pos.x, pos.y + 1.0)], Stroke::new(2.0_f32, Color32::from_rgb(138, 110, 88)));
            pnt.line_segment([Pos2::new(pos.x - 9.0, pos.y + 2.0), Pos2::new(pos.x + 11.0, pos.y - 8.0)], Stroke::new(5.5_f32, Color32::from_rgb(66, 49, 43)));
            pnt.line_segment([Pos2::new(pos.x - 8.5, pos.y + 1.8), Pos2::new(pos.x + 10.5, pos.y - 7.8)], Stroke::new(3.6_f32, Color32::from_rgb(236, 206, 134)));
        }
        LandmarkKind::WishingFountain => {
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 5.0), 13.0, Color32::from_rgb(228, 218, 204));
            pnt.circle_stroke(Pos2::new(pos.x, pos.y + 5.0), 13.0, ink);
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 4.0), 9.2, Color32::from_rgb(154, 212, 224));
            pnt.circle_stroke(Pos2::new(pos.x, pos.y + 4.0), 3.5 + pulse * 3.8, Stroke::new(1.2_f32, Color32::WHITE));
        }
        LandmarkKind::RetroArcade => {
            let cab = Rect::from_center_size(Pos2::new(pos.x, pos.y + 1.0), Vec2::new(16.0, 21.0));
            pnt.rect_filled(cab, CornerRadius::same(4), Color32::from_rgb(162, 138, 198));
            pnt.rect_stroke(cab, CornerRadius::same(4), ink, egui::StrokeKind::Outside);
            let scr = Rect::from_center_size(Pos2::new(pos.x, pos.y - 3.0), Vec2::new(11.0, 8.0));
            pnt.rect_filled(scr, CornerRadius::same(2), Color32::from_rgb(156, 226, 206));
        }
        LandmarkKind::SakuraTree => {
            let trunk = Rect::from_center_size(Pos2::new(pos.x, pos.y + 6.0), Vec2::new(6.0, 14.0));
            pnt.rect_filled(trunk, CornerRadius::same(2), Color32::from_rgb(144, 102, 78));
            pnt.rect_stroke(trunk, CornerRadius::same(2), ink, egui::StrokeKind::Outside);
            pnt.circle_filled(Pos2::new(pos.x - 8.0, pos.y - 1.0), 8.5, Color32::from_rgb(246, 178, 196));
            pnt.circle_stroke(Pos2::new(pos.x - 8.0, pos.y - 1.0), 8.5, ink);
            pnt.circle_filled(Pos2::new(pos.x + 8.0, pos.y - 1.0), 8.5, Color32::from_rgb(252, 206, 218));
            pnt.circle_stroke(Pos2::new(pos.x + 8.0, pos.y - 1.0), 8.5, ink);
            pnt.circle_filled(Pos2::new(pos.x, pos.y - 6.0), 11.5, Color32::from_rgb(250, 192, 208));
            pnt.circle_stroke(Pos2::new(pos.x, pos.y - 6.0), 11.5, ink);
        }
        LandmarkKind::CrystalCluster => {
            pnt.circle_filled(Pos2::new(pos.x, pos.y), 11.0 + pulse * 2.5, Color32::from_rgba_unmultiplied(196, 166, 232, 65));
            let c1 = Rect::from_center_size(Pos2::new(pos.x, pos.y), Vec2::new(8.0, 18.0));
            pnt.rect_filled(c1, CornerRadius::same(3), Color32::from_rgb(206, 176, 238));
            pnt.rect_stroke(c1, CornerRadius::same(3), ink, egui::StrokeKind::Outside);
            let c2 = Rect::from_center_size(Pos2::new(pos.x + 7.0, pos.y + 3.0), Vec2::new(6.0, 12.0));
            pnt.rect_filled(c2, CornerRadius::same(2), Color32::from_rgb(176, 212, 238));
            pnt.rect_stroke(c2, CornerRadius::same(2), ink, egui::StrokeKind::Outside);
        }
        LandmarkKind::PortalBeacon => {
            pnt.circle_stroke(Pos2::new(pos.x, pos.y), 12.0 + pulse * 2.0, Stroke::new(2.0_f32, Color32::from_rgb(244, 208, 122)));
            pnt.circle_filled(Pos2::new(pos.x, pos.y), 8.0, Color32::from_rgba_unmultiplied(154, 216, 210, 195));
            pnt.circle_stroke(Pos2::new(pos.x, pos.y), 8.0, ink);
        }
    }
}
