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
        // Keyboard WASD / Arrow movement when no text field owns focus
        if !ctx.wants_keyboard_input() {
            let step = 0.014_f32;
            let mut moved = false;
            ctx.input(|i| {
                if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
                    self.meta_avatar_target.1 = (self.meta_avatar_target.1 - step).clamp(0.18, 0.88);
                    moved = true;
                }
                if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
                    self.meta_avatar_target.1 = (self.meta_avatar_target.1 + step).clamp(0.18, 0.88);
                    moved = true;
                }
                if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
                    self.meta_avatar_target.0 = (self.meta_avatar_target.0 - step).clamp(0.08, 0.92);
                    moved = true;
                }
                if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
                    self.meta_avatar_target.0 = (self.meta_avatar_target.0 + step).clamp(0.08, 0.92);
                    moved = true;
                }
            });
            if moved {
                let _ = self
                    .orch
                    .metaverse_move_avatar(self.meta_avatar_target.0, self.meta_avatar_target.1);
            }
        }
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

        // Draw placed landmarks belonging to the current biome
        for lm in ms.landmarks.iter().filter(|l| l.biome == ms.current_biome) {
            let pos = Pos2::new(
                rect.left() + lm.nx * rect.width(),
                rect.top() + lm.ny * rect.height(),
            );
            paint_metaverse_landmark(&pnt, pos, lm.kind, time_secs);
            pnt.text(
                Pos2::new(pos.x, pos.y + 18.0),
                egui::Align2::CENTER_TOP,
                lm.kind.label_zh(),
                egui::FontId::proportional(9.4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 215),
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
                Color32::from_rgba_unmultiplied(15, 23, 42, if hovered { 215 } else { 155 }),
            );
            pnt.text(
                pill_rect.center(),
                egui::Align2::CENTER_CENTER,
                truncate_chars(&tag, 16),
                egui::FontId::proportional(9.4),
                Color32::WHITE,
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
        // Radiant player ring
        pnt.circle_stroke(
            Pos2::new(my_x, my_y + 15.0),
            16.0,
            Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(45, 212, 191, 210)),
        );
        pnt.circle_filled(
            Pos2::new(my_x, my_y + 15.0),
            14.0,
            Color32::from_rgba_unmultiplied(13, 148, 136, 55),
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
        pnt.rect_filled(my_prect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(13, 148, 136, 225));
        pnt.text(
            my_prect.center(),
            egui::Align2::CENTER_CENTER,
            my_tag,
            egui::FontId::proportional(9.8),
            Color32::WHITE,
        );

        // Subtle biome caption overlay at top-left of canvas
        let cap_rect = Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.top() + 8.0), Vec2::new(265.0, 22.0));
        pnt.rect_filled(cap_rect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(15, 23, 42, 145));
        pnt.text(
            Pos2::new(cap_rect.left() + 8.0, cap_rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{} · 点击空地/WASD漫游 · 点伙伴打招呼", ms.current_biome.label_zh()),
            egui::FontId::proportional(9.8),
            Color32::WHITE,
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

/// Procedural 60fps biome sky, ground & ambient weather particles (100% Pure Rust, zero images).
fn paint_metaverse_biome_backdrop(
    pnt: &egui::Painter,
    rect: Rect,
    biome: MetaverseBiome,
    is_dark: bool,
    t: f64,
) {
    let (sky_top, sky_bot, ground_a, ground_b, particle_col) = match biome {
        MetaverseBiome::MeadowHub => if is_dark {
            (
                Color32::from_rgb(16, 36, 48),
                Color32::from_rgb(28, 66, 62),
                Color32::from_rgb(30, 82, 62),
                Color32::from_rgb(22, 62, 48),
                Color32::from_rgba_unmultiplied(167, 243, 208, 140),
            )
        } else {
            (
                Color32::from_rgb(138, 206, 224),
                Color32::from_rgb(198, 236, 224),
                Color32::from_rgb(112, 184, 134),
                Color32::from_rgb(86, 158, 114),
                Color32::from_rgba_unmultiplied(255, 255, 235, 175),
            )
        },
        MetaverseBiome::GlacierObservatory => (
            Color32::from_rgb(12, 24, 52),
            Color32::from_rgb(28, 72, 102),
            Color32::from_rgb(165, 212, 234),
            Color32::from_rgb(126, 182, 214),
            Color32::from_rgba_unmultiplied(186, 230, 253, 180),
        ),
        MetaverseBiome::ForgeBazaar => (
            Color32::from_rgb(54, 28, 24),
            Color32::from_rgb(126, 64, 34),
            Color32::from_rgb(92, 68, 54),
            Color32::from_rgb(68, 48, 38),
            Color32::from_rgba_unmultiplied(253, 186, 116, 180),
        ),
        MetaverseBiome::NeonArcade => (
            Color32::from_rgb(18, 12, 42),
            Color32::from_rgb(44, 24, 84),
            Color32::from_rgb(26, 24, 56),
            Color32::from_rgb(18, 18, 40),
            Color32::from_rgba_unmultiplied(94, 234, 212, 180),
        ),
        MetaverseBiome::SkySanctuary => (
            Color32::from_rgb(52, 88, 152),
            Color32::from_rgb(164, 204, 242),
            Color32::from_rgb(228, 238, 248),
            Color32::from_rgb(198, 218, 238),
            Color32::from_rgba_unmultiplied(254, 240, 138, 190),
        ),
    };

    // Sky gradient bands
    let sky_h = rect.height() * 0.42;
    pnt.rect_filled(rect, CornerRadius::same(12), sky_top);
    pnt.rect_filled(
        Rect::from_min_size(Pos2::new(rect.left(), rect.top() + sky_h * 0.45), Vec2::new(rect.width(), sky_h * 0.65)),
        CornerRadius::ZERO,
        sky_bot,
    );

    // Horizon ground plaza
    let ground_top = rect.top() + sky_h;
    pnt.rect_filled(
        Rect::from_min_size(Pos2::new(rect.left(), ground_top), Vec2::new(rect.width(), rect.bottom() - ground_top)),
        CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 },
        ground_a,
    );
    // Soft central plaza stone circle
    let plaza_center = Pos2::new(rect.center().x, ground_top + (rect.bottom() - ground_top) * 0.50);
    pnt.circle_filled(
        plaza_center,
        rect.height() * 0.34,
        ground_b.gamma_multiply(0.85),
    );
    pnt.circle_stroke(
        plaza_center,
        rect.height() * 0.34,
        Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
    );

    // Subtle floating ambient particles (pollen / snow / sparks / stars)
    for idx in 0..16 {
        let seed = idx as f64 * 1.37;
        let fx = ((seed * 0.61 + t * 0.045) % 1.0) as f32;
        let fy = ((seed * 0.39 + (t * 0.03 + seed).sin() * 0.04).abs() % 0.92) as f32;
        let pos = Pos2::new(rect.left() + fx * rect.width(), rect.top() + fy * rect.height());
        let r = if idx % 3 == 0 { 2.4 } else { 1.5 };
        pnt.circle_filled(pos, r, particle_col);
    }
}

/// Custom vector art renderer for each of the 8 craftable Homestead Landmarks.
fn paint_metaverse_landmark(pnt: &egui::Painter, pos: Pos2, kind: LandmarkKind, t: f64) {
    let pulse = ((t * 4.5).sin() as f32) * 0.5 + 0.5;
    pnt.circle_filled(Pos2::new(pos.x, pos.y + 10.0), 14.0, Color32::from_rgba_unmultiplied(0, 0, 0, 42));
    match kind {
        LandmarkKind::Campfire => {
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y + 8.0), Vec2::new(18.0, 5.0)), CornerRadius::same(2), Color32::from_rgb(120, 72, 42));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 1.0), 9.0 + pulse * 3.0, Color32::from_rgba_unmultiplied(251, 146, 60, 70));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 2.0), 6.0 + pulse * 1.5, Color32::from_rgb(249, 115, 22));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 3.0), 3.2, Color32::from_rgb(254, 240, 138));
        }
        LandmarkKind::CoffeeCart => {
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y + 2.0), Vec2::new(22.0, 14.0)), CornerRadius::same(3), Color32::from_rgb(180, 122, 74));
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y - 7.0), Vec2::new(26.0, 6.0)), CornerRadius::same(3), Color32::from_rgb(13, 148, 136));
        }
        LandmarkKind::StarTelescope => {
            pnt.line_segment([Pos2::new(pos.x - 6.0, pos.y + 11.0), Pos2::new(pos.x, pos.y + 1.0)], Stroke::new(2.0_f32, Color32::from_rgb(203, 213, 225)));
            pnt.line_segment([Pos2::new(pos.x + 6.0, pos.y + 11.0), Pos2::new(pos.x, pos.y + 1.0)], Stroke::new(2.0_f32, Color32::from_rgb(203, 213, 225)));
            pnt.line_segment([Pos2::new(pos.x - 9.0, pos.y + 2.0), Pos2::new(pos.x + 11.0, pos.y - 8.0)], Stroke::new(4.5_f32, Color32::from_rgb(148, 163, 184)));
        }
        LandmarkKind::WishingFountain => {
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 5.0), 13.0, Color32::from_rgb(148, 163, 184));
            pnt.circle_filled(Pos2::new(pos.x, pos.y + 4.0), 9.5, Color32::from_rgb(56, 189, 248));
            pnt.circle_stroke(Pos2::new(pos.x, pos.y + 4.0), 4.0 + pulse * 4.0, Stroke::new(1.2_f32, Color32::WHITE));
        }
        LandmarkKind::RetroArcade => {
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y + 1.0), Vec2::new(16.0, 22.0)), CornerRadius::same(3), Color32::from_rgb(76, 29, 149));
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y - 3.0), Vec2::new(11.0, 8.0)), CornerRadius::same(2), Color32::from_rgb(45, 212, 191));
        }
        LandmarkKind::SakuraTree => {
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y + 6.0), Vec2::new(5.0, 13.0)), CornerRadius::same(2), Color32::from_rgb(120, 72, 54));
            pnt.circle_filled(Pos2::new(pos.x, pos.y - 5.0), 12.0, Color32::from_rgb(249, 168, 212));
            pnt.circle_filled(Pos2::new(pos.x - 8.0, pos.y - 1.0), 8.0, Color32::from_rgb(244, 114, 182));
            pnt.circle_filled(Pos2::new(pos.x + 8.0, pos.y - 1.0), 8.0, Color32::from_rgb(251, 207, 232));
        }
        LandmarkKind::CrystalCluster => {
            pnt.circle_filled(Pos2::new(pos.x, pos.y), 11.0 + pulse * 3.0, Color32::from_rgba_unmultiplied(168, 85, 247, 65));
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y), Vec2::new(8.0, 18.0)), CornerRadius::same(2), Color32::from_rgb(192, 132, 252));
            pnt.rect_filled(Rect::from_center_size(Pos2::new(pos.x + 7.0, pos.y + 3.0), Vec2::new(6.0, 12.0)), CornerRadius::same(2), Color32::from_rgb(147, 197, 253));
        }
        LandmarkKind::PortalBeacon => {
            pnt.circle_stroke(Pos2::new(pos.x, pos.y), 12.0 + pulse * 2.0, Stroke::new(2.0_f32, Color32::from_rgb(45, 212, 191)));
            pnt.circle_filled(Pos2::new(pos.x, pos.y), 7.5, Color32::from_rgba_unmultiplied(56, 189, 248, 170));
        }
    }
}
