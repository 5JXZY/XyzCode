//! Procedural Pure-Rust 60fps GPU Renderer for ALL 240 Pet Species (`egui::Painter`).
//! Renders 10 distinct body silhouettes × 10 head features × 10 appendages × 8 evolution stage ornaments.
//! Zero external PNG/GIF bloat — calm, tactile human-crafted visual restraint.

use super::{btn_ghost, truncate_chars};
use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use focusdeck_core::companion::{CompanionAction, CompanionState, EvolutionStage, PetMotionTier};
use focusdeck_core::pet_dex::{get_species_by_id, Appendage, BodyShape, HeadFeature, PetSpecies};
use focusdeck_core::pet_retention::{HabitatDecor, PetAccessory};
use std::f32::consts::TAU;

pub fn species_colors(sp: &PetSpecies) -> (Color32, Color32) {
    (
        Color32::from_rgb(sp.primary_rgb[0], sp.primary_rgb[1], sp.primary_rgb[2]),
        Color32::from_rgb(sp.accent_rgb[0], sp.accent_rgb[1], sp.accent_rgb[2]),
    )
}

/// Draws ANY of the 240 distinct pet species procedurally at 60fps using its exact `PetSpecies` DNA
/// (defaults to `PetMotionTier::Normal`).
#[allow(clippy::too_many_arguments)]
pub fn paint_species_creature(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    sp: &PetSpecies,
    stage_progress: f32,
    action: CompanionAction,
    time_secs: f64,
    active_workers: usize,
    hovered: bool,
    show_heart: bool,
    evolve_flash: bool,
) {
    paint_species_creature_tiered(
        painter,
        center,
        radius,
        sp,
        stage_progress,
        action,
        PetMotionTier::Normal,
        time_secs,
        active_workers,
        hovered,
        show_heart,
        evolve_flash,
    );
}

