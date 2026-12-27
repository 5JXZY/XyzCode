//! Modular Companion Retention Tabs (Tab 3: Workshop Decor & Mystery Chests, Tab 4: 12 Secret Recipes & Offline Jogress Share).
//! Keeps `companion_modal.rs` lean and maintains calm, tactile matte craft design.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{btn_ghost, btn_primary, btn_secondary, hairline_divider, studio_text_input};
use eframe::egui::{self, Align, CornerRadius, Frame, Margin, RichText, Stroke};
use focusdeck_core::companion::CompanionState;
use focusdeck_core::pet_retention::{all_secret_recipes, HabitatDecor, PetAccessory};

impl FocusDeckApp {
    /// Tab 3: Workshop Stardust, Mystery Chests, 6 Habitat Decors, 6 Pet Accessories & Souvenirs/Postcards.
    pub(crate) fn render_companion_studio_tab(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        st: &CompanionState,
    ) {
        // Top quiet summary bar + Open Mystery Chest CTA
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("工坊星尘 {}", st.stardust)).color(p.fg).strong().size(13.0));
                    ui.label(
                        RichText::new(format!(
                            "· 待开礼盒 {} · 探险 {}%（已完成 {} 次）· 专注 {} 轮",
                            st.pending_chests, st.adventure_progress, st.adventures_completed, st.focus_sessions_done
                        ))
                        .color(p.fg_muted)
                        .size(11.4),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let lbl = if st.pending_chests > 0 {
                            format!("开启礼盒 ({})", st.pending_chests)
                        } else {
                            "暂无礼盒".into()
                        };
                        let resp = if st.pending_chests > 0 {
                            btn_primary(ui, p, &lbl)
                        } else {
                            btn_secondary(ui, p, &lbl)
                        };
                        if resp.clicked() {
                            match self.orch.open_companion_chest() {
                                Ok(msg) => self.set_toast(msg),
                                Err(e) => self.set_toast(e),
                            }
                        }
                    });
                });
            });

        ui.add_space(10.0);
        egui::ScrollArea::vertical().id_salt("pet_studio_scroll").max_height(390.0).show(ui, |ui| {
            // 1. 6 Habitat Micro-Scene Decors
            ui.label(RichText::new("侧栏栖息窝软装（可多件同时摆放）").color(p.fg).strong().size(12.2));
            ui.add_space(5.0);
            for row in HabitatDecor::ALL.chunks(3) {
                ui.columns(3, |cols| {
                    for (ci, &decor) in row.iter().enumerate() {
                        let owned = st.unlocked_decors.contains(&decor);
                        let equipped = st.equipped_decors.contains(&decor);
                        Frame::NONE
                            .fill(if equipped { p.card_selected } else { p.card })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, if equipped { p.primary_bg } else { p.border }))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(&mut cols[ci], |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(decor.label()).color(p.fg).strong().size(11.6));
                                        let sub = if equipped {
                                            "已摆上"
                                        } else if owned {
                                            "已拥有"
                                        } else {
                                            "未解锁"
                                        };
                                        ui.label(
                                            RichText::new(if owned { sub.to_string() } else { format!("{} 星尘", decor.cost()) })
                                                .color(if equipped { p.success_fg } else { p.fg_subtle })
                                                .size(10.0),
                                        );
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        let act_lbl = if equipped { "收起" } else if owned { "摆放" } else { "解锁" };
                                        let r = if equipped {
                                            btn_ghost(ui, p, act_lbl)
                                        } else {
                                            btn_secondary(ui, p, act_lbl)
                                        };
                                        if r.clicked() {
                                            match self.orch.buy_or_toggle_decor(decor) {
                                                Ok(msg) => self.set_toast(msg),
                                                Err(e) => self.set_toast(e),
                                            }
                                        }
                                    });
                                });
                            });
                    }
                });
                ui.add_space(5.0);
            }

            ui.add_space(8.0);
            // 2. 6 Wearable Pet Accessories
            ui.label(RichText::new("伙伴随身配饰（所有 240 种形态均可佩戴）").color(p.fg).strong().size(12.2));
            ui.add_space(5.0);
            for row in PetAccessory::ALL.chunks(3) {
                ui.columns(3, |cols| {
                    for (ci, &acc) in row.iter().enumerate() {
                        let owned = st.unlocked_accessories.contains(&acc);
                        let equipped = st.equipped_accessory == Some(acc);
                        Frame::NONE
                            .fill(if equipped { p.card_selected } else { p.card })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, if equipped { p.primary_bg } else { p.border }))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(&mut cols[ci], |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(acc.label()).color(p.fg).strong().size(11.6));
                                        ui.label(
                                            RichText::new(if equipped {
                                                "佩戴中".to_string()
                                            } else if owned {
                                                "已拥有".to_string()
                                            } else {
                                                format!("{} 星尘", acc.cost())
                                            })
                                            .color(if equipped { p.success_fg } else { p.fg_subtle })
                                            .size(10.0),
                                        );
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        let act_lbl = if equipped { "取下" } else if owned { "佩戴" } else { "解锁" };
                                        let r = if equipped {
                                            btn_ghost(ui, p, act_lbl)
                                        } else {
                                            btn_secondary(ui, p, act_lbl)
                                        };
                                        if r.clicked() {
                                            match self.orch.buy_or_toggle_accessory(acc) {
                                                Ok(msg) => self.set_toast(msg),
                                                Err(e) => self.set_toast(e),
                                            }
                                        }
                                    });
                                });
                            });
                    }
                });
                ui.add_space(5.0);
            }

            ui.add_space(8.0);
            hairline_divider(ui, p);
            ui.add_space(6.0);

            // 3. Code-World Expedition Souvenirs & Handwritten Postcards
            ui.label(
                RichText::new(format!(
                    "探险纪念物 ({}/8) 与收工明信片",
                    st.souvenirs.len()
                ))
                .color(p.fg)
                .strong()
                .size(12.2),
            );
            ui.add_space(4.0);
            if st.souvenirs.is_empty() && st.postcards.is_empty() {
                ui.label(
                    RichText::new("平时照常编码、验收或开启专注钟，伙伴会自动去代码世界探险，收工时悄悄带回纪念物与手写明信片。")
                        .color(p.fg_subtle)
                        .size(11.2),
                );
            } else {
                if !st.souvenirs.is_empty() {
                    ui.label(
                        RichText::new(format!("已收集：{}", st.souvenirs.join("  ·  ")))
                            .color(p.fg_muted)
                            .size(11.2),
                    );
                    ui.add_space(4.0);
                }
                for card in st.postcards.iter().take(5) {
                    ui.label(RichText::new(card).color(p.fg_subtle).size(10.8));
                    ui.add_space(2.0);
                }
            }
        });
    }

    /// Tab 4: 12 Secret Discovery Recipes (Fuzzy Clues -> Shiny Unlock) & Offline 16-Char Jogress Resonance + Profile Card Export.
    pub(crate) fn render_companion_recipes_jogress_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        st: &CompanionState,
    ) {
        let my_code = self.orch.companion_jogress_code();

        // 1. Offline Jogress Resonance & Profile Card Export
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("我的离线联展码：").color(p.fg_muted).size(11.6));
                    ui.label(RichText::new(&my_code).monospace().color(p.fg).strong().size(12.4));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "导出 SVG 名片").clicked() {
                            match self.orch.export_companion_card_svg(None) {
                                Ok(path) => self.set_toast(format!("已导出矢量档案卡: {}", path.display())),
                                Err(e) => self.set_toast(e),
                            }
                        }
                        if btn_ghost(ui, p, "复制 Markdown").clicked() {
                            ctx.copy_text(self.orch.companion_profile_markdown());
                            self.set_toast("已复制宠物 Markdown 档案，可直接贴入 README 或群聊");
                        }
                        if btn_ghost(ui, p, "复制联展码").clicked() {
                            ctx.copy_text(my_code.clone());
                            self.set_toast(format!("已复制联展码 {}", my_code));
                        }
                    });
                });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    studio_text_input(
                        ui,
                        p,
                        &mut self.jogress_code_input,
                        "输入好友的 16 位联展码 (FD-XXXX-XXXX-XXXX) 进行跨血统共鸣...",
                        false,
                        (ui.available_width() - 108.0).max(200.0),
                    );
                    if btn_primary(ui, p, "联展共鸣").clicked() {
                        let code = self.jogress_code_input.trim().to_string();
                        if code.is_empty() {
                            self.set_toast("请先粘贴好友的 16 位联展码");
                        } else {
                            match self.orch.apply_companion_jogress_code(&code) {
                                Ok(msg) => {
                                    self.jogress_code_input.clear();
                                    self.set_toast(msg);
                                }
                                Err(e) => self.set_toast(e),
                            }
                        }
                    }
                });
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "12 条工程奇遇隐藏配方（已达成 {}/12 · 已解锁异色 {} 种）",
                    st.unlocked_recipes.len(),
                    st.shiny_species.len()
                ))
                .color(p.fg)
                .strong()
                .size(12.2),
            );
        });
        ui.add_space(6.0);

        // 2. 12 Secret Recipes Grid (Spirit City fuzzy clues -> Shiny unlock!)
        egui::ScrollArea::vertical().id_salt("pet_recipes_scroll").max_height(310.0).show(ui, |ui| {
            for row in all_secret_recipes().chunks(2) {
                ui.columns(2, |cols| {
                    for (ci, rec) in row.iter().enumerate() {
                        let done = st.unlocked_recipes.iter().any(|x| x == rec.id);
                        Frame::NONE
                            .fill(if done { p.card_selected } else { p.card })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0_f32, if done { p.success_fg } else { p.border }))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(&mut cols[ci], |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(rec.title).color(p.fg).strong().size(11.8));
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(if done { "✦ 已达成" } else { "探索中" })
                                                .color(if done { p.success_fg } else { p.fg_subtle })
                                                .size(10.2),
                                        );
                                    });
                                });
                                ui.add_space(2.0);
                                ui.label(RichText::new(rec.clue).color(p.fg_muted).size(10.4));
                                ui.label(RichText::new(format!("奖励：{}", rec.reward_label)).color(p.fg_subtle).size(9.8));
                            });
                    }
                });
                ui.add_space(5.0);
            }
        });
    }
}
