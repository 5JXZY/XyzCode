//! 100% Procedural Pure-Rust 60fps GPU Digital Egg & Chibi Companion Renderer (`egui::Painter`).
//! Zero external PNG/GIF/Live2D assets (<40 KB footprint), silky spring physics, 4 archetypes × 8 stages × 9 live actions.

use super::{btn_ghost, pill_badge, truncate_chars, Tone};
use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{CompanionAction, CompanionState, EggArchetype, EvolutionStage};
use std::f32::consts::TAU;

pub fn archetype_palette(arch: EggArchetype) -> (Color32, Color32, Color32) {
    match arch {
        EggArchetype::EmberDragon => (
            Color32::from_rgb(245, 130, 56),  // warm ember body
            Color32::from_rgb(255, 206, 92),  // golden flame crest
            Color32::from_rgba_unmultiplied(245, 130, 56, 42),
        ),
        EggArchetype::ZenCat => (
            Color32::from_rgb(104, 168, 245), // serene sky-moon body
            Color32::from_rgb(198, 232, 255), // silver-blue accent
            Color32::from_rgba_unmultiplied(104, 168, 245, 42),
        ),
        EggArchetype::StarFox => (
            Color32::from_rgb(166, 118, 245), // cosmic amethyst body
            Color32::from_rgb(236, 162, 255), // stardust accent
            Color32::from_rgba_unmultiplied(166, 118, 245, 42),
        ),
        EggArchetype::IronGolem => (
            Color32::from_rgb(76, 198, 152),  // titanium-emerald core
            Color32::from_rgb(174, 245, 214), // mint armor trim
            Color32::from_rgba_unmultiplied(76, 198, 152, 42),
        ),
    }
}