/// 13-State Physical Living Pet Motion Language with 3-Tier Motion Preference (`Quiet / Normal / Lively`).
/// Every state has a distinct physical rhythm & direction recognizable even at 18px without text labels!
#[allow(clippy::too_many_arguments)]
pub fn paint_species_creature_tiered(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    sp: &PetSpecies,
    stage_progress: f32,
    action: CompanionAction,
    motion_tier: PetMotionTier,
    time_secs: f64,
    active_workers: usize,
    hovered: bool,
    show_heart: bool,
    evolve_flash: bool,
) {
    let t = (time_secs as f32) * motion_tier.speed_scale();
    let amp = motion_tier.amplitude();
    let (primary, accent) = species_colors(sp);
    let stage_idx = sp.stage.index();

    let (mut dx, mut dy) = match action {
        CompanionAction::Idle => (0.0, (t * 2.1).sin() * radius * 0.035),
        CompanionAction::Thinking => (
            (t * 2.0).sin() * radius * 0.10,
            (t * 2.0).cos().abs() * radius * 0.03,
        ),
        CompanionAction::Searching => (
            (t * 9.5).sin() * radius * 0.19,
            -(t * 9.5).cos().abs() * radius * 0.03,
        ),
        CompanionAction::Coding | CompanionAction::RunningShell => (
            (t * 5.0).sin() * radius * 0.04,
            (t * 11.5).sin().abs() * radius * 0.11,
        ),
        CompanionAction::Delegating => {
            let lunge = (t * 4.2).sin().max(0.0).powi(3);
            (lunge * radius * 0.25, -lunge * radius * 0.06)
        }
        CompanionAction::WaitingSubtask => {
            let ph = t % 2.4;
            let tap = if ph < 0.9 { ((ph * 10.5).sin().abs()) * radius * 0.08 } else { 0.0 };
            (0.0, tap)
        }
        CompanionAction::NeedsApproval => {
            let ph = t % 3.0;
            let hop = if ph < 0.8 { -((ph / 0.4 * std::f32::consts::PI).sin().abs()) * radius * 0.24 } else { 0.0 };
            (0.0, hop)
        }
        CompanionAction::Exploring => (
            (t * 3.8).sin() * radius * 0.12,
            (t * 5.2).cos() * radius * 0.05,
        ),
        CompanionAction::Guarding => (0.0, -(t * 3.5).sin().abs() * radius * 0.04),
        CompanionAction::Compacting => (
            (t * 3.0).cos() * radius * 0.05,
            (t * 3.0).sin() * radius * 0.05,
        ),
        CompanionAction::Celebrating => (
            (t * 7.0).sin() * radius * 0.08,
            -(t * 10.0).sin().abs() * radius * 0.18,
        ),
        CompanionAction::Comforting => (
            (t * 6.5).sin() * radius * 0.12,
            radius * 0.08,
        ),
        CompanionAction::Sleeping => (
            0.0,
            radius * 0.06 + (t * 1.1).sin() * radius * 0.025,
        ),
    };
    dx *= amp;
    dy *= amp;
    if hovered {
        dy -= radius * 0.05 * amp;
    }
    let c = Pos2::new(center.x + dx, center.y + dy);

    if action == CompanionAction::NeedsApproval {
        let pulse = 0.6 + 0.4 * (t * 6.0).sin();
        painter.circle_filled(
            Pos2::new(c.x + radius * 0.68, c.y - radius * 0.68),
            (radius * 0.18).max(2.2) * pulse,
            Color32::from_rgb(249, 115, 22),
        );
    } else if action == CompanionAction::Guarding {
        let pulse = 1.0 + 0.08 * (t * 4.5).sin();
        painter.circle_stroke(
            c,
            radius * 1.06 * pulse,
            Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(13, 148, 136, 150)),
        );
    } else if action == CompanionAction::Sleeping {
        let z_y = c.y - radius * 0.72 - ((t * 0.9) % 1.0) * radius * 0.35;
        painter.text(
            Pos2::new(c.x + radius * 0.56, z_y),
            egui::Align2::CENTER_CENTER,
            "z",
            egui::FontId::proportional((radius * 0.42).clamp(8.0, 12.0)),
            Color32::from_rgba_unmultiplied(100, 116, 139, 175),
        );
    }

    // Soft matte contact shadow
    painter.circle_filled(
        Pos2::new(center.x, center.y + radius * 0.78),
        radius * 0.36,
        Color32::from_rgba_unmultiplied(0, 0, 0, 38),
    );

    // Stage 4+ subtle ambient halo
    if stage_idx >= 4 || evolve_flash {
        let pulse = 1.0 + 0.06 * (t * 3.0).sin();
        let glow = if sp.stage == EvolutionStage::Ascended || evolve_flash {
            Color32::from_rgba_unmultiplied(245, 206, 118, 42)
        } else {
            Color32::from_rgba_unmultiplied(primary.r(), primary.g(), primary.b(), 34)
        };
        painter.circle_filled(c, radius * 1.12 * pulse, glow);
    }

    // Stage 7 Ascended cosmic halo
    if sp.stage == EvolutionStage::Ascended {
        let halo_c = Pos2::new(c.x, c.y - radius * 0.90);
        let pts: Vec<Pos2> = (0..22)
            .map(|i| {
                let a = (i as f32 / 22.0) * TAU;
                Pos2::new(halo_c.x + a.cos() * radius * 0.52, halo_c.y + a.sin() * radius * 0.15)
            })
            .collect();
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.8_f32, Color32::from_rgb(244, 208, 120)),
        ));
    }

    // Appendage / Wings / Tail / Shield behind body
    match sp.appendage {
        Appendage::BoltWings | Appendage::SolarWings | Appendage::WaveFins => {
            let flap = (t * 5.8).sin() * 0.16;
            let w_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 155);
            for sign in [-1.0_f32, 1.0_f32] {
                let p0 = Pos2::new(c.x + sign * radius * 0.45, c.y);
                let p1 = Pos2::new(c.x + sign * radius * 1.16, c.y - radius * (0.42 + flap));
                let p2 = Pos2::new(c.x + sign * radius * 0.96, c.y + radius * (0.28 - flap * 0.4));
                painter.add(egui::Shape::convex_polygon(vec![p0, p1, p2], w_col, Stroke::new(1.0_f32, accent)));
            }
        }
        Appendage::FlameTail | Appendage::FluffyTail => {
            let wag = (t * 4.5).sin() * 0.16;
            let tail_c = Pos2::new(c.x + radius * 0.68, c.y + radius * (0.18 + wag));
            painter.circle_filled(tail_c, radius * 0.28, accent);
            painter.circle_filled(Pos2::new(tail_c.x + radius * 0.12, tail_c.y - radius * 0.14), radius * 0.15, primary);
        }
        Appendage::LeafCape | Appendage::ShadowCloak => {
            let cloak = vec![
                Pos2::new(c.x - radius * 0.62, c.y + radius * 0.10),
                Pos2::new(c.x, c.y - radius * 0.18),
                Pos2::new(c.x + radius * 0.62, c.y + radius * 0.10),
                Pos2::new(c.x + radius * 0.72, c.y + radius * 0.68),
                Pos2::new(c.x - radius * 0.72, c.y + radius * 0.68),
            ];
            painter.add(egui::Shape::convex_polygon(
                cloak,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110),
                Stroke::NONE,
            ));
        }
        Appendage::ShieldPlates => {
            for sign in [-1.0_f32, 1.0_f32] {
                let r = Rect::from_center_size(
                    Pos2::new(c.x + sign * radius * 0.76, c.y + radius * 0.08),
                    Vec2::new(radius * 0.24, radius * 0.56),
                );
                painter.rect_filled(r, CornerRadius::same(3), accent);
            }
        }
        Appendage::CrystalRing | Appendage::StarOrbs => {
            for i in 0..3 {
                let a = t * 1.8 + i as f32 * (TAU / 3.0);
                painter.circle_filled(
                    Pos2::new(c.x + a.cos() * radius * 0.96, c.y + a.sin() * radius * 0.52),
                    radius * 0.11,
                    accent,
                );
            }
        }
        Appendage::None => {}
    }

    // Stage 6+ extra cosmic wing flourish
    if stage_idx >= 6 {
        let flap = (t * 6.0).sin() * 0.14;
        for sign in [-1.0_f32, 1.0_f32] {
            let tip = Pos2::new(c.x + sign * radius * 1.22, c.y - radius * (0.58 + flap));
            painter.line_segment([Pos2::new(c.x + sign * radius * 0.52, c.y - radius * 0.10), tip], Stroke::new(2.0_f32, accent));
        }
    }

    // Stage 0: Hatchable Digital Egg vs Stage 1..7: Living Creature
    if sp.body == BodyShape::EggOvoid || sp.stage == EvolutionStage::Egg {
        let wobble = (t * (if stage_progress >= 0.85 { 9.0 } else { 2.8 })).sin()
            * (if hovered || stage_progress >= 0.85 { 2.2 } else { 0.8 });
        painter.circle_filled(Pos2::new(c.x, c.y + radius * 0.15), radius * 0.64, primary);
        painter.circle_filled(Pos2::new(c.x + wobble * 0.35, c.y - radius * 0.16), radius * 0.52, primary);
        // Gloss highlight
        painter.circle_filled(
            Pos2::new(c.x - radius * 0.20, c.y - radius * 0.26),
            radius * 0.13,
            Color32::from_rgba_unmultiplied(255, 255, 255, 115),
        );
        // Family signature stripe & dots
        painter.line_segment(
            [Pos2::new(c.x - radius * 0.50, c.y + radius * 0.08), Pos2::new(c.x + radius * 0.50, c.y + radius * 0.08)],
            Stroke::new(2.0_f32, accent),
        );
        // Glowing hatching cracks as XP approaches 100!
        if stage_progress > 0.20 {
            let crack_c = Color32::from_rgb(255, 244, 206);
            painter.line_segment(
                [Pos2::new(c.x - radius * 0.10, c.y - radius * 0.28), Pos2::new(c.x + radius * 0.06, c.y - radius * 0.10)],
                Stroke::new(1.5_f32, crack_c),
            );
            if stage_progress > 0.55 {
                painter.line_segment(
                    [Pos2::new(c.x + radius * 0.06, c.y - radius * 0.10), Pos2::new(c.x - radius * 0.08, c.y + radius * 0.06)],
                    Stroke::new(1.5_f32, crack_c),
                );
            }
        }
    } else {
        // Head Feature (10 distinct silhouettes)
        match sp.head {
            HeadFeature::TwinHorns => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let h = vec![
                        Pos2::new(c.x + sign * radius * 0.24, c.y - radius * 0.54),
                        Pos2::new(c.x + sign * radius * 0.50, c.y - radius * 0.92),
                        Pos2::new(c.x + sign * radius * 0.48, c.y - radius * 0.38),
                    ];
                    painter.add(egui::Shape::convex_polygon(h, accent, Stroke::NONE));
                }
            }
            HeadFeature::CatEars => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let ear = vec![
                        Pos2::new(c.x + sign * radius * 0.20, c.y - radius * 0.52),
                        Pos2::new(c.x + sign * radius * 0.56, c.y - radius * 0.90),
                        Pos2::new(c.x + sign * radius * 0.56, c.y - radius * 0.32),
                    ];
                    painter.add(egui::Shape::convex_polygon(ear, primary, Stroke::new(1.0_f32, accent)));
                }
            }
            HeadFeature::FoxEars => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let ear = vec![
                        Pos2::new(c.x + sign * radius * 0.14, c.y - radius * 0.50),
                        Pos2::new(c.x + sign * radius * 0.66, c.y - radius * 1.02),
                        Pos2::new(c.x + sign * radius * 0.54, c.y - radius * 0.24),
                    ];
                    painter.add(egui::Shape::convex_polygon(ear, primary, Stroke::new(1.0_f32, accent)));
                }
            }
            HeadFeature::Antlers => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let base = Pos2::new(c.x + sign * radius * 0.26, c.y - radius * 0.56);
                    let tip = Pos2::new(c.x + sign * radius * 0.54, c.y - radius * 0.98);
                    painter.line_segment([base, tip], Stroke::new(2.0_f32, accent));
                    painter.line_segment(
                        [Pos2::new(c.x + sign * radius * 0.40, c.y - radius * 0.76), Pos2::new(c.x + sign * radius * 0.26, c.y - radius * 0.90)],
                        Stroke::new(1.6_f32, accent),
                    );
                }
            }
            HeadFeature::Antenna => {
                painter.line_segment([Pos2::new(c.x, c.y - radius * 0.62), Pos2::new(c.x, c.y - radius * 0.94)], Stroke::new(2.0_f32, accent));
                painter.circle_filled(Pos2::new(c.x, c.y - radius * 0.96), radius * 0.11, accent);
            }
            HeadFeature::PlumeCrest => {
                let crest = vec![
                    Pos2::new(c.x - radius * 0.16, c.y - radius * 0.58),
                    Pos2::new(c.x, c.y - radius * 0.98),
                    Pos2::new(c.x + radius * 0.20, c.y - radius * 0.58),
                ];
                painter.add(egui::Shape::convex_polygon(crest, accent, Stroke::NONE));
            }
            HeadFeature::FinCrown => {
                for sign in [-1.0_f32, 0.0, 1.0] {
                    painter.circle_filled(Pos2::new(c.x + sign * radius * 0.26, c.y - radius * 0.68), radius * 0.14, accent);
                }
            }
            HeadFeature::CrystalSpike => {
                let spk = vec![
                    Pos2::new(c.x - radius * 0.14, c.y - radius * 0.56),
                    Pos2::new(c.x, c.y - radius * 1.00),
                    Pos2::new(c.x + radius * 0.14, c.y - radius * 0.56),
                ];
                painter.add(egui::Shape::convex_polygon(spk, accent, Stroke::new(1.0_f32, Color32::WHITE)));
            }
            HeadFeature::ShadowTuft => {
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.line_segment(
                        [Pos2::new(c.x + sign * radius * 0.28, c.y - radius * 0.52), Pos2::new(c.x + sign * radius * 0.58, c.y - radius * 0.78)],
                        Stroke::new(2.2_f32, accent),
                    );
                }
            }
            HeadFeature::SunHalo => {
                painter.circle_stroke(Pos2::new(c.x, c.y - radius * 0.76), radius * 0.22, Stroke::new(1.6_f32, accent));
            }
            HeadFeature::None => {}
        }

        // Body Silhouette — 9 genuinely distinct creature archetypes!
        let stage_scale = match stage_idx {
            1 => 0.84,
            2 => 0.92,
            3 | 4 => 1.00,
            5 | 6 => 1.05,
            _ => 1.08,
        };
        let body_r = radius * 0.58 * stage_scale;
        match sp.body {
            BodyShape::GolemHex => {
                // Armored hexagonal mech knight with shoulder plates
                let pts: Vec<Pos2> = (0..6)
                    .map(|i| {
                        let a = (i as f32 / 6.0) * TAU + 0.52;
                        Pos2::new(c.x + a.cos() * body_r * 1.08, c.y + a.sin() * body_r * 1.02)
                    })
                    .collect();
                painter.add(egui::Shape::convex_polygon(pts, primary, Stroke::new(1.4_f32, accent)));
                // Mech glowing visor bar
                let visor = Rect::from_center_size(
                    Pos2::new(c.x, c.y - body_r * 0.08),
                    Vec2::new(body_r * 1.25, body_r * 0.34),
                );
                painter.rect_filled(visor, CornerRadius::same(3), Color32::from_rgb(24, 26, 30));
            }
            BodyShape::Dragonoid => {
                // Sculpted dragon torso + snout + clawed feet
                painter.circle_filled(Pos2::new(c.x, c.y + body_r * 0.24), body_r * 0.92, primary);
                painter.circle_filled(Pos2::new(c.x, c.y - body_r * 0.20), body_r * 0.78, primary);
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.circle_filled(Pos2::new(c.x + sign * body_r * 0.50, c.y + body_r * 0.92), body_r * 0.24, accent);
                }
            }
            BodyShape::Vulpine => {
                // Sleek fox diamond face with cheek fur tufts
                let face = vec![
                    Pos2::new(c.x, c.y - body_r * 0.88),
                    Pos2::new(c.x + body_r * 1.08, c.y - body_r * 0.06),
                    Pos2::new(c.x, c.y + body_r * 0.86),
                    Pos2::new(c.x - body_r * 1.08, c.y - body_r * 0.06),
                ];
                painter.add(egui::Shape::convex_polygon(face, primary, Stroke::new(1.0_f32, accent)));
            }
            BodyShape::Feline => {
                // Sleek round cat/lion head + whiskers + paws
                painter.circle_filled(c, body_r * 0.98, primary);
                for sign in [-1.0_f32, 1.0_f32] {
                    for dy in [-0.04_f32, 0.14_f32] {
                        painter.line_segment(
                            [Pos2::new(c.x + sign * body_r * 0.56, c.y + body_r * dy), Pos2::new(c.x + sign * body_r * 1.12, c.y + body_r * (dy - 0.04))],
                            Stroke::new(1.1_f32, accent),
                        );
                    }
                }
            }
            BodyShape::Avian => {
                // Perched bird body with sleek head + chest feathers + talon dots
                painter.circle_filled(Pos2::new(c.x, c.y + body_r * 0.24), body_r * 0.88, primary);
                painter.circle_filled(Pos2::new(c.x, c.y - body_r * 0.30), body_r * 0.66, primary);
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.line_segment(
                        [Pos2::new(c.x + sign * body_r * 0.24, c.y + body_r * 0.96), Pos2::new(c.x + sign * body_r * 0.34, c.y + body_r * 1.18)],
                        Stroke::new(1.6_f32, Color32::from_rgb(232, 174, 88)),
                    );
                }
            }
            BodyShape::Aquatic => {
                // Streamlined teardrop swimmer with side pectoral fins
                painter.circle_filled(Pos2::new(c.x, c.y), body_r * 0.96, primary);
                for sign in [-1.0_f32, 1.0_f32] {
                    let fin = vec![
                        Pos2::new(c.x + sign * body_r * 0.80, c.y),
                        Pos2::new(c.x + sign * body_r * 1.32, c.y + body_r * 0.32),
                        Pos2::new(c.x + sign * body_r * 0.72, c.y + body_r * 0.44),
                    ];
                    painter.add(egui::Shape::convex_polygon(fin, accent, Stroke::NONE));
                }
            }
            BodyShape::Ursine => {
                // Broad sturdy bear/golem beast with round ears + broad snout
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.circle_filled(Pos2::new(c.x + sign * body_r * 0.72, c.y - body_r * 0.68), body_r * 0.34, primary);
                    painter.circle_filled(Pos2::new(c.x + sign * body_r * 0.72, c.y - body_r * 0.68), body_r * 0.16, accent);
                }
                painter.rect_filled(
                    Rect::from_center_size(c, Vec2::new(body_r * 2.10, body_r * 1.84)),
                    CornerRadius::same((body_r * 0.62) as u8),
                    primary,
                );
            }
            BodyShape::SpiritWisp => {
                // Floating flame / phantom wisp silhouette with peaked crown!
                let wisp = vec![
                    Pos2::new(c.x, c.y - body_r * 1.18),
                    Pos2::new(c.x + body_r * 0.82, c.y - body_r * 0.12),
                    Pos2::new(c.x + body_r * 0.62, c.y + body_r * 0.84),
                    Pos2::new(c.x, c.y + body_r * 0.56),
                    Pos2::new(c.x - body_r * 0.62, c.y + body_r * 0.84),
                    Pos2::new(c.x - body_r * 0.82, c.y - body_r * 0.12),
                ];
                painter.add(egui::Shape::convex_polygon(wisp, primary, Stroke::new(1.0_f32, accent)));
            }
            _ => {
                // ChibiRound mochi baby with little cheeks
                painter.circle_filled(c, body_r * 0.96, primary);
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.circle_filled(
                        Pos2::new(c.x + sign * body_r * 0.48, c.y + body_r * 0.18),
                        body_r * 0.18,
                        Color32::from_rgba_unmultiplied(245, 130, 120, 90),
                    );
                }
            }
        }

        // Soft belly / muzzle patch (skip for GolemHex & SpiritWisp)
        if !matches!(sp.body, BodyShape::GolemHex | BodyShape::SpiritWisp) {
            painter.circle_filled(
                Pos2::new(c.x, c.y + body_r * 0.30),
                body_r * 0.44,
                Color32::from_rgba_unmultiplied(255, 255, 255, 52),
            );
        }

        // Stage 4+ subtle chest crest / armor accent
        if stage_idx >= 4 {
            let gem = vec![
                Pos2::new(c.x, c.y - body_r * 0.66),
                Pos2::new(c.x + body_r * 0.14, c.y - body_r * 0.46),
                Pos2::new(c.x, c.y - body_r * 0.28),
                Pos2::new(c.x - body_r * 0.14, c.y - body_r * 0.46),
            ];
            painter.add(egui::Shape::convex_polygon(gem, Color32::from_rgb(248, 218, 120), Stroke::NONE));
        }

        // Expressive Blinking Eyes (GolemHex gets glowing visor eyes!)
        let blink = ((t * 0.72) % 4.6) > 4.46;
        let eye_y = if sp.body == BodyShape::Avian { c.y - body_r * 0.28 } else { c.y - body_r * 0.08 };
        let eye_dx = body_r * 0.33;
        let eye_r = (body_r * 0.15).max(1.5);
        let ink = if sp.body == BodyShape::GolemHex {
            accent
        } else if sp.body == BodyShape::SpiritWisp {
            Color32::from_rgb(255, 246, 210)
        } else {
            Color32::from_rgb(26, 22, 20)
        };
        for sign in [-1.0_f32, 1.0_f32] {
            let ex = c.x + sign * eye_dx;
            if blink {
                painter.line_segment([Pos2::new(ex - eye_r, eye_y), Pos2::new(ex + eye_r, eye_y)], Stroke::new(1.5_f32, ink));
            } else if action == CompanionAction::Celebrating || hovered {
                painter.line_segment([Pos2::new(ex - eye_r, eye_y + 1.0), Pos2::new(ex, eye_y - eye_r * 0.7)], Stroke::new(1.7_f32, ink));
                painter.line_segment([Pos2::new(ex, eye_y - eye_r * 0.7), Pos2::new(ex + eye_r, eye_y + 1.0)], Stroke::new(1.7_f32, ink));
            } else {
                painter.circle_filled(Pos2::new(ex, eye_y), eye_r, ink);
                painter.circle_filled(Pos2::new(ex - eye_r * 0.3, eye_y - eye_r * 0.3), eye_r * 0.34, Color32::WHITE);
            }
        }
        // Subtle beak / smile
        let my = eye_y + body_r * 0.24;
        if sp.body == BodyShape::Avian {
            let beak = vec![
                Pos2::new(c.x - 2.4, my - 0.5),
                Pos2::new(c.x + 2.4, my - 0.5),
                Pos2::new(c.x, my + 2.8),
            ];
            painter.add(egui::Shape::convex_polygon(beak, Color32::from_rgb(240, 176, 86), Stroke::NONE));
        } else {
            painter.line_segment([Pos2::new(c.x - 2.2, my), Pos2::new(c.x, my + 1.8)], Stroke::new(1.3_f32, ink));
            painter.line_segment([Pos2::new(c.x, my + 1.8), Pos2::new(c.x + 2.2, my)], Stroke::new(1.3_f32, ink));
        }
    }

    // Stage 4+ subtle orbiting ring
    if stage_idx >= 4 {
        let pts: Vec<Pos2> = (0..24)
            .map(|i| {
                let a = (i as f32 / 24.0) * TAU + t * 0.8;
                Pos2::new(c.x + a.cos() * radius * 0.92, c.y + a.sin() * radius * 0.26 + radius * 0.22)
            })
            .collect();
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 125)),
        ));
    }

    // Orbiting worker orbs when background tasks run
    for i in 0..active_workers.min(4) {
        let a = t * 2.1 + (i as f32) * (TAU / active_workers.min(4) as f32);
        painter.circle_filled(
            Pos2::new(c.x + a.cos() * radius * 0.94, c.y + a.sin() * radius * 0.58),
            2.4,
            Color32::from_rgb(101, 185, 130),
        );
    }

    // Minimalist live action cue
    match action {
        CompanionAction::Guarding => {
            painter.circle_stroke(c, radius * 1.02, Stroke::new(1.8_f32, Color32::from_rgb(230, 160, 74)));
        }
        CompanionAction::RunningShell => {
            let lx = c.x + radius * 0.74;
            let ly = c.y - radius * 0.20;
            painter.line_segment([Pos2::new(lx + 2.5, ly - 5.0), Pos2::new(lx - 2.0, ly)], Stroke::new(1.8_f32, Color32::from_rgb(240, 194, 88)));
            painter.line_segment([Pos2::new(lx - 2.0, ly), Pos2::new(lx + 2.5, ly + 5.0)], Stroke::new(1.8_f32, Color32::from_rgb(240, 194, 88)));
        }
        CompanionAction::Exploring => {
            painter.circle_stroke(Pos2::new(c.x + radius * 0.62, c.y - radius * 0.36), 4.0, Stroke::new(1.5_f32, accent));
        }
        _ => {}
    }

    if show_heart {
        let hy = c.y - radius * 0.88 - ((t * 2.4) % 1.0) * 5.0;
        painter.text(
            Pos2::new(c.x, hy),
            egui::Align2::CENTER_CENTER,
            "♥",
            egui::FontId::proportional(11.0),
            Color32::from_rgb(224, 118, 138),
        );
    }
}

