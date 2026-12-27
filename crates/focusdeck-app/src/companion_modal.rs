//! Digital Egg First-Launch Adoption Ceremony & Evolution Hall / Gene Atlas Modals.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    archetype_palette, btn_ghost, btn_primary, btn_secondary, hairline_divider,
    paint_companion_creature, pill_badge, studio_text_input, studio_toggle_row, Tone,
};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, Rect, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{CompanionAction, EggArchetype, EvolutionStage, GeneAxis};

impl FocusDeckApp {
    /// First-launch 3-second Digital Egg Adoption Ceremony (zero intrusion; dismissible anytime).
    pub(crate) fn render_companion_adopt_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let time_secs = ctx.input(|i| i.time);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        egui::Window::new("领养你的 FocusDeck 专注数码蛋")
            .collapsible(false)
            .resizable(false)
            .default_width(640.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("挑选一枚陪伴你写代码、调模型、守红线的专属数码蛋。零虚假打卡——随着真实工程功绩累计，它会从「数码蛋」一路进化至「飞升体」！")
                        .color(p.fg_muted)
                        .size(12.0),
                );
                ui.add_space(10.0);

                ui.columns(4, |cols| {
                    for (idx, arch) in EggArchetype::all().iter().enumerate() {
                        let sel = self.adopt_egg_archetype == *arch;
                        let (primary, _, _) = archetype_palette(*arch);
                        let resp = Frame::NONE
                            .fill(if sel { p.card_selected } else { p.card })
                            .corner_radius(CornerRadius::same(10))
                            .stroke(Stroke::new(if sel { 1.8_f32 } else { 1.0_f32 }, if sel { primary } else { p.border }))
                            .inner_margin(Margin::same(10))
                            .show(&mut cols[idx], |ui| {
                                ui.vertical_centered(|ui| {
                                    let (rect, r) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::click());
                                    paint_companion_creature(
                                        ui.painter(),
                                        rect.center(),
                                        26.0,
                                        *arch,
                                        EvolutionStage::Egg,
                                        if sel { 0.72 } else { 0.30 },
                                        if sel { CompanionAction::Celebrating } else { CompanionAction::Idle },
                                        time_secs,
                                        0,
                                        sel || r.hovered(),
                                        sel,
                                        false,
                                    );
                                    ui.add_space(4.0);
                                    ui.label(RichText::new(arch.egg_name()).color(p.fg).strong().size(13.0));
                                    ui.label(RichText::new(arch.creature_name()).color(primary).size(11.0));
                                    ui.add_space(4.0);
                                    ui.label(RichText::new(arch.tagline()).color(p.fg_muted).size(10.2));
                                    ui.add_space(4.0);
                                    ui.label(RichText::new(arch.sample_quote()).color(p.fg_subtle).size(9.8));
                                    r
                                })
                                .inner
                            });
                        if resp.response.interact(Sense::click()).clicked() || resp.inner.clicked() {
                            self.adopt_egg_archetype = *arch;
                            self.adopt_egg_nickname = format!("小{}", arch.egg_name().trim_end_matches('蛋'));
                        }
                    }
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("为它起个昵称：").color(p.fg_muted).size(12.0));
                    studio_text_input(ui, p, &mut self.adopt_egg_nickname, "例如：小炽核 / 禅喵", false, 180.0);
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_primary(ui, p, "缔结契约 · 领养数码蛋").clicked() {
                            let nick = self.adopt_egg_nickname.clone();
                            match self.orch.adopt_companion(self.adopt_egg_archetype, nick) {
                                Ok(st) => {
                                    self.show_companion_adopt = false;
                                    self.set_toast(format!("已领养「{}」，真实编码即可积累 XP 破壳进化！", st.display_name()));
                                }
                                Err(e) => self.set_toast(format!("领养失败: {}", e)),
                            }
                        }
                        if btn_ghost(ui, p, "暂不需要（随时可开启）").clicked() {
                            let _ = self.orch.dismiss_companion_onboarding();
                            self.show_companion_adopt = false;
                        }
                    });
                });
            });
    }

    /// Evolution Hall, 8-Stage Progression Map, 4-Axis Engineering Gene Radar & Emotion Diary.
    pub(crate) fn render_companion_hall_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let mut st = self.orch.companion_state();
        let stage = st.stage();
        let prog = st.stage_progress();
        let (primary, _, _) = archetype_palette(st.archetype);
        let time_secs = ctx.input(|i| i.time);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        let (live_action, live_bubble, show_heart, evolve_flash) = self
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
                )
            })
            .unwrap_or((CompanionAction::Idle, None, false, false));

        let mut open = self.show_companion_hall;
        egui::Window::new("数码蛋进化殿堂 · 工程基因与陪伴日记")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(620.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                // Top Hero: 110x110 Live Animated Showcase + Stats & Actions
                ui.horizontal(|ui| {
                    Frame::NONE
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(12))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(104.0), Sense::click());
                            paint_companion_creature(
                                ui.painter(),
                                rect.center(),
                                38.0,
                                st.archetype,
                                stage,
                                prog,
                                live_action,
                                time_secs,
                                2,
                                resp.hovered(),
                                show_heart,
                                evolve_flash,
                            );
                            if resp.on_hover_text("轻抚互动 (+2 XP)").clicked() {
                                let msg = self.orch.pet_companion();
                                self.set_toast(msg);
                            }
                        });

                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(st.display_name()).color(p.fg).strong().size(17.0));
                            pill_badge(ui, p, stage.label(), Tone::Brand);
                            pill_badge(ui, p, st.genes.dominant_branch(), Tone::Purple);
                            pill_badge(ui, p, &format!("第 {} 代", st.generation), Tone::Neutral);
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · 累计功绩 {} XP（拍板 {} · 挡险 {} · 软压 {}）",
                                st.archetype.creature_name(),
                                stage.unlock_perk(),
                                st.xp,
                                st.tasks_accepted,
                                st.guardrails_blocked,
                                st.compactions_done
                            ))
                            .color(p.fg_muted)
                            .size(11.4),
                        );
                        ui.add_space(6.0);
                        if let Some(b) = live_bubble {
                            Frame::NONE
                                .fill(p.input_bg)
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(Margin::symmetric(10, 5))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("「{}」", b)).color(p.fg).size(11.8));
                                });
                            ui.add_space(6.0);
                        }
                        ui.horizontal_wrapped(|ui| {
                            if btn_primary(ui, p, "♥ 轻抚互动 (+2 XP)").clicked() {
                                let msg = self.orch.pet_companion();
                                self.set_toast(msg);
                            }
                            if btn_secondary(ui, p, "演练：敲代码").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Coding, 5);
                            }
                            if btn_secondary(ui, p, "演练：举盾格挡").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Guarding, 5);
                            }
                            if btn_secondary(ui, p, "演练：撒花庆祝").clicked() {
                                self.orch.set_companion_live_action(CompanionAction::Celebrating, 5);
                            }
                            if btn_ghost(ui, p, "更换蛋原型").clicked() {
                                self.show_companion_hall = false;
                                self.show_companion_adopt = true;
                            }
                        });
                    });
                });

                ui.add_space(10.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);

                // 8-Stage Evolution Ladder (crisp 4x2 equal-width grid — zero awkward wrapping!)
                ui.label(RichText::new("8 阶完整进化路线（真实工程功绩解锁）").color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                for row in EvolutionStage::all().chunks(4) {
                    ui.columns(4, |cols| {
                        for (ci, s) in row.iter().enumerate() {
                            let reached = stage >= *s;
                            let is_cur = stage == *s;
                            let (lo, _) = s.threshold_range();
                            let xp_lbl = if lo >= 1000 {
                                format!("{}k XP", lo / 1000)
                            } else {
                                format!("{} XP", lo)
                            };
                            let (bg, border_c, txt_c) = if is_cur {
                                (p.accent_surface, primary, p.accent_fg)
                            } else if reached {
                                (p.success_surface, p.success, p.success_fg)
                            } else {
                                (p.card, p.border, p.fg_muted)
                            };
                            Frame::NONE
                                .fill(bg)
                                .corner_radius(CornerRadius::same(7))
                                .stroke(Stroke::new(1.0_f32, border_c))
                                .inner_margin(Margin::symmetric(8, 5))
                                .show(&mut cols[ci], |ui| {
                                    ui.horizontal(|ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(RichText::new(s.label()).color(txt_c).strong().size(11.2));
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(RichText::new(&xp_lbl).monospace().color(p.fg_subtle).size(10.0));
                                        });
                                    });
                                });
                        }
                    });
                    ui.add_space(5.0);
                }

                ui.add_space(10.0);
                // 4-Axis Engineering Gene Bars
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("4 维工程基因倾向").color(p.fg).strong().size(12.2));
                    cols[0].add_space(4.0);
                    let max_g = st.genes.coding.max(st.genes.guard).max(st.genes.command).max(st.genes.explore).max(10) as f32;
                    for (lbl, val, col) in [
                        ("编码匠心 (Coding)", st.genes.coding, primary),
                        ("安全守卫 (Guard)", st.genes.guard, p.warning_fg),
                        ("并发统御 (Command)", st.genes.command, p.success_fg),
                        ("探索洞察 (Explore)", st.genes.explore, p.purple_fg),
                    ] {
                        cols[0].horizontal(|ui| {
                            ui.label(RichText::new(lbl).color(p.fg_muted).size(11.0));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{}", val)).monospace().color(p.fg).size(10.8));
                            });
                        });
                        let bw = cols[0].available_width().max(80.0);
                        let (r, _) = cols[0].allocate_exact_size(Vec2::new(bw, 5.0), Sense::hover());
                        cols[0].painter().rect_filled(r, CornerRadius::same(2), p.input_bg);
                        let fw = (bw * (val as f32 / max_g)).clamp(4.0, bw);
                        cols[0].painter().rect_filled(Rect::from_min_size(r.min, Vec2::new(fw, 5.0)), CornerRadius::same(2), col);
                        cols[0].add_space(4.0);
                    }

                    cols[1].label(RichText::new("陪伴成长日记").color(p.fg).strong().size(12.2));
                    cols[1].add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("pet_diary_scroll").max_height(115.0).show(&mut cols[1], |ui| {
                        for line in st.diary.iter().take(8) {
                            ui.label(RichText::new(line).color(p.fg_muted).size(10.6));
                            ui.add_space(2.0);
                        }
                    });
                });

                ui.add_space(8.0);
                hairline_divider(ui, p);
                ui.add_space(6.0);

                // Preferences (Mute / Stealth Minimize / Ascend Prestige)
                let mut changed = false;
                changed |= studio_toggle_row(ui, p, "静默陪伴（不弹气泡提醒）", "保留 60fps 实时动作，但关闭注意力轻推气泡", &mut st.muted);
                changed |= studio_toggle_row(ui, p, "极简隐身模式（缩到左下角应用轨）", "腾出左侧栏完整空间，点击左下角小宠随时展开", &mut st.minimized);
                if changed {
                    let _ = self.orch.save_companion_state(&st);
                }

                if stage == EvolutionStage::Ascended {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        pill_badge(ui, p, "🌟 已达飞升体", Tone::Warning);
                        if btn_primary(ui, p, "荣登殿堂 · 传代领养新蛋").clicked() {
                            let next = EggArchetype::all()[(st.generation as usize) % 4];
                            match self.orch.ascend_companion_new_egg(next, String::new()) {
                                Ok(nst) => self.set_toast(format!("传代成功！开启第 {} 代「{}」", nst.generation, nst.display_name())),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                } else {
                    // Subtle dev/preview helper for testing evolution stages on demand if desired
                    let _ = GeneAxis::Coding;
                }
            });

        if !open {
            self.show_companion_hall = false;
        }
    }
}
