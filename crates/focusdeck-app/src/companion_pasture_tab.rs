//! Modular Tab 5: Tiny Pasture 3-Pet Arena, 60fps Physics Ball Toy, Git Commit Feast,
//! Neko Atsume Snack Bowl & Visitors, Zero-Token Rubber Duck Debugger, 4 Workshop Skills & Daily 3 Cozies.

use crate::state::{FocusDeckApp, MainTab};
use crate::theme::Palette;
use crate::widgets::{
    btn_ghost, btn_primary, btn_secondary, hairline_divider, paint_pet_overlays,
    paint_species_creature, studio_text_input, truncate_chars,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, Pos2, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{CompanionAction, CompanionState};
use focusdeck_core::context_bank::BankCategory;
use focusdeck_core::pet_dex::get_species_by_id;
use focusdeck_core::pet_ecosystem::{CircadianPhase, PetSkill, SnackItem};
use chrono::{Local, Timelike};

impl FocusDeckApp {
    pub(crate) fn render_companion_pasture_tab(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        st: &CompanionState,
        time_secs: f64,
    ) {
        let sp = st.current_species();
        let phase = CircadianPhase::from_hour(Local::now().hour());

        // Step 60fps 2D physics ball toy & check new bounce record
        let (ball_active, ball_x, ball_y, pet_x, ball_bounces, new_record) = self
            .orch
            .companion_rt
            .lock()
            .map(|mut rt| {
                let hit = rt.ball.step();
                (
                    rt.ball.active,
                    rt.ball.x,
                    rt.ball.y,
                    rt.ball.pet_x,
                    rt.ball.bounces,
                    hit,
                )
            })
            .unwrap_or((false, 0.5, 0.25, 0.5, 0, None));
        if let Some(b) = new_record {
            if let Some(msg) = self.orch.record_ball_juggle_score(b) {
                self.set_toast(msg);
            }
        }

        egui::ScrollArea::vertical().id_salt("pet_pasture_scroll").max_height(430.0).show(ui, |ui| {
            // ================================================================
            // 1. Live 60fps Mini Pasture + Physics Ball Arena + Git Commit Feast
            // ================================================================
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "3 宠小牧场与抛球解压（{} · 颠球纪录 {} · 已吃 {} 次 Commit）",
                        phase.label(),
                        st.ball_best_bounces,
                        st.git_commits_fed
                    ))
                    .color(p.fg)
                    .strong()
                    .size(12.0),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, p, "投喂最新 Commit")
                        .on_hover_text("读取当前仓库最新 git commit 喂给伙伴（净删代码触发「删屎山盛宴」双倍星尘！）")
                        .clicked()
                    {
                        match self.orch.feed_companion_from_git() {
                            Ok(Some(r)) => self.set_toast(r.message),
                            Ok(None) => self.set_toast("当前最新 Commit 已经投喂过啦，提交新代码再来喂吧"),
                            Err(e) => self.set_toast(e),
                        }
                    }
                    if btn_primary(ui, p, "抛星尘球").clicked() {
                        if let Ok(mut rt) = self.orch.companion_rt.lock() {
                            rt.ball.toss(0.28 + ((time_secs * 1.3).sin() as f32 * 0.24));
                        }
                    }
                });
            });
            ui.add_space(5.0);

            // Interactive 60fps Pasture Arena (click anywhere to toss ball!)
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    let w = ui.available_width().max(320.0);
                    let (arena, resp) = ui.allocate_exact_size(Vec2::new(w, 94.0), Sense::click());
                    let pnt = ui.painter();

                    // Subtle circadian ambient backdrop tint
                    let sky_tint = match phase {
                        CircadianPhase::Dawn => Color32::from_rgba_unmultiplied(232, 178, 126, 16),
                        CircadianPhase::Day => Color32::from_rgba_unmultiplied(214, 206, 186, 12),
                        CircadianPhase::Dusk => Color32::from_rgba_unmultiplied(208, 124, 86, 18),
                        CircadianPhase::Night => Color32::from_rgba_unmultiplied(112, 134, 176, 18),
                    };
                    pnt.rect_filled(arena, CornerRadius::same(7), sky_tint);
                    // Quiet wooden ground line
                    let floor_y = arena.bottom() - 16.0;
                    pnt.line_segment(
                        [Pos2::new(arena.left() + 8.0, floor_y), Pos2::new(arena.right() - 8.0, floor_y)],
                        Stroke::new(1.0_f32, p.border),
                    );

                    // Click anywhere in arena to toss the physics ball from click X!
                    if resp.clicked() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let nx = ((pos.x - arena.left()) / arena.width()).clamp(0.12, 0.88);
                            if let Ok(mut rt) = self.orch.companion_rt.lock() {
                                rt.ball.toss(nx);
                            }
                        }
                    }

                    // Render up to 2 Pasture Roster buddies strolling peacefully
                    let buddies: Vec<u16> = st
                        .pasture_roster
                        .iter()
                        .copied()
                        .filter(|&id| id != sp.id)
                        .take(2)
                        .collect();
                    for (idx, bid) in buddies.iter().enumerate() {
                        let bsp = get_species_by_id(*bid);
                        let base_x = if idx == 0 { 0.20 } else { 0.80 };
                        let drift = (time_secs as f32 * (0.45 + idx as f32 * 0.15)).sin() * 0.07;
                        let bc = Pos2::new(arena.left() + arena.width() * (base_x + drift), floor_y - 16.0);
                        paint_species_creature(
                            pnt,
                            bc,
                            16.0,
                            &bsp,
                            0.6,
                            CompanionAction::Idle,
                            time_secs + idx as f64 * 1.1,
                            0,
                            false,
                            false,
                            false,
                        );
                    }

                    // Render active visiting pet (Neko Atsume!) if present
                    if let Some(vid) = st.current_visitor_id {
                        let vsp = get_species_by_id(vid);
                        let vc = Pos2::new(arena.right() - 44.0, floor_y - 15.0);
                        paint_species_creature(pnt, vc, 14.0, &vsp, 0.5, CompanionAction::Celebrating, time_secs + 0.7, 0, true, false, false);
                        pnt.text(
                            Pos2::new(vc.x, arena.top() + 12.0),
                            egui::Align2::CENTER_CENTER,
                            format!("访客 {}", truncate_chars(&vsp.name, 5)),
                            egui::FontId::proportional(9.5),
                            p.fg_subtle,
                        );
                    }

                    // Render Main Pet (chases ball when ball is active!)
                    let main_nx = if ball_active {
                        pet_x
                    } else {
                        0.50 + (time_secs as f32 * 0.35).sin() * 0.10
                    };
                    let mc = Pos2::new(arena.left() + arena.width() * main_nx, floor_y - 20.0);
                    paint_species_creature(
                        pnt,
                        mc,
                        21.0,
                        &sp,
                        st.stage_progress(),
                        if ball_active { CompanionAction::Celebrating } else { CompanionAction::Idle },
                        time_secs,
                        0,
                        ball_active,
                        false,
                        st.chroma_species.contains(&sp.id),
                    );
                    paint_pet_overlays(
                        pnt,
                        mc,
                        21.0,
                        st.equipped_accessory,
                        st.shiny_species.contains(&sp.id),
                        time_secs,
                    );

                    // Render bouncing physics ball!
                    if ball_active {
                        let bx = arena.left() + arena.width() * ball_x;
                        let by = arena.top() + 10.0 + (floor_y - arena.top() - 16.0) * ball_y;
                        pnt.circle_filled(Pos2::new(bx, by), 6.0, Color32::from_rgb(228, 166, 98));
                        pnt.circle_filled(Pos2::new(bx - 1.8, by - 1.8), 2.0, Color32::from_rgb(252, 232, 198));
                        pnt.text(
                            Pos2::new(arena.left() + 12.0, arena.top() + 12.0),
                            egui::Align2::LEFT_CENTER,
                            format!("连击 {} 次", ball_bounces),
                            egui::FontId::monospace(10.5),
                            p.warning_fg,
                        );
                    } else {
                        pnt.text(
                            Pos2::new(arena.left() + 12.0, arena.top() + 12.0),
                            egui::Align2::LEFT_CENTER,
                            "点空白处抛出星尘球，等编译时陪伙伴颠球解压",
                            egui::FontId::proportional(10.0),
                            p.fg_subtle,
                        );
                    }
                });

            // 3-Pet Pasture Roster & Chroma Cross-Breeding quick strip
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("牧场常驻 (最多3只):").color(p.fg_muted).size(10.8));
                for &sid in st.unlocked_species.iter().take(6) {
                    let s = get_species_by_id(sid);
                    let in_p = st.pasture_roster.contains(&sid);
                    let lbl = if in_p { format!("● {}", s.name) } else { s.name };
                    let r = if in_p { btn_secondary(ui, p, &lbl) } else { btn_ghost(ui, p, &lbl) };
                    if r.clicked() {
                        match self.orch.toggle_companion_pasture(sid) {
                            Ok(m) => self.set_toast(m),
                            Err(e) => self.set_toast(e),
                        }
                    }
                }
                if st.unlocked_species.len() >= 2 {
                    let pa = st.unlocked_species[0];
                    let pb = st.unlocked_species[st.unlocked_species.len() - 1];
                    if btn_secondary(ui, p, "双宠混血培育虹彩蛋 (60星尘)")
                        .on_hover_text("继承 10% 四维基因 + 双色虹彩变异 + XP 成长 +15%")
                        .clicked()
                    {
                        match self.orch.breed_companion_chroma_egg(pa, pb) {
                            Ok(m) => self.set_toast(m),
                            Err(e) => self.set_toast(e),
                        }
                    }
                }
            });

            ui.add_space(8.0);
            hairline_divider(ui, p);
            ui.add_space(7.0);

            // ================================================================
            // 2. Neko Atsume Snack Bowl & Rare Visitors (2 columns with Daily 3)
            // ================================================================
            ui.columns(2, |cols| {
                cols[0].allocate_ui(Vec2::new((cols[0].available_width() - 10.0).max(160.0), 18.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("后院零食盆 · 吸引访客串门").color(p.fg).strong().size(11.8));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_secondary(ui, p, "看看谁来了").clicked() {
                                match self.orch.check_companion_visitor() {
                                    Ok(m) => self.set_toast(m),
                                    Err(e) => self.set_toast(e),
                                }
                            }
                        });
                    });
                });
                cols[0].add_space(4.0);
                let bowl_lbl = match st.active_snack {
                    Some(sn) => format!("当前食盆：{}（剩 {} 份）", sn.label(), st.snack_uses_left),
                    None => "当前食盆空着，选一样零食摆上即可招来其他血统访客".into(),
                };
                cols[0].label(RichText::new(bowl_lbl).color(p.fg_subtle).size(10.2));
                cols[0].add_space(4.0);
                cols[0].horizontal_wrapped(|ui| {
                    for &sn in &SnackItem::ALL {
                        if btn_ghost(ui, p, &format!("{} ({})", sn.label(), sn.cost())).clicked() {
                            match self.orch.place_companion_snack(sn) {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });
                if !st.visitors.is_empty() {
                    cols[0].add_space(3.0);
                    let v_line: Vec<String> = st
                        .visitors
                        .iter()
                        .take(3)
                        .map(|v| format!("{}({}/3)", v.name, v.visits.min(3)))
                        .collect();
                    cols[0].label(RichText::new(format!("访客足迹：{}", v_line.join(" · "))).color(p.fg_muted).size(10.0));
                }

                // Right column: Daily 3 Guilt-Free Cozies
                cols[1].label(RichText::new("今日 3 件小确幸（无惩罚，全成掉礼盒）").color(p.fg).strong().size(11.8));
                cols[1].add_space(4.0);
                for (done, txt) in [
                    (st.daily_commit, "提交 1 次代码并投喂伙伴"),
                    (st.daily_bank, "通过上下文银行 `#` 复用 1 次资产"),
                    (st.daily_focus, "完成 1 轮宠物 25m 专注钟"),
                ] {
                    cols[1].label(
                        RichText::new(format!("{} {}", if done { "✓" } else { "○" }, txt))
                            .color(if done { p.success_fg } else { p.fg_muted })
                            .size(10.8),
                    );
                }
                if st.daily_reward_claimed {
                    cols[1].label(RichText::new("今日小确幸礼盒已入袋").color(p.success_fg).size(10.2));
                }
            });

            ui.add_space(8.0);
            hairline_divider(ui, p);
            ui.add_space(7.0);

            // ================================================================
            // 3. Zero-Token Rubber Duck Pet Debugger
            // ================================================================
            ui.label(RichText::new("零 Token 小黄鸭排错（按伙伴性格用 3 个问题帮你理清根因）").color(p.fg).strong().size(11.8));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                studio_text_input(
                    ui,
                    p,
                    &mut self.duck_issue_input,
                    "卡在哪里了？跟伙伴吐槽一句（如：异步任务超时、SQLite 读取为空、UI 遮挡）...",
                    false,
                    (ui.available_width() - 96.0).max(200.0),
                );
                if btn_primary(ui, p, "向它吐槽").clicked() && !self.duck_issue_input.trim().is_empty() {
                    let q = self.duck_issue_input.clone();
                    self.duck_reply = Some(self.orch.rubber_duck_with_companion(&q));
                }
            });
            if let Some(ref rep) = self.duck_reply.clone() {
                ui.add_space(5.0);
                Frame::NONE
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(8))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.label(RichText::new(&rep.opening).color(p.fg).strong().size(11.0));
                        for q in &rep.questions {
                            ui.label(RichText::new(q).color(p.fg_muted).size(10.6));
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if btn_ghost(ui, p, "存入上下文银行 #repro").clicked() {
                                let _ = self.orch.save_bank_entry(
                                    None,
                                    "duck-repro",
                                    "小黄鸭排错清单",
                                    BankCategory::DebugContext,
                                    &rep.repro_draft,
                                    true,
                                    vec!["小黄鸭".into()],
                                    false,
                                    rep.repro_draft.chars().count(),
                                );
                                self.set_toast("已存入上下文银行 #duck-repro");
                            }
                            if btn_ghost(ui, p, "带入主会话继续排查").clicked() {
                                self.chat_input = rep.repro_draft.clone();
                                self.show_companion_hall = false;
                                self.tab = MainTab::Chat;
                                self.set_toast("已将排错结构填入主会话输入框");
                            }
                        });
                    });
            }

            ui.add_space(8.0);
            hairline_divider(ui, p);
            ui.add_space(7.0);

            // ================================================================
            // 4. 4 Practical Workshop Pet Skills Tree
            // ================================================================
            ui.horizontal(|ui| {
                ui.label(RichText::new("宠物工位实用技能（永久生效，本地零 Token）").color(p.fg).strong().size(11.8));
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if st.unlocked_skills.contains(&PetSkill::AutoForager) && st.pending_chests > 0 {
                        if btn_secondary(ui, p, &format!("静默拾荒：全开 {} 礼盒", st.pending_chests)).clicked() {
                            match self.orch.forage_all_companion_chests() {
                                Ok(m) => self.set_toast(m),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });
            });
            ui.add_space(5.0);
            for row in PetSkill::ALL.chunks(2) {
                ui.columns(2, |cols| {
                    for (ci, &sk) in row.iter().enumerate() {
                        let owned = st.unlocked_skills.contains(&sk);
                        Frame::NONE
                            .fill(if owned { p.card_selected } else { p.card })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, if owned { p.success_fg } else { p.border }))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(&mut cols[ci], |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(sk.label()).color(p.fg).strong().size(11.4));
                                        ui.label(RichText::new(sk.desc()).color(p.fg_muted).size(9.8));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if owned {
                                            ui.label(RichText::new("生效中").color(p.success_fg).size(10.0));
                                        } else if btn_secondary(ui, p, &format!("学习 · {}", sk.cost()))
                                            .on_hover_text(format!("需达到「{}」", sk.required_stage().label()))
                                            .clicked()
                                        {
                                            match self.orch.unlock_companion_skill(sk) {
                                                Ok(m) => self.set_toast(m),
                                                Err(e) => self.set_toast(e),
                                            }
                                        }
                                    });
                                });
                            });
                    }
                });
                ui.add_space(4.0);
            }
        });
    }
}