/// Draws wearable accessories (Scarf / Goggles / Headphones / LeafSprout / TinyCrown / StarCape) + Shiny sparkles.
pub fn paint_pet_overlays(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    accessory: Option<PetAccessory>,
    is_shiny: bool,
    time_secs: f64,
) {
    let t = time_secs as f32;
    if let Some(acc) = accessory {
        match acc {
            PetAccessory::Scarf => {
                let r = Rect::from_center_size(
                    Pos2::new(center.x, center.y + radius * 0.44),
                    Vec2::new(radius * 1.16, radius * 0.24),
                );
                painter.rect_filled(r, CornerRadius::same(3), Color32::from_rgb(194, 96, 68));
                let tail = Rect::from_min_size(
                    Pos2::new(center.x + radius * 0.24, center.y + radius * 0.48),
                    Vec2::new(radius * 0.22, radius * 0.36),
                );
                painter.rect_filled(tail, CornerRadius::same(2), Color32::from_rgb(212, 120, 86));
            }
            PetAccessory::Goggles => {
                let gy = center.y - radius * 0.48;
                let col = Color32::from_rgb(214, 174, 112);
                painter.line_segment(
                    [Pos2::new(center.x - radius * 0.56, gy), Pos2::new(center.x + radius * 0.56, gy)],
                    Stroke::new(1.5_f32, col),
                );
                for sign in [-1.0_f32, 1.0_f32] {
                    painter.circle_filled(Pos2::new(center.x + sign * radius * 0.26, gy), radius * 0.19, Color32::from_rgb(92, 150, 176));
                    painter.circle_stroke(Pos2::new(center.x + sign * radius * 0.26, gy), radius * 0.19, Stroke::new(1.4_f32, col));
                }
            }
            PetAccessory::Headphones => {
                let col = Color32::from_rgb(198, 134, 88);
                let arc: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let a = std::f32::consts::PI + (i as f32 / 12.0) * std::f32::consts::PI;
                        Pos2::new(center.x + a.cos() * radius * 0.68, center.y - radius * 0.08 + a.sin() * radius * 0.68)
                    })
                    .collect();
                painter.add(egui::Shape::line(arc, Stroke::new(2.0_f32, col)));
                for sign in [-1.0_f32, 1.0_f32] {
                    let cup = Rect::from_center_size(
                        Pos2::new(center.x + sign * radius * 0.68, center.y - radius * 0.02),
                        Vec2::new(radius * 0.20, radius * 0.40),
                    );
                    painter.rect_filled(cup, CornerRadius::same(3), col);
                }
            }
            PetAccessory::LeafSprout => {
                let top = Pos2::new(center.x, center.y - radius * 0.64);
                let tip = Pos2::new(center.x, center.y - radius * 0.94);
                painter.line_segment([top, tip], Stroke::new(1.6_f32, Color32::from_rgb(112, 176, 118)));
                painter.circle_filled(Pos2::new(tip.x - radius * 0.14, tip.y - radius * 0.04), radius * 0.12, Color32::from_rgb(122, 188, 126));
                painter.circle_filled(Pos2::new(tip.x + radius * 0.14, tip.y - radius * 0.04), radius * 0.12, Color32::from_rgb(142, 202, 138));
            }
            PetAccessory::TinyCrown => {
                let y0 = center.y - radius * 0.60;
                let pts = vec![
                    Pos2::new(center.x - radius * 0.28, y0),
                    Pos2::new(center.x - radius * 0.30, y0 - radius * 0.28),
                    Pos2::new(center.x - radius * 0.10, y0 - radius * 0.12),
                    Pos2::new(center.x, y0 - radius * 0.34),
                    Pos2::new(center.x + radius * 0.10, y0 - radius * 0.12),
                    Pos2::new(center.x + radius * 0.30, y0 - radius * 0.28),
                    Pos2::new(center.x + radius * 0.28, y0),
                ];
                painter.add(egui::Shape::convex_polygon(pts, Color32::from_rgb(226, 184, 96), Stroke::NONE));
            }
            PetAccessory::StarCape => {
                let cape = vec![
                    Pos2::new(center.x - radius * 0.56, center.y + radius * 0.22),
                    Pos2::new(center.x + radius * 0.56, center.y + radius * 0.22),
                    Pos2::new(center.x + radius * 0.72, center.y + radius * 0.78),
                    Pos2::new(center.x - radius * 0.72, center.y + radius * 0.78),
                ];
                painter.add(egui::Shape::convex_polygon(
                    cape,
                    Color32::from_rgba_unmultiplied(154, 124, 194, 135),
                    Stroke::new(1.0_f32, Color32::from_rgb(232, 206, 136)),
                ));
            }
        }
    }

    if is_shiny {
        for i in 0..3 {
            let phase = (t * 2.2 + i as f32 * 2.1).sin();
            if phase > -0.2 {
                let ang = i as f32 * (TAU / 3.0) + 0.5;
                let sx = center.x + ang.cos() * radius * 0.88;
                let sy = center.y + ang.sin() * radius * 0.72;
                let sz = 2.0 + phase.max(0.0) * 2.0;
                let col = Color32::from_rgba_unmultiplied(244, 214, 134, 210);
                painter.line_segment([Pos2::new(sx - sz, sy), Pos2::new(sx + sz, sy)], Stroke::new(1.2_f32, col));
                painter.line_segment([Pos2::new(sx, sy - sz), Pos2::new(sx, sy + sz)], Stroke::new(1.2_f32, col));
            }
        }
    }
}

