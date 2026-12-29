//! Digital Egg Adoption Incubator (10 Starter Families) + Evolution Hall & Complete 240-Species Illustrated Dex.

use crate::state::{CompanionHallTab, FocusDeckApp};
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, egg_craft_badge, egg_luxury_palette,
    egg_narrative_whisper, hairline_divider, paint_pet_overlays, paint_species_creature,
    paint_species_creature_tiered, paint_sunlit_meadow, pill_badge, species_colors,
    studio_text_input, studio_toggle_row, truncate_chars, Tone,
};
use focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS;
use focusdeck_core::pet_retention::PetAccessory;
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{CompanionAction, EvolutionStage, FloatingPetMode, PetMotionTier};
use focusdeck_core::pet_dex::{
    all_pet_species, get_species_by_id, resolve_species, PetFamily, TOTAL_SPECIES_COUNT,
};

fn companion_sheet_frame(p: &Palette) -> Frame {
    Frame::NONE
        .fill(p.canvas)
        .corner_radius(CornerRadius::same(14))
        .shadow(egui::Shadow {
            offset: [0, 14],
            blur: 36,
            spread: 0,
            color: if p.is_dark {
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 165)
            } else {
                egui::Color32::from_rgba_unmultiplied(15, 23, 42, 38)
            },
        })
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .inner_margin(Margin::same(16))
}