/// Draws the live 60fps procedural Chibi Digital Egg / Creature inside any `egui::Painter` rect.
#[allow(clippy::too_many_arguments)]
pub fn paint_companion_creature(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    arch: EggArchetype,
    stage: EvolutionStage,
    stage_progress: f32,
    action: CompanionAction,
    time_secs: f64,
    active_workers: usize,
    hovered: bool,
    show_heart: bool,
    evolve_flash: bool,
) {
    let t = time_secs as f32;
    let (primary, accent, aura) = archetype_palette(arch);
    let stage_idx = stage.index();

    // Spring bounce physics modulated by live action
    let bounce_speed = match action {
        CompanionAction::Celebrating => 11.0,
        CompanionAction::Coding | CompanionAction::RunningShell => 9.0,
        CompanionAction::Idle => 2.4,
        _ => 4.2,
    };
    let bounce_amp = match action {
        CompanionAction::Celebrating => radius * 0.16,
        CompanionAction::Coding => radius * 0.08,
        _ if hovered => radius * 0.09,
        _ => radius * 0.045,
    };
    let bob_y = (t * bounce_speed).sin() * bounce_amp;
    let c = Pos2::new(center.x, center.y + bob_y);

    // 1. Soft floor shadow (shrinks subtly as creature jumps)
    let shadow_r = radius * (0.68 - (bob_y / radius.max(1.0)) * 0.2);
    painter.circle_filled(
        Pos2::new(center.x, center.y + radius * 0.78),
        shadow_r * 0.45,
        Color32::from_rgba_unmultiplied(0, 0, 0, 48),
    );

    // 2. Stage 4+ (Ultimate / Mega / Ultra / Ascended) Ambient Aura & Cosmic Halo
    if stage_idx >= 4 || evolve_flash {
        let pulse = 1.0 + 0.08 * (t * 3.5).sin();
        let glow_c = if stage == EvolutionStage::Ascended || evolve_flash {
            Color32::from_rgba_unmultiplied(255, 214, 96, 54)
        } else {
            aura
        };
        painter.circle_filled(c, radius * 1.18 * pulse, glow_c);
    }

    // 3. Stage 7 (Ascended) Golden Cosmic Halo Ring overhead
    if stage == EvolutionStage::Ascended {
        let halo_c = Pos2::new(c.x, c.y - radius * 0.92);
        let pts: Vec<Pos2> = (0..24)
            .map(|i| {
                let a = (i as f32 / 24.0) * TAU;
                Pos2::new(halo_c.x + a.cos() * radius * 0.56, halo_c.y + a.sin() * radius * 0.16)
            })
            .collect();
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(2.0_f32, Color32::from_rgb(255, 216, 102)),
        ));
    }

    // 4. Stage 6+ (Ultra / Ascended) Dual Animated Energy Wings
    if stage_idx >= 6 {
        let flap = (t * 6.5).sin() * 0.18;
        let wing_col = if stage == EvolutionStage::Ascended {
            Color32::from_rgba_unmultiplied(255, 224, 128, 170)
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 155)
        };
        for sign in [-1.0_f32, 1.0_f32] {
            let p0 = Pos2::new(c.x + sign * radius * 0.52, c.y);
            let p1 = Pos2::new(c.x + sign * radius * 1.24, c.y - radius * (0.48 + flap));
            let p2 = Pos2::new(c.x + sign * radius * 1.05, c.y + radius * (0.28 - flap * 0.5));
            painter.add(egui::Shape::convex_polygon(
                vec![p0, p1, p2],
                wing_col,
                Stroke::new(1.0_f32, accent),
            ));
        }
    }

    // 5. Stage 0 (Digital Egg) vs Stage 1..7 (Chibi Evolved Creature)
    if stage == EvolutionStage::Egg {
        let tilt = (t * 3.0).sin() * (if hovered { 2.4 } else { 0.9 });
        // Layered rounded ovoid egg silhouette
        let egg_top = Pos2::new(c.x + tilt * 0.4, c.y - radius * 0.16);
        let egg_bot = Pos2::new(c.x, c.y + radius * 0.14);
        painter.circle_filled(egg_bot, radius * 0.66, primary);
        painter.circle_filled(egg_top, radius * 0.54, primary);
        // Glossy specular highlight
        painter.circle_filled(
            Pos2::new(c.x - radius * 0.22, c.y - radius * 0.28),
            radius * 0.14,
            Color32::from_rgba_unmultiplied(255, 255, 255, 130),
        );
        // Archetype shell band stripe
        painter.line_segment(
            [Pos2::new(c.x - radius * 0.52, c.y + radius * 0.08), Pos2::new(c.x + radius * 0.52, c.y + radius * 0.08)],
            Stroke::new(2.2_f32, accent),
        );
        // Glowing hatch cracks appearing as XP approaches 100!
        if stage_progress > 0.25 {
            let crack_c = Color32::from_rgb(255, 246, 200);
            painter.line_segment(
                [Pos2::new(c.x - radius * 0.10, c.y - radius * 0.30), Pos2::new(c.x + radius * 0.06, c.y - radius * 0.12)],
                Stroke::new(1.5_f32, crack_c),
            );
            if stage_progress > 0.60 {
                painter.line_segment(
                    [Pos2::new(c.x + radius * 0.06, c.y - radius * 0.12), Pos2::new(c.x - radius * 0.08, c.y + radius * 0.06)],
                    Stroke::new(1.5_f32, crack_c),
                );
            }
        }
    } else {
        // Archetype Ears / Horns / Crest
        match arch {
            EggArchetype::EmberDragon => {
                // Cute twin dragon horns
                for sign in [-1.0_f32, 1.0_f32] {
                    let h = vec![
                        Pos2::new(c.x + sign * radius * 0.26, c.y - radius * 0.56),
                        Pos2::new(c.x + sign * radius * 0.52, c.y - radius * (0.90 + stage_idx as f32 * 0.03)),
                        Pos2::new(c.x + sign * radius * 0.50, c.y - radius * 0.42),
                    ];
                    painter.add(egui::Shape::convex_polygon(h, accent, Stroke::NONE));
                }
            }
            EggArchetype::ZenCat => {
                // Pointed cat ears with soft inner triangle
                for sign in [-1.0_f32, 1.0_f32] {
                    let ear = vec![
                        Pos2::new(c.x + sign * radius * 0.22, c.y - radius * 0.54),
                        Pos2::new(c.x + sign * radius * 0.60, c.y - radius * 0.94),
                        Pos2::new(c.x + sign * radius * 0.60, c.y - radius * 0.34),
                    ];
                    painter.add(egui::Shape::convex_polygon(ear, primary, Stroke::new(1.0_f32, accent)));
                }
            }
            EggArchetype::StarFox => {
                // Tall expressive fox ears
                for sign in [-1.0_f32, 1.0_f32] {
                    let ear = vec![
                        Pos2::new(c.x + sign * radius * 0.16, c.y - radius * 0.52),
                        Pos2::new(c.x + sign * radius * 0.66, c.y - radius * 1.02),
                        Pos2::new(c.x + sign * radius * 0.56, c.y - radius * 0.28),
                    ];
                    painter.add(egui::Shape::convex_polygon(ear, primary, Stroke::new(1.0_f32, accent)));
                }
            }
            EggArchetype::IronGolem => {
                // Cute glowing antenna + titanium brow
                painter.line_segment(
                    [Pos2::new(c.x, c.y - radius * 0.66), Pos2::new(c.x, c.y - radius * 0.96)],
                    Stroke::new(2.0_f32, accent),
                );
                painter.circle_filled(Pos2::new(c.x, c.y - radius * 0.98), radius * 0.11, accent);
            }
        }

        // Main rounded chibi body
        let body_r = radius * (0.64 + (stage_idx.min(5) as f32) * 0.02);
        painter.circle_filled(c, body_r, primary);
        // Belly highlight
        painter.circle_filled(
            Pos2::new(c.x, c.y + body_r * 0.28),
            body_r * 0.52,
            Color32::from_rgba_unmultiplied(255, 255, 255, 52),
        );

        // Stage 5+ (Mega / Ultra / Ascended) Crown Gem on forehead
        if stage_idx >= 5 {
            let gem = vec![
                Pos2::new(c.x, c.y - body_r * 0.72),
                Pos2::new(c.x + body_r * 0.16, c.y - body_r * 0.50),
                Pos2::new(c.x, c.y - body_r * 0.32),
                Pos2::new(c.x - body_r * 0.16, c.y - body_r * 0.50),
            ];
            painter.add(egui::Shape::convex_polygon(
                gem,
                Color32::from_rgb(255, 224, 102),
                Stroke::NONE,
            ));
        }

        // Expressive Blinking Eyes
        let blink = ((t * 0.75) % 4.5) > 4.35;
        let eye_y = c.y - body_r * 0.08;
        let eye_dx = body_r * 0.34;
        let eye_r = body_r * 0.16;
        let ink = Color32::from_rgb(22, 22, 28);

        for sign in [-1.0_f32, 1.0_f32] {
            let ex = c.x + sign * eye_dx;
            if blink || action == CompanionAction::Idle && ((t * 0.4).sin() > 0.85) {
                painter.line_segment(
                    [Pos2::new(ex - eye_r, eye_y), Pos2::new(ex + eye_r, eye_y)],
                    Stroke::new(1.8_f32, ink),
                );
            } else if action == CompanionAction::Celebrating || hovered {
                // Happy `^ ^` curved arc eyes
                painter.line_segment(
                    [Pos2::new(ex - eye_r, eye_y + 1.0), Pos2::new(ex, eye_y - eye_r * 0.8)],
                    Stroke::new(2.0_f32, ink),
                );
                painter.line_segment(
                    [Pos2::new(ex, eye_y - eye_r * 0.8), Pos2::new(ex + eye_r, eye_y + 1.0)],
                    Stroke::new(2.0_f32, ink),
                );
            } else {
                painter.circle_filled(Pos2::new(ex, eye_y), eye_r, ink);
                painter.circle_filled(
                    Pos2::new(ex - eye_r * 0.32, eye_y - eye_r * 0.32),
                    eye_r * 0.36,
                    Color32::WHITE,
                );
            }
            // Rosy cute cheeks
            painter.circle_filled(
                Pos2::new(c.x + sign * body_r * 0.52, eye_y + body_r * 0.22),
                body_r * 0.11,
                Color32::from_rgba_unmultiplied(255, 118, 148, 120),
            );
        }

        // Cute mouth
        let my = eye_y + body_r * 0.24;
        painter.line_segment(
            [Pos2::new(c.x - 2.5, my), Pos2::new(c.x, my + 2.0)],
            Stroke::new(1.4_f32, ink),
        );
        painter.line_segment(
            [Pos2::new(c.x, my + 2.0), Pos2::new(c.x + 2.5, my)],
            Stroke::new(1.4_f32, ink),
        );

        // Stage 2+ (Rookie+) Cute Animated Paws
        if stage_idx >= 2 {
            let paw_tap = if action == CompanionAction::Coding {
                (t * 18.0).sin() * 3.0
            } else {
                0.0
            };
            painter.circle_filled(
                Pos2::new(c.x - body_r * 0.56, c.y + body_r * 0.42 + paw_tap),
                body_r * 0.17,
                accent,
            );
            painter.circle_filled(
                Pos2::new(c.x + body_r * 0.56, c.y + body_r * 0.42 - paw_tap),
                body_r * 0.17,
                accent,
            );
        }
    }

    // 6. Stage 4+ (Ultimate+) Orbiting Data Ring
    if stage_idx >= 4 {
        let mut ring_pts = Vec::with_capacity(28);
        for i in 0..28 {
            let a = (i as f32 / 28.0) * TAU + t * 0.9;
            ring_pts.push(Pos2::new(
                c.x + a.cos() * radius * 0.96,
                c.y + a.sin() * radius * 0.30 + radius * 0.24,
            ));
        }
        painter.add(egui::Shape::closed_line(
            ring_pts,
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 145)),
        ));
    }

    // 7. Stage 3+ (Champion+) Concurrent Worker Companion Orbs!
    let orb_count = if stage_idx >= 3 {
        active_workers.clamp(1, 5)
    } else {
        active_workers.min(3)
    };
    for i in 0..orb_count {
        let angle = t * 2.2 + (i as f32) * (TAU / orb_count as f32);
        let ox = c.x + angle.cos() * radius * 0.98;
        let oy = c.y + angle.sin() * radius * 0.62;
        let orb_col = if active_workers > 0 {
            Color32::from_rgb(74, 222, 128)
        } else {
            accent
        };
        painter.circle_filled(Pos2::new(ox, oy), 2.8, orb_col);
    }

    // 8. Live Action Props (zero text clutter, instant visual storytelling!)
    match action {
        CompanionAction::Idle => {
            let z_y = c.y - radius * 0.85 - ((t * 0.9) % 1.0) * 8.0;
            painter.text(
                Pos2::new(c.x + radius * 0.58, z_y),
                egui::Align2::CENTER_CENTER,
                "z",
                egui::FontId::monospace(9.5),
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 170),
            );
        }
        CompanionAction::Thinking => {
            for i in 0..3 {
                let a = t * 4.0 + i as f32 * (TAU / 3.0);
                painter.circle_filled(
                    Pos2::new(c.x + a.cos() * 7.0, c.y - radius * 0.96 + a.sin() * 2.5),
                    2.0,
                    Color32::from_rgb(250, 204, 21),
                );
            }
        }
        CompanionAction::RunningShell => {
            // Crackling lightning bolt on right
            let lx = c.x + radius * 0.78;
            let ly = c.y - radius * 0.24;
            painter.line_segment([Pos2::new(lx + 3.0, ly - 6.0), Pos2::new(lx - 2.0, ly)], Stroke::new(2.0_f32, Color32::from_rgb(250, 204, 21)));
            painter.line_segment([Pos2::new(lx - 2.0, ly), Pos2::new(lx + 3.0, ly)], Stroke::new(2.0_f32, Color32::from_rgb(250, 204, 21)));
            painter.line_segment([Pos2::new(lx + 3.0, ly), Pos2::new(lx - 2.0, ly + 6.0)], Stroke::new(2.0_f32, Color32::from_rgb(250, 204, 21)));
        }
        CompanionAction::Exploring => {
            // Glowing scanner visor ring
            painter.circle_stroke(
                Pos2::new(c.x + radius * 0.65, c.y - radius * 0.42),
                4.5,
                Stroke::new(1.6_f32, Color32::from_rgb(56, 189, 248)),
            );
        }
        CompanionAction::Guarding => {
            // Luminous amber protection shield ring
            painter.circle_stroke(c, radius * 1.05, Stroke::new(2.0_f32, Color32::from_rgb(245, 158, 11)));
        }
        CompanionAction::Compacting => {
            // Mini shrinking memory capsule particles
            for i in 0..4 {
                let a = t * 5.0 + i as f32 * (TAU / 4.0);
                let dist = radius * (0.95 - ((t * 1.4) % 0.45));
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(c.x + a.cos() * dist, c.y + a.sin() * dist), Vec2::splat(3.5)),
                    CornerRadius::same(1),
                    Color32::from_rgb(96, 165, 250),
                );
            }
        }
        CompanionAction::Celebrating => {
            // Confetti burst
            let colors = [
                Color32::from_rgb(250, 204, 21),
                Color32::from_rgb(74, 222, 128),
                Color32::from_rgb(244, 114, 182),
                Color32::from_rgb(96, 165, 250),
            ];
            for (i, col) in colors.iter().enumerate() {
                let a = t * 3.5 + i as f32 * 1.57;
                let r = radius * (0.85 + 0.25 * (t * 6.0 + i as f32).sin());
                painter.circle_filled(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r - 4.0), 2.5, *col);
            }
        }
        _ => {}
    }

    // 9. Love Heart Pop on User Petting
    if show_heart {
        let hy = c.y - radius * 0.92 - ((t * 2.5) % 1.0) * 6.0;
        painter.text(
            Pos2::new(c.x, hy),
            egui::Align2::CENTER_CENTER,
            "♥",
            egui::FontId::proportional(12.0),
            Color32::from_rgb(244, 114, 182),
        );
    }
}