/// Paints a fresh pastel sunlit meadow backdrop (inspired by Skillry's Sunny Cat Hop / Corgi Meadow Dash).
/// Adapts gently to real local time (Dawn / Day / Dusk / Night) while always staying crisp & cozy!
pub fn paint_sunlit_meadow(
    painter: &egui::Painter,
    rect: Rect,
    is_dark: bool,
    time_secs: f64,
    compact: bool,
) {
    // Strictly clip sky, clouds, hills, trees & grass inside `rect` so nothing ever spills outside!
    let painter = painter.with_clip_rect(rect);
    let t = time_secs as f32;
    let w = rect.width();
    let h = rect.height();
    let horizon_y = rect.top() + h * (if compact { 0.68 } else { 0.72 });

    // 1. Pure Coastal-Morning Sky Bands (ZERO yellow/beige — crisp sky blue -> mist white horizon!)
    let (sky_top, sky_mid, hill_col, grass_top, grass_bot, sun_col) = if is_dark {
        (
            Color32::from_rgb(16, 28, 42),
            Color32::from_rgb(24, 40, 56),
            Color32::from_rgb(32, 62, 68),
            Color32::from_rgb(34, 82, 74),
            Color32::from_rgb(24, 64, 58),
            Color32::from_rgb(228, 242, 255),
        )
    } else {
        (
            Color32::from_rgb(212, 238, 255), // #D4EEFF crystal azure sky
            Color32::from_rgb(241, 250, 255), // #F1FAFF breezy mist-white horizon
            Color32::from_rgb(198, 232, 224), // #C6E8E0 fresh seafoam-mint distant hills
            Color32::from_rgb(186, 234, 192), // #BAEAC0 spring fresh emerald lawn
            Color32::from_rgb(158, 220, 168), // #9EDCA8 lush spring meadow base
            Color32::from_rgb(255, 244, 190), // #FFF4BE bright morning sun
        )
    };

    painter.rect_filled(rect, CornerRadius::same(12), sky_top);
    let mid_r = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.34), Pos2::new(rect.right(), horizon_y + 4.0));
    painter.rect_filled(mid_r, CornerRadius::ZERO, sky_mid);

    // 2. Soft Sun / Moon + Glow
    let sun_c = Pos2::new(rect.left() + w * (if compact { 0.80 } else { 0.22 }), rect.top() + h * 0.24);
    painter.circle_filled(sun_c, if compact { 12.0 } else { 20.0 }, Color32::from_rgba_unmultiplied(sun_col.r(), sun_col.g(), sun_col.b(), 65));
    painter.circle_filled(sun_c, if compact { 6.5 } else { 11.0 }, sun_col);

    // 3. Drifting Fluffy Clouds (or subtle stars in dark mode)
    let cloud_col = if is_dark {
        Color32::from_rgba_unmultiplied(210, 226, 238, 34)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 210)
    };
    let drift1 = ((t * 6.0) % (w + 40.0)) - 20.0;
    let cy1 = rect.top() + h * 0.22;
    painter.circle_filled(Pos2::new(rect.left() + drift1, cy1), if compact { 5.5 } else { 8.5 }, cloud_col);
    painter.circle_filled(Pos2::new(rect.left() + drift1 + 7.0, cy1 - 2.0), if compact { 6.5 } else { 10.0 }, cloud_col);
    painter.circle_filled(Pos2::new(rect.left() + drift1 + 14.0, cy1), if compact { 5.0 } else { 7.5 }, cloud_col);

    if !compact {
        let drift2 = (((t * 4.0) + w * 0.55) % (w + 40.0)) - 20.0;
        let cy2 = rect.top() + h * 0.30;
        painter.circle_filled(Pos2::new(rect.left() + drift2, cy2), 7.0, cloud_col);
        painter.circle_filled(Pos2::new(rect.left() + drift2 + 8.0, cy2 - 2.0), 8.5, cloud_col);
        painter.circle_filled(Pos2::new(rect.left() + drift2 + 16.0, cy2), 6.5, cloud_col);
    }

    // 4. Gentle Low Rolling Distant Hills (rising softly ~16px above the meadow horizon, leaving 70% bright open sky!)
    let hill_r1 = w * 0.32;
    let hill_r2 = w * 0.36;
    painter.circle_filled(Pos2::new(rect.left() + w * 0.24, horizon_y + hill_r1 - h * 0.16), hill_r1, hill_col);
    painter.circle_filled(Pos2::new(rect.left() + w * 0.76, horizon_y + hill_r2 - h * 0.14), hill_r2, hill_col);

    // 5. Cute Rounded Meadow Trees (on larger pasture canvas)
    if !compact {
        let tree_trunk = Color32::from_rgb(154, 122, 92);
        let tree_leaf = if is_dark { Color32::from_rgb(74, 118, 82) } else { Color32::from_rgb(144, 192, 116) };
        for tx_frac in [0.10_f32, 0.88_f32] {
            let tx = rect.left() + w * tx_frac;
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(tx - 2.5, horizon_y - 16.0), Vec2::new(5.0, 18.0)),
                CornerRadius::same(1),
                tree_trunk,
            );
            painter.circle_filled(Pos2::new(tx, horizon_y - 22.0), 11.0, tree_leaf);
            painter.circle_filled(Pos2::new(tx - 6.0, horizon_y - 17.0), 7.5, tree_leaf);
            painter.circle_filled(Pos2::new(tx + 6.0, horizon_y - 17.0), 7.5, tree_leaf);
        }
        // Subtle floating collectible star sparkles (exact Skillry Sunny Cat Hop vibe!)
        let star_col = Color32::from_rgb(246, 206, 92);
        for (i, sx_f) in [0.34_f32, 0.64_f32].iter().enumerate() {
            let sy = rect.top() + h * 0.44 + (t * 2.2 + i as f32 * 1.4).sin() * 3.0;
            let sx = rect.left() + w * *sx_f;
            painter.circle_filled(Pos2::new(sx, sy), 3.0, star_col);
            painter.circle_stroke(Pos2::new(sx, sy), 3.0, Stroke::new(0.8_f32, Color32::from_rgb(198, 146, 44)));
        }
    }

    // 6. Sunlit Fresh Meadow Lawn
    let lawn_top = Rect::from_min_max(Pos2::new(rect.left(), horizon_y), Pos2::new(rect.right(), rect.bottom()));
    painter.rect_filled(lawn_top, CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 }, grass_top);
    let lawn_bot = Rect::from_min_max(Pos2::new(rect.left(), horizon_y + (rect.bottom() - horizon_y) * 0.48), Pos2::new(rect.right(), rect.bottom()));
    painter.rect_filled(lawn_bot, CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 }, grass_bot);
}