impl FocusDeckApp {
    /// Museum-Grade 10-Family Collectible Digital Egg Sanctuary & Hatchery Ceremony.
    pub(crate) fn render_companion_adopt_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let time_secs = ctx.input(|i| i.time);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_companion_adopt = false;
            return;
        }
        let vp = ctx.screen_rect();
        let adopt_w = (vp.width() - 32.0).min(820.0).max(320.0);
        let adopt_h = (vp.height() - 48.0).min(660.0).max(320.0);
        egui::Window::new("companion_adopt_sheet")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(adopt_w, adopt_h))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(companion_sheet_frame(p))
            .show(ctx, |ui| {
                ui.set_max_width((adopt_w - 32.0).max(280.0));
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("典藏数码蛋孵化殿 · 10 大手工釉艺血统 · 240 种进化形态")
                            .color(p.fg)
                            .strong()
                            .size(15.2),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").clicked() {
                            self.show_companion_adopt = false;
                        }
                    });
                });
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("companion_adopt_body_scroll")
                    .max_height((adopt_h - 118.0).max(160.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                // Hero Spotlight Card for Currently Selected Collectible Egg
                let sel_fam = self.adopt_egg_family;
                let sel_sp = resolve_species(sel_fam, EvolutionStage::Egg, &Default::default());
                let (_, _, _, ornament_col, _) = egg_luxury_palette(sel_fam);
                Frame::NONE
                    .fill(p.card_elevated)
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.0_f32, p.border_strong))
                    .inner_margin(Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (hero_rect, hero_r) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::hover());
                            paint_sunlit_meadow(ui.painter(), hero_rect, p.is_dark, time_secs, true);
                            paint_species_creature(
                                ui.painter(),
                                Pos2::new(hero_rect.center().x, hero_rect.center().y + 3.0),
                                36.0,
                                &sel_sp,
                                0.80,
                                CompanionAction::Idle,
                                time_secs,
                                0,
                                hero_r.hovered(),
                                true,
                                false,
                            );
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(sel_fam.egg_title()).color(p.fg).strong().size(16.0));
                                    pill_badge(ui, p, egg_craft_badge(sel_fam), Tone::Brand);
                                    pill_badge(ui, p, &format!("{}系 · 24 阶分支", sel_fam.label()), Tone::Neutral);
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(egg_narrative_whisper(sel_fam))
                                        .color(p.fg_muted)
                                        .size(12.0),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("性格倾向：{} · 真实工程 XP 满 100 或随时点击即可破壳", sel_fam.personality()))
                                        .color(p.fg_subtle)
                                        .size(11.0),
                                );
                            });
                        });
                    });
                ui.add_space(10.0);

                // Clean Adaptive Collectible Pedestal Gallery of all 10 Luxury Digital Eggs
                let egg_cols = if adopt_w < 580.0 { 2 } else { 5 };
                for row in PetFamily::ALL.chunks(egg_cols) {
                    ui.columns(egg_cols, |cols| {
                        for (ci, fam) in row.iter().enumerate() {
                            let sel = self.adopt_egg_family == *fam;
                            let sp = resolve_species(*fam, EvolutionStage::Egg, &Default::default());
                            let (_, _, _, fam_gold, _) = egg_luxury_palette(*fam);
                            let resp = Frame::NONE
                                .fill(if sel { p.card_selected } else { p.card })
                                .corner_radius(CornerRadius::same(11))
                                .stroke(Stroke::new(
                                    if sel { 1.6_f32 } else { 1.0_f32 },
                                    if sel { ornament_col } else { p.border },
                                ))
                                .inner_margin(Margin::symmetric(8, 8))
                                .show(&mut cols[ci], |ui| {
                                    ui.vertical_centered(|ui| {
                                        let (rect, r) = ui.allocate_exact_size(Vec2::new(98.0, 66.0), Sense::click());
                                        paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs + (ci as f64) * 0.4, true);
                                        paint_species_creature(
                                            ui.painter(),
                                            Pos2::new(rect.center().x, rect.center().y + 2.0),
                                            23.0,
                                            &sp,
                                            if sel { 0.80 } else { 0.32 },
                                            if sel { CompanionAction::Celebrating } else { CompanionAction::Idle },
                                            time_secs + (ci as f64) * 0.3,
                                            0,
                                            sel || r.hovered(),
                                            sel,
                                            false,
                                        );
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(fam.egg_title()).color(p.fg).strong().size(11.8));
                                        ui.label(
                                            RichText::new(egg_craft_badge(*fam))
                                                .color(if sel { fam_gold } else { p.fg_subtle })
                                                .size(10.0),
                                        );
                                        r
                                    })
                                    .inner
                                });
                            if resp.response.interact(Sense::click()).clicked() || resp.inner.clicked() {
                                self.adopt_egg_family = *fam;
                                self.adopt_egg_nickname = fam.egg_title().into();
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                });

                ui.add_space(6.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("蛋壳命名").color(p.fg_muted).size(11.8));
                    studio_text_input(ui, p, &mut self.adopt_egg_nickname, "可留空使用默认名", false, 160.0);
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_primary(ui, p, "放入孵化巢").clicked() {
                            let nick = self.adopt_egg_nickname.clone();
                            match self.orch.adopt_egg_family(self.adopt_egg_family, nick) {
                                Ok(st) => {
                                    self.show_companion_adopt = false;
                                    self.set_toast(format!("已领养「{}」，可在左下角随时孵化或查看 240 图鉴", st.display_name()));
                                }
                                Err(e) => self.set_toast(format!("领养失败: {}", e)),
                            }
                        }
                        if btn_secondary(ui, p, "领养并立即孵化").clicked() {
                            let nick = self.adopt_egg_nickname.clone();
                            if self.orch.adopt_egg_family(self.adopt_egg_family, nick).is_ok() {
                                if let Ok(sp) = self.orch.hatch_companion_egg(true) {
                                    self.show_companion_adopt = false;
                                    self.show_companion_hall = true;
                                    self.set_toast(format!("破壳孵化成功！诞生了 #{}「{}」", sp.id, sp.name));
                                }
                            }
                        }
                        if btn_ghost(ui, p, "暂不需要").clicked() {
                            let _ = self.orch.dismiss_companion_onboarding();
                            self.show_companion_adopt = false;
                        }
                    });
                });
            });
    }

    /// Evolution Hall + Interactive 240-Species Illustrated Pet Dex.
    pub(crate) fn render_companion_hall_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let mut st = self.orch.companion_state();
        let sp = st.current_species();
        let stage = st.stage();
        let prog = st.stage_progress();
        let (primary, _) = species_colors(&sp);
        let time_secs = ctx.input(|i| i.time);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        let (live_action, live_bubble, show_heart, mut evolve_flash, focus_rem) = self
            .orch
            .companion_rt
            .lock()
            .map(|rt| {
                let now = std::time::Instant::now();
                (
                    rt.current_action(false),
                    rt.current_bubble().map(String::from),
                    rt.heart_pop_until.map(|t| now < t).unwrap_or(false),
                    rt.evolve_flash_until.map(|t| now < t).unwrap_or(false),
                    rt.focus_remaining_secs(),
                )
            })
            .unwrap_or((CompanionAction::Idle, None, false, false, None));
        if time_secs < self.roadmap_fx_preview_until {
            evolve_flash = true;
        }

        let mut open = self.show_companion_hall && !ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let vp = ctx.screen_rect();
        let modal_w = (vp.width() - 32.0).min(1020.0).max(340.0);
        let modal_h = (vp.height() - 48.0).min(740.0).max(360.0);
        // Subtle Linear-style backdrop scrim behind centered modal sheet
        egui::Area::new(egui::Id::new("companion_hall_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(vp.min)
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(vp.size(), Sense::click());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 128 } else { 58 }),
                );
                if resp.clicked() {
                    open = false;
                }
            });
        let modal_rect = Rect::from_center_size(vp.center(), Vec2::new(modal_w, modal_h));
        egui::Area::new(egui::Id::new("companion_hall_sheet_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(modal_rect.min)
            .show(ctx, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(modal_rect), |ui| {
                    ui.set_clip_rect(modal_rect);
                    companion_sheet_frame(p).show(ui, |ui| {
                        let inner_w = (modal_w - 32.0).max(400.0);
                        let inner_h = (modal_h - 32.0).max(360.0);
                        ui.set_min_size(Vec2::new(inner_w, inner_h));
                        ui.set_max_width(inner_w);
                        ui.vertical(|ui| {
                            ui.set_width(inner_w);
                            ui.set_max_width(inner_w);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "数码宠物 · 图鉴 {}/{} · 星尘 {}",
                            st.unlocked_species.len(),
                            TOTAL_SPECIES_COUNT,
                            st.stardust
                        ))
                        .color(p.fg)
                        .strong()
                        .size(15.5),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").on_hover_text("关闭").clicked() {
                            open = false;
                        }
                    });
                });
                ui.add_space(8.0);
                // Crisp Apple/Linear Segmented Control Tab Track (wraps cleanly on <720px viewports)
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    Frame::NONE
                        .fill(p.card_elevated)
                        .corner_radius(CornerRadius::same(11))
                        .inner_margin(Margin::same(3))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                                let tabs = [
                                    (CompanionHallTab::Partner, "伙伴与孵化".to_string()),
                                    (CompanionHallTab::Metaverse, "元宇宙广场".to_string()),
                                    (CompanionHallTab::Dex240, format!("240 图鉴 ({})", st.unlocked_species.len())),
                                    (CompanionHallTab::PastureSkills, "牧场·排错·技能".to_string()),
                                    (
                                        CompanionHallTab::StudioDecor,
                                        if st.pending_chests > 0 {
                                            format!("工坊 ({})", st.pending_chests)
                                        } else {
                                            "工坊软装".into()
                                        },
                                    ),
                                    (
                                        CompanionHallTab::RecipesJogress,
                                        format!("奇遇联展 ({}/12)", st.unlocked_recipes.len()),
                                    ),
                                ];
                                for (t_id, t_lbl) in tabs {
                                    let active = self.companion_hall_tab == t_id;
                                    let clicked = if active {
                                        btn_secondary(ui, p, &t_lbl).clicked()
                                    } else {
                                        btn_ghost(ui, p, &t_lbl).clicked()
                                    };
                                    if clicked {
                                        self.companion_hall_tab = t_id;
                                    }
                                }
                            });
                        });
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "换蛋").on_hover_text("更换数码蛋血统").clicked() {
                            self.show_companion_hall = false;
                            self.show_companion_adopt = true;
                        }
                    });
                });
                ui.add_space(6.0);
                hairline_divider(ui, p);
                ui.add_space(10.0);

                if self.companion_hall_tab == CompanionHallTab::Metaverse {
                    self.render_companion_metaverse_tab(ui, ctx, p, &st, time_secs);
                    return;
                }
                if self.companion_hall_tab == CompanionHallTab::PastureSkills {
                    self.render_companion_pasture_tab(ui, p, &st, time_secs);
                    return;
                }
                if self.companion_hall_tab == CompanionHallTab::StudioDecor {
                    self.render_companion_studio_tab(ui, p, &st);
                    return;
                }
                if self.companion_hall_tab == CompanionHallTab::RecipesJogress {
                    self.render_companion_recipes_jogress_tab(ui, ctx, p, &st);
                    return;
                }

                if self.companion_hall_tab == CompanionHallTab::Dex240 {
                    // ========================================================
                    // FULL 240-SPECIES ILLUSTRATED PET ENCYCLOPEDIA (图鉴)
                    // ========================================================
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        studio_text_input(ui, p, &mut self.dex_search, "搜索名称或编号...", false, 146.0);
                        ui.add_space(4.0);
                        if (if self.dex_filter_stage.is_none() { btn_primary(ui, p, "全部") } else { btn_ghost(ui, p, "全部") }).clicked() {
                            self.dex_filter_stage = None;
                        }
                        const STAGE_SHORT: [&str; 8] = ["蛋", "幼年", "成长", "成熟", "稳定", "究极", "超极", "飞升"];
                        for s in EvolutionStage::all() {
                            let sel = self.dex_filter_stage == Some(s);
                            let lbl = STAGE_SHORT[s.index()];
                            if (if sel { btn_primary(ui, p, lbl) } else { btn_ghost(ui, p, lbl) }).clicked() {
                                self.dex_filter_stage = Some(s);
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if (if self.dex_filter_family.is_none() { btn_secondary(ui, p, "全部 10 系") } else { btn_ghost(ui, p, "全部 10 系") }).clicked() {
                            self.dex_filter_family = None;
                        }
                        for f in PetFamily::ALL {
                            let sel = self.dex_filter_family == Some(f);
                            if (if sel { btn_secondary(ui, p, f.label()) } else { btn_ghost(ui, p, f.label()) }).clicked() {
                                self.dex_filter_family = Some(f);
                            }
                        }
                    });
                    ui.add_space(8.0);

                    let q = self.dex_search.trim().to_lowercase();
                    let list: Vec<_> = all_pet_species()
                        .into_iter()
                        .filter(|s| self.dex_filter_stage.map(|fs| fs == s.stage).unwrap_or(true))
                        .filter(|s| self.dex_filter_family.map(|ff| ff == s.family).unwrap_or(true))
                        .filter(|s| {
                            q.is_empty()
                                || s.name.to_lowercase().contains(&q)
                                || s.title.to_lowercase().contains(&q)
                                || format!("#{:03}", s.id).contains(&q)
                        })
                        .collect();

                    ui.label(
                        RichText::new(format!("共展示 {} / {} 种形态（点选任意卡片可预览其外形与进化路线）", list.len(), TOTAL_SPECIES_COUNT))
                            .color(p.fg_subtle)
                            .size(11.0),
                    );
                    ui.add_space(6.0);

                    egui::ScrollArea::vertical()
                        .id_salt("pet_240_dex_scroll")
                        .max_height((modal_h - 280.0).clamp(160.0, 320.0))
                        .show(ui, |ui| {
                        let dex_cols = if modal_w < 580.0 { 2 } else { 4 };
                        for chunk in list.chunks(dex_cols) {
                            ui.columns(dex_cols, |cols| {
                                for (ci, item) in chunk.iter().enumerate() {
                                    let unlocked = st.unlocked_species.contains(&item.id);
                                    let is_sel = self.dex_selected_species == Some(item.id);
                                    let is_cur = sp.id == item.id;
                                    let card_resp = Frame::NONE
                                        .fill(if is_sel || is_cur { p.card_selected } else { p.card })
                                        .corner_radius(CornerRadius::same(8))
                                        .stroke(Stroke::new(
                                            if is_sel { 1.5_f32 } else { 1.0_f32 },
                                            if is_sel { p.primary_bg } else if is_cur { p.accent } else { p.border },
                                        ))
                                        .inner_margin(Margin::same(8))
                                        .show(&mut cols[ci], |ui| {
                                            ui.vertical_centered(|ui| {
                                                let (rect, r) = ui.allocate_exact_size(Vec2::splat(66.0), Sense::click());
                                                if ui.is_rect_visible(rect) {
                                                    let (item_p, _) = species_colors(item);
                                                    ui.painter().circle_filled(
                                                        rect.center(),
                                                        28.5,
                                                        if p.is_dark {
                                                            egui::Color32::from_rgba_unmultiplied(item_p.r(), item_p.g(), item_p.b(), 44)
                                                        } else {
                                                            egui::Color32::from_rgba_unmultiplied(item_p.r(), item_p.g(), item_p.b(), 58)
                                                        },
                                                    );
                                                    ui.painter().circle_stroke(
                                                        rect.center(),
                                                        28.5,
                                                        Stroke::new(
                                                            1.0_f32,
                                                            egui::Color32::from_rgba_unmultiplied(item_p.r(), item_p.g(), item_p.b(), 95),
                                                        ),
                                                    );
                                                    paint_species_creature(
                                                        ui.painter(),
                                                        rect.center(),
                                                        23.5,
                                                        item,
                                                        0.65,
                                                        if is_sel { CompanionAction::Celebrating } else { CompanionAction::Idle },
                                                        time_secs + (item.id as f64) * 0.13,
                                                        0,
                                                        r.hovered() || is_sel,
                                                        false,
                                                        false,
                                                    );
                                                }
                                                ui.label(
                                                    RichText::new(format!("#{:03} {}", item.id, truncate_chars(&item.name, 7)))
                                                        .color(if unlocked || is_sel { p.fg } else { p.fg_muted })
                                                        .strong()
                                                        .size(11.2),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {}{}",
                                                        item.stage.label(),
                                                        item.family.label(),
                                                        if unlocked { " · 已收录" } else { "" }
                                                    ))
                                                    .color(if unlocked { p.success_fg } else { p.fg_subtle })
                                                    .size(9.8),
                                                );
                                                r
                                            })
                                            .inner
                                        });
                                    if card_resp.response.interact(Sense::click()).clicked() || card_resp.inner.clicked() {
                                        self.dex_selected_species = Some(item.id);
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }
                    });

                    // Live Selected Species Preview & 8-Stage Lineage Strip
                    let sel_id = self.dex_selected_species.unwrap_or(sp.id).clamp(1, TOTAL_SPECIES_COUNT as u16);
                    let sel_sp = get_species_by_id(sel_id);
                    let sel_unlocked = st.unlocked_species.contains(&sel_sp.id);
                    let (lo_xp, _) = sel_sp.stage.threshold_range();
                    ui.add_space(8.0);
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::hover());
                                paint_species_creature(
                                    ui.painter(),
                                    rect.center(),
                                    23.0,
                                    &sel_sp,
                                    0.72,
                                    CompanionAction::Celebrating,
                                    time_secs,
                                    0,
                                    true,
                                    false,
                                    false,
                                );
                                ui.add_space(10.0);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("#{:03} {}", sel_sp.id, sel_sp.name))
                                                .color(p.fg)
                                                .strong()
                                                .size(13.2),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "· {} · {} · {} XP · {}",
                                                sel_sp.stage.label(),
                                                sel_sp.title,
                                                lo_xp,
                                                if sel_unlocked { "已收录" } else { "待进化解锁" }
                                            ))
                                            .color(if sel_unlocked { p.success_fg } else { p.fg_subtle })
                                            .size(10.8),
                                        );
                                    });
                                    ui.add_space(3.0);
                                    // Lineage preview for this family
                                    let lineage: Vec<String> = EvolutionStage::all()
                                        .into_iter()
                                        .map(|s| resolve_species(sel_sp.family, s, &st.genes).name)
                                        .collect();
                                    ui.label(
                                        RichText::new(format!("血统路线：{}", lineage.join(" → ")))
                                            .color(p.fg_muted)
                                            .size(10.4),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if btn_secondary(ui, p, "切换此血统蛋")
                                        .on_hover_text(format!("领养「{}」开启 {} 系进化线（已收录图鉴永久保留）", sel_sp.family.egg_title(), sel_sp.family.label()))
                                        .clicked()
                                    {
                                        match self.orch.adopt_egg_family(sel_sp.family, sel_sp.family.egg_title().into()) {
                                            Ok(next_st) => {
                                                self.companion_hall_tab = CompanionHallTab::Partner;
                                                self.set_toast(format!("已切换至「{}」({}系)，已收录图鉴全部保留", next_st.display_name(), sel_sp.family.label()));
                                            }
                                            Err(e) => self.set_toast(format!("切换失败: {}", e)),
                                        }
                                    }
                                });
                            });
                        });
                    return;
                }

                // ============================================================
                // CURRENT PARTNER, HATCHING INCUBATOR & 8-STAGE EVOLUTION MAP
                // ============================================================
                egui::ScrollArea::vertical()
                    .id_salt("pet_partner_roadmap_scroll")
                    .max_width(modal_w - 32.0)
                    .max_height((modal_h - 110.0).max(380.0))
                    .show(ui, |ui| {
                ui.set_max_width(modal_w - 44.0);
                ui.horizontal(|ui| {
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::same(6))
                        .show(ui, |ui| {
                            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(108.0), Sense::click());
                            paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs, true);
                            paint_species_creature_tiered(
                                ui.painter(),
                                rect.center(),
                                36.0,
                                &sp,
                                prog,
                                live_action,
                                st.motion_tier,
                                time_secs,
                                1,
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
                                rect.center(),
                                38.0,
                                shown_acc,
                                st.shiny_species.contains(&sp.id),
                                time_secs,
                            );
                            if resp.on_hover_text("轻点互动 (+2 XP)").clicked() {
                                let msg = self.orch.pet_companion();
                                self.set_toast(msg);
                            }
                        });

                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let shiny_mark = if st.shiny_species.contains(&sp.id) { " ✦" } else { "" };
                            ui.label(RichText::new(format!("#{:03} {}{}", sp.id, sp.name, shiny_mark)).color(p.fg).strong().size(17.0));
                            if stage == EvolutionStage::Egg {
                                pill_badge(ui, p, egg_craft_badge(st.family), Tone::Brand);
                            }
                            ui.label(
                                RichText::new(format!("· {} · {} · {}", stage.label(), st.nature.label(), sp.title))
                                    .color(p.fg_muted)
                                    .size(11.8),
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "第 {} 代 · 羁绊 Lv.{} · 心情 {}% ({}) · {} XP · 星尘 {} · 勋章 {}/{}",
                                st.generation,
                                st.bond_level(),
                                st.mood,
                                st.mood_label(),
                                st.xp,
                                st.stardust,
                                st.achievements.len(),
                                ALL_PET_ACHIEVEMENTS.len()
                            ))
                            .color(p.fg_subtle)
                            .size(11.0),
                        );
                        ui.add_space(6.0);
                        if let Some(b) = live_bubble {
                            ui.label(RichText::new(format!("「{}」", b)).color(p.fg).size(11.6));
                            ui.add_space(5.0);
                        }
                        ui.horizontal_wrapped(|ui| {
                            if stage == EvolutionStage::Egg {
                                if btn_accent(ui, p, "破壳孵化为宠物").clicked() {
                                    match self.orch.hatch_companion_egg(true) {
                                        Ok(hatched_sp) => self.set_toast(format!("破壳成功！诞生了 #{:03}「{}」", hatched_sp.id, hatched_sp.name)),
                                        Err(e) => self.set_toast(e),
                                    }
                                }
                            } else if btn_primary(ui, p, "轻抚互动 (+2 XP)").clicked() {
                                let msg = self.orch.pet_companion();
                                self.set_toast(msg);
                            }
                            let focus_lbl = if let Some(rem) = focus_rem {
                                format!("专注中 {:02}:{:02}", rem / 60, rem % 60)
                            } else {
                                "开启 25m 陪读钟".into()
                            };
                            if btn_secondary(ui, p, &focus_lbl).clicked() {
                                if focus_rem.is_some() {
                                    self.orch.cancel_companion_focus_timer();
                                    self.set_toast("已取消专注陪读钟");
                                } else {
                                    self.orch.start_companion_focus_timer(25);
                                    self.set_toast("宠物已戴上耳机，开始 25 分钟免打扰陪读");
                                }
                            }
                            if st.pending_chests > 0 && btn_secondary(ui, p, &format!("开礼盒 ({})", st.pending_chests)).clicked() {
                                match self.orch.open_companion_chest() {
                                    Ok(msg) => self.set_toast(msg),
                                    Err(e) => self.set_toast(e),
                                }
                            }
                            if btn_ghost(ui, p, "敲代码").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Coding, 5);
                            }
                            if btn_ghost(ui, p, "扫视").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Searching, 5);
                            }
                            if btn_ghost(ui, p, "催拍板").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::NeedsApproval, 6);
                            }
                            if btn_ghost(ui, p, "举盾").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Guarding, 5);
                            }
                            if btn_ghost(ui, p, "小憩").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Sleeping, 6);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("动作档位").color(p.fg_subtle).size(11.0));
                            for tier in PetMotionTier::all() {
                                let active = st.motion_tier == tier;
                                let r = if active {
                                    btn_accent(ui, p, tier.label_zh())
                                } else {
                                    btn_ghost(ui, p, tier.label_zh())
                                };
                                if r.clicked() {
                                    if let Ok(next) = self.orch.set_companion_motion_tier(tier) {
                                        st = next;
                                        self.set_toast(format!("桌宠动作节奏已切换为「{}」", tier.label_zh()));
                                    }
                                }
                            }
                            ui.label(
                                RichText::new(format!("· {}", live_action.status_text()))
                                    .color(p.fg_subtle)
                                    .size(10.6),
                            );
                        });
                    });
                });

                ui.add_space(10.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);

                // High-Stickiness 2-Column Block: Guilt-Free Streak & Daily 3 Quests + Command-Aware Stance Echo
                let ret_hub = self.orch.pet_retention_hub();
                let done_q = ret_hub.completed_quest_count();
                ui.columns(2, |cols| {
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(11))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(&mut cols[0], |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("每日连击与轻任务").color(p.fg).strong().size(12.6));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        pill_badge(
                                            ui,
                                            p,
                                            &format!("连击 {}天 · {}盾", ret_hub.streak_days, ret_hub.freeze_shields),
                                            Tone::Orange,
                                        );
                                    });
                                });
                                ui.add_space(5.0);
                                for q in &ret_hub.quests {
                                    ui.horizontal(|ui| {
                                        let mark = if q.claimed { "✓" } else { "○" };
                                        let col = if q.claimed { p.success_fg } else { p.fg_subtle };
                                        ui.label(RichText::new(mark).color(col).strong().size(11.6));
                                        ui.label(
                                            RichText::new(&q.title)
                                                .color(if q.claimed { p.fg_muted } else { p.fg })
                                                .size(11.0),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(
                                                RichText::new(if q.claimed {
                                                    "已完成".into()
                                                } else {
                                                    format!("+{}★ +{}XP", q.reward_stardust, q.reward_xp)
                                                })
                                                .color(if q.claimed { p.success_fg } else { p.accent_fg })
                                                .size(10.0),
                                            );
                                        });
                                    });
                                }
                                ui.add_space(4.0);
                                let bonus_txt = if ret_hub.daily_chest_claimed {
                                    "✓ 今日 3 项全勤达成！已自动发放盲盒宝箱 +25★".to_string()
                                } else {
                                    format!("今日进度 {}/3 · 全勤自动送 +1 盲盒宝箱与 +25★", done_q)
                                };
                                ui.label(RichText::new(bonus_txt).color(p.fg_subtle).size(10.2));
                            });
                        });

                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(11))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(&mut cols[1], |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("指令实时表态回响").color(p.fg).strong().size(12.6));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_accent(ui, p, "回应它 +5XP").clicked() {
                                            let m = self.orch.reply_to_pet_stance();
                                            self.set_toast(m);
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                if let Some(ref latest) = ret_hub.latest_reaction {
                                    Frame::NONE
                                        .fill(p.card_elevated)
                                        .corner_radius(CornerRadius::same(8))
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .inner_margin(Margin::symmetric(8, 6))
                                        .show(ui, |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                pill_badge(ui, p, &latest.stance_badge, Tone::Brand);
                                                ui.label(RichText::new(&latest.speech).color(p.fg).size(11.0));
                                            });
                                        });
                                } else {
                                    ui.label(
                                        RichText::new("在对话框发送任何指令，宠物都会根据性格与内容实时做出专属表态。")
                                            .color(p.fg_muted)
                                            .size(10.6),
                                    );
                                }
                                ui.add_space(5.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                    ui.label(RichText::new("试玩:").color(p.fg_subtle).size(10.2));
                                    for (lbl, sample) in [
                                        ("报错排查", "这个接口报错 panic 了帮我排查"),
                                        ("奥卡姆删码", "帮我重构精简掉多余抽象"),
                                        ("高危强推", "git push --force 删库上线"),
                                        ("大白话学", "原理看不懂用费曼大白话教我"),
                                        ("夸夸它", "太棒了完美搞定谢谢！"),
                                    ] {
                                        if btn_ghost(ui, p, lbl).clicked() {
                                            let r = self.orch.pet_react_to_command(sample, false);
                                            self.set_toast(format!("【{}】{}", r.stance_badge, r.speech));
                                        }
                                    }
                                });
                            });
                        });
                });

                ui.add_space(10.0);
                // Interactive Visual 8-Stage Evolution Roadmap & 4-Gene Branch Simulator
                self.render_evolution_roadmap_section(ui, p, &st, primary, time_secs);

                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("行为基因（决定进化分支）").color(p.fg).strong().size(12.0));
                    cols[0].add_space(4.0);
                    let max_g = st.genes.coding.max(st.genes.guard).max(st.genes.command).max(st.genes.explore).max(10) as f32;
                    for (lbl, val, col) in [
                        ("编码", st.genes.coding, primary),
                        ("守卫", st.genes.guard, p.warning_fg),
                        ("统御", st.genes.command, p.success_fg),
                        ("探索", st.genes.explore, p.accent_fg),
                    ] {
                        let bar_w = (cols[0].available_width() - 14.0).max(80.0);
                        cols[0].allocate_ui(Vec2::new(bar_w, 16.0), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(lbl).color(p.fg_muted).size(11.0));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{}", val)).monospace().color(p.fg).size(10.6));
                                });
                            });
                        });
                        let (r, _) = cols[0].allocate_exact_size(Vec2::new(bar_w, 4.0), Sense::hover());
                        cols[0].painter().rect_filled(r, CornerRadius::same(2), p.border);
                        if val > 0 {
                            let fw = (bar_w * (val as f32 / max_g)).clamp(4.0, bar_w);
                            cols[0].painter().rect_filled(Rect::from_min_size(r.min, Vec2::new(fw, 4.0)), CornerRadius::same(2), col);
                        }
                        cols[0].add_space(5.0);
                    }

                    cols[1].label(RichText::new("专属口头禅 · 成就勋章 · 暗号小谜题").color(p.fg).strong().size(12.0));
                    cols[1].add_space(4.0);
                    cols[1].horizontal(|ui| {
                        studio_text_input(ui, p, &mut self.pet_catchphrase_input, "设置宠物口头禅（如：先写单测再提交）", false, (ui.available_width() - 62.0).max(110.0));
                        if btn_secondary(ui, p, "保存").clicked() {
                            match self.orch.set_companion_catchphrase(&self.pet_catchphrase_input) {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                    cols[1].add_space(5.0);
                    cols[1].horizontal_wrapped(|ui| {
                        for ach in ALL_PET_ACHIEVEMENTS {
                            let got = st.achievements.iter().any(|a| a == ach.id);
                            let lbl = if got {
                                format!("✓ {}", ach.title)
                            } else {
                                format!("○ {}", ach.title)
                            };
                            let resp = ui.scope(|ui| {
                                pill_badge(
                                    ui,
                                    p,
                                    &lbl,
                                    if got { Tone::Success } else { Tone::Neutral },
                                );
                            }).response;
                            resp.on_hover_text(format!(
                                "{} · 奖励 +{} 星尘{}",
                                ach.condition_text,
                                ach.reward_stardust,
                                if got { " (已解锁)" } else { "" }
                            ));
                        }
                    });
                    cols[1].add_space(6.0);
                    let riddle = self.orch.current_companion_riddle();
                    cols[1].add(
                        egui::Label::new(
                            RichText::new(format!("极客暗号 #{}：{}", riddle.id + 1, riddle.question))
                                .color(p.fg)
                                .size(10.8),
                        )
                        .wrap(),
                    );
                    cols[1].add_space(3.0);
                    cols[1].horizontal_wrapped(|ui| {
                        for (c_idx, choice) in riddle.choices.iter().enumerate() {
                            if btn_ghost(ui, p, choice).clicked() {
                                let (ok, msg) = self.orch.answer_companion_riddle(riddle.id, c_idx);
                                self.pet_quiz_feedback = Some((ok, msg.clone()));
                                self.set_toast(msg);
                            }
                        }
                    });
                    if let Some((ok, ref fb)) = self.pet_quiz_feedback {
                        cols[1].label(
                            RichText::new(truncate_chars(fb, 90))
                                .color(if ok { p.success_fg } else { p.warning_fg })
                                .size(10.4),
                        );
                    }
                    cols[1].add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("pet_diary_scroll").max_height(64.0).show(&mut cols[1], |ui| {
                        for line in st.diary.iter().take(6) {
                            ui.label(RichText::new(line).color(p.fg_muted).size(10.4));
                            ui.add_space(2.0);
                        }
                    });
                });

                // Stage 7 Ascended Prestige + Hall of Fame
                if stage == EvolutionStage::Ascended || !st.hall_of_fame.is_empty() {
                    ui.add_space(6.0);
                    hairline_divider(ui, p);
                    ui.add_space(6.0);
                    if stage == EvolutionStage::Ascended {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("二周目传代新蛋：").color(p.fg).strong().size(11.6));
                            for f in PetFamily::ALL {
                                let sel = self.ascend_next_family == f;
                                if (if sel { btn_secondary(ui, p, f.label()) } else { btn_ghost(ui, p, f.label()) }).clicked() {
                                    self.ascend_next_family = f;
                                }
                            }
                            if btn_primary(ui, p, "飞升传代").clicked() {
                                match self.orch.ascend_companion_new_family(self.ascend_next_family, String::new()) {
                                    Ok(next_st) => self.set_toast(format!("已荣登飞升殿堂，开启第 {} 代「{}」", next_st.generation, next_st.display_name())),
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        });
                    }
                    if !st.hall_of_fame.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("飞升殿堂：{}", st.hall_of_fame.join("  ·  ")))
                                .color(p.fg_muted)
                                .size(10.8),
                        );
                    }
                }

                ui.add_space(6.0);
                hairline_divider(ui, p);
                ui.add_space(6.0);
                // Bottom-Right Floating Desktop Egg Electronic Pet Mode Toggle!
                ui.horizontal(|ui| {
                    ui.label(RichText::new("右下角悬浮电子宠物").color(p.fg).strong().size(11.8));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        for fm in [FloatingPetMode::Off, FloatingPetMode::WindowCorner, FloatingPetMode::DesktopCorner] {
                            let active = st.floating_mode == fm;
                            let r = if active {
                                btn_accent(ui, p, fm.label_zh())
                            } else {
                                btn_ghost(ui, p, fm.label_zh())
                            };
                            if r.clicked() {
                                if let Ok(next) = self.orch.set_floating_pet_mode(fm) {
                                    st = next;
                                    self.set_toast(format!("悬浮电子宠物已设为：{}", fm.label_zh()));
                                }
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                let mut changed = false;
                changed |= studio_toggle_row(ui, p, "静默陪伴", "保留实时动作，关闭主动提醒文字", &mut st.muted);
                changed |= studio_toggle_row(ui, p, "收起到左下角", "腾出左侧栏空间，点击左下角图标可随时打开", &mut st.minimized);
                if changed {
                    let _ = self.orch.save_companion_state(&st);
                }
                    });
                        });
                    });
                });
            });

        if !open {
            self.show_companion_hall = false;
        }
    }
}
