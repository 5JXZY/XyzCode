//! Interactive Visual 8-Stage Pet Evolution Roadmap & 4-Gene Branching Simulator.
//!
//! Displays all 8 stages (`蛋 → 幼年 → 成长 → 成熟 → 稳定 → 究极 → 超极 → 飞升`) with live 60fps
//! procedural creature miniatures, stage-tiered VFX auras, connecting progression arrows,
//! 4-gene branch preview switcher, and a 1-click Evolution Ceremony VFX simulator!

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_secondary, paint_species_creature_tiered, paint_sunlit_meadow,
    pill_badge, stage_vfx_label, truncate_chars, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{
    CompanionAction, CompanionState, EngineeringGenes, EvolutionStage, GeneAxis,
};
use focusdeck_core::pet_dex::resolve_species;

impl FocusDeckApp {
    /// Renders the interactive 8-stage visual evolution roadmap & 4-gene branch simulator inside Tab 1.
    pub(crate) fn render_evolution_roadmap_section(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        st: &CompanionState,
        primary: Color32,
        time_secs: f64,
    ) {
        let cur_stage = st.stage();
        let preview_stage = self.roadmap_preview_stage.unwrap_or(cur_stage);

        // Simulated gene profile when user clicks one of the 4 branch tabs!
        let sim_genes = match self.roadmap_branch_filter {
            None => st.genes.clone(),
            Some(GeneAxis::Coding) => EngineeringGenes { coding: 100, guard: 10, command: 10, explore: 10 },
            Some(GeneAxis::Guard) => EngineeringGenes { coding: 10, guard: 100, command: 10, explore: 10 },
            Some(GeneAxis::Command) => EngineeringGenes { coding: 10, guard: 10, command: 100, explore: 10 },
            Some(GeneAxis::Explore) => EngineeringGenes { coding: 10, guard: 10, command: 10, explore: 100 },
        };

        // Header + 4-Gene Branch Simulator Selector
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("8 阶进化路线图与特效演进")
                    .color(p.fg)
                    .strong()
                    .size(12.6),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let branches: [(Option<GeneAxis>, &str); 5] = [
                    (Some(GeneAxis::Explore), "探索支"),
                    (Some(GeneAxis::Command), "统御支"),
                    (Some(GeneAxis::Guard), "守卫支"),
                    (Some(GeneAxis::Coding), "编码支"),
                    (None, "当前基因"),
                ];
                for (opt, lbl) in branches {
                    let sel = self.roadmap_branch_filter == opt;
                    let r = if sel {
                        btn_accent(ui, p, lbl)
                    } else {
                        btn_ghost(ui, p, lbl)
                    };
                    if r.clicked() {
                        self.roadmap_branch_filter = opt;
                    }
                }
            });
        });
        ui.add_space(6.0);

        // Two Connected 4-Stage Visual Progression Tracks (0..3, 4..7)
        for (row_idx, row) in EvolutionStage::all().chunks(4).enumerate() {
            ui.columns(4, |cols| {
                for (ci, s) in row.iter().enumerate() {
                    let reached = cur_stage >= *s;
                    let is_cur = cur_stage == *s;
                    let is_preview = preview_stage == *s;
                    let (lo, _) = s.threshold_range();
                    let xp_lbl = if lo >= 1000 {
                        format!("{}k XP", lo / 1000)
                    } else {
                        format!("{} XP", lo)
                    };
                    let preview_sp = resolve_species(st.family, *s, &sim_genes);

                    let border_col = if is_preview {
                        p.accent
                    } else if is_cur {
                        primary
                    } else if reached {
                        p.success
                    } else {
                        p.border
                    };
                    let card_resp = Frame::NONE
                        .fill(if is_preview || is_cur { p.card_selected } else { p.card })
                        .corner_radius(CornerRadius::same(10))
                        .stroke(Stroke::new(if is_preview || is_cur { 1.5_f32 } else { 1.0_f32 }, border_col))
                        .inner_margin(Margin::symmetric(8, 7))
                        .show(&mut cols[ci], |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                // Top micro-header: Stage label + step number / unlocked check
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("S{} {}", s.index(), s.label()))
                                            .color(if is_preview || reached { p.fg } else { p.fg_muted })
                                            .strong()
                                            .size(10.6),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        let badge = if is_cur {
                                            "当前"
                                        } else if reached {
                                            "✓"
                                        } else {
                                            &xp_lbl
                                        };
                                        ui.label(
                                            RichText::new(badge)
                                                .monospace()
                                                .color(if is_cur {
                                                    p.accent_fg
                                                } else if reached {
                                                    p.success_fg
                                                } else {
                                                    p.fg_subtle
                                                })
                                                .size(9.6),
                                        );
                                    });
                                });
                                ui.add_space(4.0);

                                // Live 60fps Miniature Creature + Stage VFX Pedestal!
                                let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());
                                paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs + (s.index() as f64) * 0.4, true);
                                paint_species_creature_tiered(
                                    ui.painter(),
                                    Pos2::new(rect.center().x, rect.center().y + 3.0),
                                    16.5,
                                    &preview_sp,
                                    if *s == EvolutionStage::Egg { 0.72 } else { 0.65 },
                                    if is_preview { CompanionAction::Celebrating } else { CompanionAction::Idle },
                                    st.motion_tier,
                                    time_secs + (s.index() as f64) * 0.35,
                                    if *s >= EvolutionStage::Champion { 2 } else { 0 },
                                    r.hovered() || is_preview,
                                    false,
                                    is_preview && self.roadmap_fx_preview_active(time_secs),
                                );
                                // Subtle progression connector arrow on right edge of cols 0..2
                                if ci < 3 || row_idx == 0 {
                                    let arrow_col = if reached { p.accent } else { p.fg_subtle };
                                    ui.painter().text(
                                        Pos2::new(rect.right() - 7.0, rect.top() + 8.0),
                                        egui::Align2::CENTER_CENTER,
                                        if ci < 3 { "→" } else { "↴" },
                                        egui::FontId::proportional(10.0),
                                        arrow_col,
                                    );
                                }
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(format!("#{:03} {}", preview_sp.id, truncate_chars(&preview_sp.name, 6)))
                                        .color(if is_preview || reached { p.fg } else { p.fg_muted })
                                        .strong()
                                        .size(10.8),
                                );
                                r
                            })
                            .inner
                        });
                    if card_resp.response.interact(Sense::click()).clicked() || card_resp.inner.clicked() {
                        self.roadmap_preview_stage = Some(*s);
                    }
                }
            });
            ui.add_space(5.0);
        }

        // Selected Stage Detail, Unlocked VFX Tier & Evolution Ceremony Preview Strip!
        let detail_sp = resolve_species(st.family, preview_stage, &sim_genes);
        let (stage_lo, stage_hi) = preview_stage.threshold_range();
        let need_xp = stage_lo.saturating_sub(st.xp);

        Frame::NONE
            .fill(p.card_elevated)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, p.border_strong))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, p, &format!("S{} {}", preview_stage.index(), preview_stage.label()), Tone::Brand);
                            ui.label(
                                RichText::new(format!("#{:03} {} · {}", detail_sp.id, detail_sp.name, detail_sp.title))
                                    .color(p.fg)
                                    .strong()
                                    .size(11.8),
                            );
                            pill_badge(ui, p, stage_vfx_label(preview_stage), Tone::Purple);
                        });
                        ui.add_space(3.0);
                        let prog_text = if preview_stage == EvolutionStage::Ascended && st.xp >= stage_lo {
                            format!("特权：{} · 已达最高飞升阶（可开启二周目传代）", preview_stage.unlock_perk())
                        } else if need_xp == 0 {
                            format!("特权：{} · 当前阶段已解锁（下一阶目标 {} XP）", preview_stage.unlock_perk(), stage_hi)
                        } else {
                            format!("特权：{} · 距此阶还差 {} XP（写代码/跑测/验收自动积攒）", preview_stage.unlock_perk(), need_xp)
                        };
                        ui.label(RichText::new(prog_text).color(p.fg_muted).size(10.8));
                    });
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_secondary(ui, p, "✦ 演练进化光效")
                            .on_hover_text("立即在上方宠物展台与当前节点触发 60fps 十二道圣芒 + 星环冲击波进化特效")
                            .clicked()
                        {
                            self.roadmap_fx_preview_until = time_secs + 5.5;
                            if let Ok(mut rt) = self.orch.companion_rt.lock() {
                                rt.trigger_action(
                                    CompanionAction::Celebrating,
                                    Some(format!("预览 {} 专属特效：{}", preview_stage.label(), stage_vfx_label(preview_stage))),
                                    0,
                                    true,
                                    6,
                                );
                            }
                        }
                    });
                });

                // Overall 0 -> 30,000 XP Roadmap Milestone Bar
                ui.add_space(5.0);
                let bw = ui.available_width().max(120.0);
                let (br, _) = ui.allocate_exact_size(Vec2::new(bw, 4.5), Sense::hover());
                ui.painter().rect_filled(br, CornerRadius::same(3), p.border);
                let stage_frac = ((cur_stage.index() as f32 + st.stage_progress()) / 8.0).clamp(0.03, 1.0);
                ui.painter().rect_filled(
                    Rect::from_min_size(br.min, Vec2::new(bw * stage_frac, 4.5)),
                    CornerRadius::same(3),
                    p.accent,
                );
            });
    }

    fn roadmap_fx_preview_active(&self, now_secs: f64) -> bool {
        now_secs < self.roadmap_fx_preview_until
    }
}