/// Subtle pure-Rust micro-scene decors inside the Sidebar Habitat card.
pub fn paint_habitat_decors(painter: &egui::Painter, rect: Rect, decors: &[HabitatDecor], time_secs: f64) {
    let t = time_secs as f32;
    for &d in decors {
        match d {
            HabitatDecor::WarmLamp => {
                let lx = rect.right() - 16.0;
                let ly = rect.top() + 14.0;
                painter.circle_filled(Pos2::new(lx, ly), 12.0, Color32::from_rgba_unmultiplied(238, 192, 114, 22));
                painter.circle_filled(Pos2::new(lx, ly), 3.0, Color32::from_rgba_unmultiplied(240, 202, 130, 150));
            }
            HabitatDecor::RainWindow => {
                for i in 0..5 {
                    let rx = rect.left() + 14.0 + i as f32 * 38.0;
                    let ry = rect.top() + ((t * 22.0 + i as f32 * 19.0) % (rect.height() - 10.0));
                    painter.line_segment(
                        [Pos2::new(rx, ry), Pos2::new(rx - 2.0, ry + 5.0)],
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(134, 168, 196, 68)),
                    );
                }
            }
            HabitatDecor::StarryWindow => {
                for i in 0..4 {
                    let sx = rect.left() + 26.0 + i as f32 * 44.0;
                    let sy = rect.top() + 10.0 + ((i * 7) % 16) as f32;
                    let alpha = (90.0 + 70.0 * (t * 2.0 + i as f32).sin()) as u8;
                    painter.circle_filled(Pos2::new(sx, sy), 1.3, Color32::from_rgba_unmultiplied(236, 212, 146, alpha));
                }
            }
            HabitatDecor::PottedPlant => {
                let px = rect.left() + 10.0;
                let py = rect.bottom() - 8.0;
                painter.rect_filled(Rect::from_center_size(Pos2::new(px, py), Vec2::new(8.0, 6.0)), CornerRadius::same(1), Color32::from_rgba_unmultiplied(186, 118, 86, 140));
                painter.circle_filled(Pos2::new(px, py - 5.0), 4.0, Color32::from_rgba_unmultiplied(110, 166, 118, 145));
            }
            HabitatDecor::SteamingCoffee => {
                let cx = rect.right() - 12.0;
                let cy = rect.bottom() - 8.0;
                painter.rect_filled(Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(7.0, 6.0)), CornerRadius::same(1), Color32::from_rgba_unmultiplied(206, 194, 180, 120));
                let drift = (t * 2.4).sin() * 1.5;
                painter.line_segment(
                    [Pos2::new(cx + drift, cy - 5.0), Pos2::new(cx - drift, cy - 11.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(220, 212, 200, 95)),
                );
            }
            HabitatDecor::MiniKeyboard => {
                let kr = Rect::from_min_size(Pos2::new(rect.left() + 56.0, rect.bottom() - 6.0), Vec2::new(26.0, 3.5));
                painter.rect_filled(kr, CornerRadius::same(1), Color32::from_rgba_unmultiplied(166, 158, 148, 85));
            }
        }
    }
}