pub enum CompanionHabitatEvent {
    None,
    PetClicked,
    OpenHall,
    Minimize,
    OpenAdopt,
}

/// Sleek Orca-native Sidebar Habitat Card docked cleanly above the bottom `ROI` strip.
#[allow(clippy::too_many_arguments)]
pub fn companion_sidebar_habitat(
    ui: &mut egui::Ui,
    p: &Palette,
    st: &CompanionState,
    action: CompanionAction,
    bubble: Option<&str>,
    xp_pop: Option<u64>,
    show_heart: bool,
    evolve_flash: bool,
    active_workers: usize,
) -> CompanionHabitatEvent {
    let mut evt = CompanionHabitatEvent::None;
    let time_secs = ui.input(|i| i.time);
    // Keep gentle 30-60fps animations alive smoothly while visible
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));

    if !st.adopted {
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(9))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(9, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                    paint_companion_creature(
                        ui.painter(),
                        rect.center(),
                        14.0,
                        st.archetype,
                        EvolutionStage::Egg,
                        0.35,
                        CompanionAction::Idle,
                        time_secs,
                        0,
                        resp.hovered(),
                        false,
                        false,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new("领养你的数码蛋").color(p.fg).strong().size(11.6));
                        ui.label(RichText::new("真实编码进化 · 8 阶飞升").color(p.fg_subtle).size(10.2));
                    });
                    if resp.clicked() || ui.small_button("选蛋").clicked() {
                        evt = CompanionHabitatEvent::OpenAdopt;
                    }
                });
            });
        return evt;
    }

    let stage = st.stage();
    let prog = st.stage_progress();
    let (primary, _, _) = archetype_palette(st.archetype);

    Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(9))
        .stroke(Stroke::new(
            1.0_f32,
            if evolve_flash { Color32::from_rgb(250, 204, 21) } else { p.border },
        ))
        .inner_margin(Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    // Left 46x46 live 60fps procedural pet stage (click to pet!)
                    let (rect, pet_resp) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::click());
                    paint_companion_creature(
                        ui.painter(),
                        rect.center(),
                        17.5,
                        st.archetype,
                        stage,
                        prog,
                        action,
                        time_secs,
                        active_workers,
                        pet_resp.hovered(),
                        show_heart,
                        evolve_flash,
                    );
                    if pet_resp.on_hover_text("轻点抚摸互动 (+2 XP)").clicked() {
                        evt = CompanionHabitatEvent::PetClicked;
                    }

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal(|ui| {
                            let name_lbl = truncate_chars(&st.display_name(), 8);
                            if ui
                                .add(
                                    egui::Label::new(RichText::new(name_lbl).color(p.fg).strong().size(11.8))
                                        .sense(Sense::click()),
                                )
                                .on_hover_text("点击打开进化殿堂与基因图鉴")
                                .clicked()
                            {
                                evt = CompanionHabitatEvent::OpenHall;
                            }
                            pill_badge(ui, p, stage.label(), Tone::Brand);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "−").on_hover_text("收起为左下角隐身小图标").clicked() {
                                    evt = CompanionHabitatEvent::Minimize;
                                }
                            });
                        });

                        // Sleek 4px XP progress bar
                        let bar_w = ui.available_width().max(60.0);
                        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 4.0), Sense::hover());
                        ui.painter().rect_filled(bar_rect, CornerRadius::same(2), p.input_bg);
                        let fill_w = (bar_w * prog.clamp(0.04, 1.0)).min(bar_w);
                        ui.painter().rect_filled(
                            Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0)),
                            CornerRadius::same(2),
                            primary,
                        );

                        ui.horizontal(|ui| {
                            let (_, hi) = stage.threshold_range();
                            let xp_txt = if stage == EvolutionStage::Ascended {
                                format!("{} XP · 飞升", st.xp)
                            } else {
                                format!("{}/{} XP", st.xp, hi)
                            };
                            ui.label(RichText::new(xp_txt).monospace().color(p.fg_subtle).size(9.8));
                            if let Some(gain) = xp_pop {
                                ui.label(RichText::new(format!("+{}", gain)).monospace().color(p.success_fg).size(9.8));
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "图鉴").on_hover_text("进化殿堂 · 基因与日记").clicked() {
                                    evt = CompanionHabitatEvent::OpenHall;
                                }
                            });
                        });
                    });
                });

                // Subtle non-intrusive speech bubble or live action status line
                let line = bubble.unwrap_or_else(|| action.status_text());
                ui.add_space(4.0);
                Frame::NONE
                    .fill(p.input_bg)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(7, 4))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(truncate_chars(line, 44))
                                .color(if bubble.is_some() { p.fg } else { p.fg_muted })
                                .size(10.4),
                        );
                    });
            });
        });

    evt
}