pub enum CompanionHabitatEvent {
    None,
    PetClicked,
    OpenHall,
    Minimize,
    OpenAdopt,
    HatchNow,
    OpenChest,
    ToggleFocusTimer,
}

/// Calm, clean Sidebar Habitat Card with Habitat Decors, Accessories, Multi-Worker Squad, Focus Timer & Mystery Chest!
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
    focus_remaining_secs: Option<u64>,
) -> CompanionHabitatEvent {
    let mut evt = CompanionHabitatEvent::None;
    let time_secs = ui.input(|i| i.time);
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));

    let sp = st.current_species();
    let (primary, _) = species_colors(&sp);

    if !st.adopted {
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(14))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                    paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs, true);
                    paint_species_creature(
                        ui.painter(),
                        rect.center(),
                        13.0,
                        &sp,
                        0.35,
                        CompanionAction::Idle,
                        time_secs,
                        0,
                        resp.hovered(),
                        false,
                        false,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new("领养数码蛋").color(p.fg).strong().size(11.6));
                        ui.label(RichText::new("10 系 · 240 种形态").color(p.fg_subtle).size(10.0));
                    });
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "选蛋").clicked() {
                            evt = CompanionHabitatEvent::OpenAdopt;
                        }
                    });
                });
            });
        return evt;
    }

    let stage = st.stage();
    let prog = st.stage_progress();
    let is_shiny = st.shiny_species.contains(&sp.id);
    // Auto-wear Headphones while Focus Companion Timer is running!
    let shown_acc = if focus_remaining_secs.is_some() {
        Some(PetAccessory::Headphones)
    } else {
        st.equipped_accessory
    };

    let card_resp = Frame::NONE
        .fill(p.card)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, if evolve_flash { p.primary_bg } else { p.border }))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, pet_resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
                    paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs, true);
                    paint_species_creature_tiered(
                        ui.painter(),
                        rect.center(),
                        16.0,
                        &sp,
                        prog,
                        action,
                        st.motion_tier,
                        time_secs,
                        active_workers,
                        pet_resp.hovered(),
                        show_heart,
                        evolve_flash,
                    );
                    paint_pet_overlays(ui.painter(), rect.center(), 16.5, shown_acc, is_shiny, time_secs);
                    if pet_resp.on_hover_text("轻点互动 (+2 XP)").clicked() {
                        evt = CompanionHabitatEvent::PetClicked;
                    }

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal(|ui| {
                            let name_lbl = truncate_chars(&sp.name, 6);
                            if ui
                                .add(egui::Label::new(RichText::new(name_lbl).color(p.fg).strong().size(11.4)).sense(Sense::click()))
                                .on_hover_text("打开 240 种宠物图鉴、工坊与联展")
                                .clicked()
                            {
                                evt = CompanionHabitatEvent::OpenHall;
                            }
                            if is_shiny {
                                ui.label(RichText::new("✦").color(p.warning_fg).size(10.0));
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "−").on_hover_text("收起到左下角").clicked() {
                                    evt = CompanionHabitatEvent::Minimize;
                                }
                                let f_lbl = if let Some(rem) = focus_remaining_secs {
                                    format!("{:02}:{:02}", rem / 60, rem % 60)
                                } else {
                                    "专注".into()
                                };
                                if btn_ghost(ui, p, &f_lbl)
                                    .on_hover_text(if focus_remaining_secs.is_some() {
                                        "宠物陪读专注中（免打扰），点击取消"
                                    } else {
                                        "开启 25 分钟宠物陪读专注钟（完成后 2× XP + 礼盒）"
                                    })
                                    .clicked()
                                {
                                    evt = CompanionHabitatEvent::ToggleFocusTimer;
                                }
                            });
                        });

                        let bar_w = ui.available_width().max(60.0);
                        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 3.5), Sense::hover());
                        ui.painter().rect_filled(bar_rect, CornerRadius::same(2), p.border);
                        let fill_w = (bar_w * prog.clamp(0.05, 1.0)).min(bar_w);
                        ui.painter().rect_filled(Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 3.5)), CornerRadius::same(2), primary);

                        ui.horizontal(|ui| {
                            let (_, hi) = stage.threshold_range();
                            let meta = if stage == EvolutionStage::Egg {
                                format!("孵化 {}/100", st.xp.min(100))
                            } else if stage == EvolutionStage::Ascended {
                                format!("{} XP", st.xp)
                            } else {
                                format!("{}/{}", st.xp, hi)
                            };
                            ui.label(RichText::new(meta).monospace().color(p.fg_subtle).size(9.6));
                            if let Some(gain) = xp_pop {
                                ui.label(RichText::new(format!("+{}", gain)).monospace().color(p.success_fg).size(9.6));
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if stage == EvolutionStage::Egg {
                                    if btn_ghost(ui, p, "孵化").on_hover_text("立即破壳孵化").clicked() {
                                        evt = CompanionHabitatEvent::HatchNow;
                                    }
                                } else if st.pending_chests > 0 {
                                    if btn_ghost(ui, p, &format!("礼盒{}", st.pending_chests))
                                        .on_hover_text("点击开启工坊盲盒礼盒（掉落软装/配饰/星尘）")
                                        .clicked()
                                    {
                                        evt = CompanionHabitatEvent::OpenChest;
                                    }
                                } else if btn_ghost(ui, p, "图鉴").clicked() {
                                    evt = CompanionHabitatEvent::OpenHall;
                                }
                            });
                        });
                    });
                });

                // Multi-Session Worker Pet Squad OR Pasture Buddies / Visiting Pet strip!
                if active_workers > 0 {
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        let squad_n = active_workers.min(3);
                        for i in 0..squad_n {
                            let sid = st
                                .unlocked_species
                                .get(i % st.unlocked_species.len().max(1))
                                .copied()
                                .unwrap_or(sp.id);
                            let helper = get_species_by_id(sid);
                            let (hr, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                            paint_species_creature(
                                ui.painter(),
                                hr.center(),
                                7.5,
                                &helper,
                                0.5,
                                CompanionAction::Coding,
                                time_secs + i as f64 * 0.4,
                                0,
                                false,
                                false,
                                false,
                            );
                        }
                        ui.label(
                            RichText::new(format!("{} 只小跟班协作中", active_workers))
                                .color(p.fg_subtle)
                                .size(9.6),
                        );
                    });
                } else if st.current_visitor_id.is_some() || st.pasture_roster.len() > 1 {
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        for &bid in st.pasture_roster.iter().filter(|&&id| id != sp.id).take(2) {
                            let buddy = get_species_by_id(bid);
                            let (hr, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            paint_species_creature(ui.painter(), hr.center(), 7.0, &buddy, 0.5, CompanionAction::Idle, time_secs, 0, false, false, false);
                        }
                        if let Some(vid) = st.current_visitor_id {
                            let vsp = get_species_by_id(vid);
                            let (vr, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            paint_species_creature(ui.painter(), vr.center(), 7.0, &vsp, 0.5, CompanionAction::Celebrating, time_secs + 0.5, 0, true, false, false);
                            ui.label(RichText::new(format!("访客 {}", truncate_chars(&vsp.name, 5))).color(p.fg_subtle).size(9.4));
                        }
                    });
                }

                let line = bubble.unwrap_or_else(|| {
                    if focus_remaining_secs.is_some() {
                        "专注陪读中，已静音杂讯"
                    } else {
                        action.status_text()
                    }
                });
                ui.add_space(3.0);
                ui.label(
                    RichText::new(truncate_chars(line, 34))
                        .color(if bubble.is_some() { p.fg } else { p.fg_subtle })
                        .size(10.0),
                );
            });
        });

    // Subtle micro-scene habitat decorations layered cleanly inside the habitat frame
    paint_habitat_decors(ui.painter(), card_resp.response.rect, &st.equipped_decors, time_secs);

    evt
}
