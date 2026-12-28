//! Procedural Pure-Rust 60fps Storybook Illustrator for ALL 240 XyzCode Pet Species (`egui::Painter`).
//!
//! Craft-first designer-toy & picture-book visual language:
//! - Softened pastel/gouache color harmony (zero harsh digital primaries)
//! - Unified warm-espresso ink outlines (`#42312B`), squishy chibi mochi silhouettes & stubby paws
//! - Expressive low-set glossy oval eyes with dual specular catchlights, peach blush & `ω` cat-mouths
//! - Smooth sinusoidal storybook meadow backdrops with puffy clouds & tiny wildflowers

use super::luxury_egg::paint_luxury_collectible_egg;
use super::pet_vfx::{paint_pet_back_vfx, paint_pet_front_vfx};
use super::{btn_ghost, truncate_chars};
use crate::theme::Palette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Sense, Shape, Stroke,
    Vec2,
};
use focusdeck_core::companion::{CompanionAction, CompanionState, EvolutionStage, PetMotionTier};
use focusdeck_core::pet_dex::{get_species_by_id, Appendage, BodyShape, HeadFeature, PetSpecies};
use focusdeck_core::pet_retention::{HabitatDecor, PetAccessory};
use std::f32::consts::{PI, TAU};

/// Warm espresso hand-drawn picture-book ink (never harsh `#000000`).
pub const STORYBOOK_INK: Color32 = Color32::from_rgb(66, 49, 43);

fn mix_rgb(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

#[derive(Clone, Copy)]
struct StorybookPalette {
    fill: Color32,
    shade: Color32,
    highlight: Color32,
    accent: Color32,
    belly: Color32,
    blush: Color32,
    ear_inner: Color32,
    ink: Color32,
}

fn storybook_palette(sp: &PetSpecies) -> StorybookPalette {
    let raw_p = Color32::from_rgb(sp.primary_rgb[0], sp.primary_rgb[1], sp.primary_rgb[2]);
    let raw_a = Color32::from_rgb(sp.accent_rgb[0], sp.accent_rgb[1], sp.accent_rgb[2]);
    let warm_cream = Color32::from_rgb(252, 245, 232);
    let warm_umbral = Color32::from_rgb(76, 56, 48);

    // Soften raw digital RGB into cohesive warm pastel gouache tones
    let fill = mix_rgb(raw_p, warm_cream, 0.24);
    let accent = mix_rgb(raw_a, warm_cream, 0.18);
    let shade = mix_rgb(fill, warm_umbral, 0.22);
    let highlight = mix_rgb(fill, Color32::from_rgb(255, 252, 245), 0.56);

    StorybookPalette {
        fill,
        shade,
        highlight,
        accent,
        belly: Color32::from_rgb(255, 247, 234),
        blush: Color32::from_rgba_unmultiplied(245, 152, 146, 145),
        ear_inner: Color32::from_rgb(245, 194, 188),
        ink: STORYBOOK_INK,
    }
}

pub fn species_colors(sp: &PetSpecies) -> (Color32, Color32) {
    let pal = storybook_palette(sp);
    (pal.fill, pal.accent)
}

/// Generates a smooth squishy chibi mochi/bean polygon (wider lower cheeks, rounded crown).
fn chibi_mochi_pts(center: Pos2, rx: f32, ry: f32, cheek_bulge: f32) -> Vec<Pos2> {
    let steps = 28;
    (0..steps)
        .map(|i| {
            let a = (i as f32 / steps as f32) * TAU;
            let sy = a.sin(); // -1 top, +1 bottom
            let cx = a.cos();
            // Lower half is slightly chubbier & squishier like a plush mascot
            let width_mod = 1.0 + cheek_bulge * sy - (cheek_bulge * 0.35) * sy * sy;
            let bottom_flatten = if sy > 0.55 { 1.0 - (sy - 0.55) * 0.16 } else { 1.0 };
            Pos2::new(
                center.x + cx * rx * width_mod,
                center.y + sy * ry * bottom_flatten,
            )
        })
        .collect()
}

/// Generates a smooth rotated oval polygon.
fn oval_pts(center: Pos2, rx: f32, ry: f32, rot: f32) -> Vec<Pos2> {
    let steps = 18;
    let (sr, cr) = rot.sin_cos();
    (0..steps)
        .map(|i| {
            let a = (i as f32 / steps as f32) * TAU;
            let lx = a.cos() * rx;
            let ly = a.sin() * ry;
            Pos2::new(center.x + lx * cr - ly * sr, center.y + lx * sr + ly * cr)
        })
        .collect()
}

/// Draws a soft rounded drop/leaf/ear shape pointing from base toward tip.
fn rounded_ear_pts(base_l: Pos2, tip: Pos2, base_r: Pos2) -> Vec<Pos2> {
    let mid_l = Pos2::new(
        base_l.x * 0.52 + tip.x * 0.48 - (tip.y - base_l.y) * 0.08,
        base_l.y * 0.52 + tip.y * 0.48 + (tip.x - base_l.x) * 0.08,
    );
    let mid_r = Pos2::new(
        base_r.x * 0.52 + tip.x * 0.48 + (tip.y - base_r.y) * 0.08,
        base_r.y * 0.52 + tip.y * 0.48 - (tip.x - base_r.x) * 0.08,
    );
    let tip_l = Pos2::new(tip.x * 0.84 + mid_l.x * 0.16, tip.y * 0.84 + mid_l.y * 0.16);
    let tip_r = Pos2::new(tip.x * 0.84 + mid_r.x * 0.16, tip.y * 0.84 + mid_r.y * 0.16);
    vec![base_l, mid_l, tip_l, tip, tip_r, mid_r, base_r]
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
    let pal = storybook_palette(sp);
    let stage_idx = sp.stage.index();
    let ink_w = (radius * 0.062).clamp(1.0, 2.2);
    let ink_stroke = Stroke::new(ink_w, pal.ink);
    let soft_ink = Stroke::new((ink_w * 0.82).max(0.9), Color32::from_rgba_unmultiplied(66, 49, 43, 215));

    // Gentle organic squash-and-stretch breathing!
    let breath = (t * 2.3).sin() * 0.032 * amp;

    let (mut dx, mut dy) = match action {
        CompanionAction::Idle => (0.0, (t * 2.2).sin() * radius * 0.036),
        CompanionAction::Thinking => (
            (t * 2.0).sin() * radius * 0.08,
            (t * 2.0).cos().abs() * radius * 0.025,
        ),
        CompanionAction::Searching => (
            (t * 8.0).sin() * radius * 0.14,
            -(t * 8.0).cos().abs() * radius * 0.03,
        ),
        CompanionAction::Coding | CompanionAction::RunningShell => (
            (t * 4.5).sin() * radius * 0.035,
            (t * 10.5).sin().abs() * radius * 0.09,
        ),
        CompanionAction::Delegating => {
            let lunge = (t * 4.0).sin().max(0.0).powi(3);
            (lunge * radius * 0.20, -lunge * radius * 0.05)
        }
        CompanionAction::WaitingSubtask => {
            let ph = t % 2.4;
            let tap = if ph < 0.9 {
                ((ph * 10.0).sin().abs()) * radius * 0.07
            } else {
                0.0
            };
            (0.0, tap)
        }
        CompanionAction::NeedsApproval => {
            let ph = t % 3.0;
            let hop = if ph < 0.8 {
                -((ph / 0.4 * PI).sin().abs()) * radius * 0.20
            } else {
                0.0
            };
            (0.0, hop)
        }
        CompanionAction::Exploring => (
            (t * 3.6).sin() * radius * 0.10,
            (t * 5.0).cos() * radius * 0.045,
        ),
        CompanionAction::Guarding => (0.0, -(t * 3.2).sin().abs() * radius * 0.035),
        CompanionAction::Compacting => (
            (t * 2.8).cos() * radius * 0.04,
            (t * 2.8).sin() * radius * 0.04,
        ),
        CompanionAction::Celebrating => (
            (t * 6.5).sin() * radius * 0.07,
            -(t * 9.5).sin().abs() * radius * 0.16,
        ),
        CompanionAction::Comforting => ((t * 5.5).sin() * radius * 0.09, radius * 0.05),
        CompanionAction::Sleeping => (0.0, radius * 0.05 + (t * 1.1).sin() * radius * 0.022),
    };
    dx *= amp;
    dy *= amp;
    if hovered {
        dy -= radius * 0.055 * amp;
    }
    let c = Pos2::new(center.x + dx, center.y + dy);

    // Subtle status badges (calm storybook indicators)
    if action == CompanionAction::NeedsApproval {
        let pulse = 0.72 + 0.28 * (t * 5.5).sin();
        let bx = c.x + radius * 0.66;
        let by = c.y - radius * 0.66;
        painter.circle_filled(
            Pos2::new(bx, by),
            (radius * 0.19).max(2.6) * pulse,
            Color32::from_rgb(245, 146, 98),
        );
        painter.circle_stroke(
            Pos2::new(bx, by),
            (radius * 0.19).max(2.6) * pulse,
            Stroke::new(1.0_f32, pal.ink),
        );
    } else if action == CompanionAction::Sleeping {
        let z_y = c.y - radius * 0.72 - ((t * 0.85) % 1.0) * radius * 0.32;
        painter.text(
            Pos2::new(c.x + radius * 0.56, z_y),
            egui::Align2::CENTER_CENTER,
            "z",
            egui::FontId::proportional((radius * 0.42).clamp(8.5, 13.0)),
            Color32::from_rgba_unmultiplied(120, 110, 104, 195),
        );
    }

    // Layer 1 Back VFX: Gentle storybook aura & genuine Evolution Ceremony Burst
    paint_pet_back_vfx(painter, c, radius, sp.stage, pal.fill, pal.accent, time_secs, evolve_flash);

    // Stage 0: Collectible Luxury Egg (with cozy storybook nest!)
    if sp.body == BodyShape::EggOvoid || sp.stage == EvolutionStage::Egg {
        paint_luxury_collectible_egg(
            painter,
            c,
            radius,
            sp.family,
            stage_progress,
            action,
            time_secs,
            hovered,
            show_heart,
            evolve_flash,
        );
    } else {
        // Grounded Warm Elliptical Contact Shadow
        let shadow_y = center.y + radius * 0.72;
        painter.add(Shape::convex_polygon(
            oval_pts(Pos2::new(center.x, shadow_y), radius * 0.56, radius * 0.15, 0.0),
            Color32::from_rgba_unmultiplied(64, 52, 42, 46),
            Stroke::NONE,
        ));

        // Stage 7 Ascended soft butter-gold halo
        if sp.stage == EvolutionStage::Ascended {
            let halo_c = Pos2::new(c.x, c.y - radius * 0.88);
            painter.add(Shape::closed_line(
                oval_pts(halo_c, radius * 0.44, radius * 0.13, 0.0),
                Stroke::new((ink_w * 1.15).max(1.5), Color32::from_rgb(244, 206, 118)),
            ));
        }

        // Back Appendages (wings, fluffy tail, cozy leaf cape, floating pastel charms)
        match sp.appendage {
            Appendage::BoltWings | Appendage::SolarWings | Appendage::WaveFins => {
                let flap = (t * 5.2).sin() * 0.16;
                for sign in [-1.0_f32, 1.0_f32] {
                    let wc = Pos2::new(c.x + sign * radius * 0.74, c.y - radius * (0.04 + flap * 0.6));
                    let pts = oval_pts(wc, radius * 0.36, radius * 0.22, sign * (-0.38 - flap));
                    painter.add(Shape::convex_polygon(pts, pal.accent, soft_ink));
                    // Inner wing feather puff
                    let inner = oval_pts(
                        Pos2::new(wc.x - sign * radius * 0.04, wc.y + radius * 0.03),
                        radius * 0.20,
                        radius * 0.11,
                        sign * (-0.32 - flap),
                    );
                    painter.add(Shape::convex_polygon(inner, pal.belly, Stroke::NONE));
                }
            }
            Appendage::FlameTail | Appendage::FluffyTail => {
                let wag = (t * 4.2).sin() * 0.16;
                let tc = Pos2::new(c.x + radius * 0.64, c.y + radius * (0.22 + wag * 0.6));
                painter.add(Shape::convex_polygon(
                    oval_pts(tc, radius * 0.30, radius * 0.22, -0.35 + wag),
                    pal.accent,
                    soft_ink,
                ));
                painter.circle_filled(
                    Pos2::new(tc.x + radius * 0.10, tc.y - radius * 0.08),
                    radius * 0.13,
                    pal.belly,
                );
            }
            Appendage::LeafCape | Appendage::ShadowCloak => {
                let cloak = vec![
                    Pos2::new(c.x - radius * 0.54, c.y + radius * 0.06),
                    Pos2::new(c.x, c.y - radius * 0.14),
                    Pos2::new(c.x + radius * 0.54, c.y + radius * 0.06),
                    Pos2::new(c.x + radius * 0.64, c.y + radius * 0.62),
                    Pos2::new(c.x, c.y + radius * 0.70),
                    Pos2::new(c.x - radius * 0.64, c.y + radius * 0.62),
                ];
                painter.add(Shape::convex_polygon(cloak, pal.accent, soft_ink));
            }
            Appendage::ShieldPlates => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let sc = Pos2::new(c.x + sign * radius * 0.68, c.y + radius * 0.12);
                    painter.add(Shape::convex_polygon(
                        oval_pts(sc, radius * 0.18, radius * 0.28, sign * 0.18),
                        pal.accent,
                        soft_ink,
                    ));
                }
            }
            Appendage::CrystalRing | Appendage::StarOrbs => {
                for i in 0..3 {
                    let a = t * 1.4 + i as f32 * (TAU / 3.0);
                    let op = Pos2::new(c.x + a.cos() * radius * 0.88, c.y + a.sin() * radius * 0.44);
                    painter.circle_filled(op, (radius * 0.11).max(2.0), pal.accent);
                    painter.circle_stroke(op, (radius * 0.11).max(2.0), Stroke::new(0.8_f32, pal.ink));
                }
            }
            Appendage::None => {}
        }

        let stage_scale = match stage_idx {
            1 => 0.88,
            2 => 0.94,
            3 | 4 => 1.00,
            5 | 6 => 1.04,
            _ => 1.07,
        };
        let body_r = radius * 0.59 * stage_scale;
        let rx = body_r * (1.03 + breath);
        let ry = body_r * (0.97 - breath);

        // Head Features BEHIND/ON Crown (rounded, cozy storybook ears/horns/crests with warm ink)
        match sp.head {
            HeadFeature::CatEars => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let outer = rounded_ear_pts(
                        Pos2::new(c.x + sign * body_r * 0.26, c.y - body_r * 0.66),
                        Pos2::new(c.x + sign * body_r * 0.72, c.y - body_r * 1.24),
                        Pos2::new(c.x + sign * body_r * 0.82, c.y - body_r * 0.34),
                    );
                    painter.add(Shape::convex_polygon(outer, pal.fill, ink_stroke));
                    let inner = rounded_ear_pts(
                        Pos2::new(c.x + sign * body_r * 0.38, c.y - body_r * 0.64),
                        Pos2::new(c.x + sign * body_r * 0.66, c.y - body_r * 1.05),
                        Pos2::new(c.x + sign * body_r * 0.72, c.y - body_r * 0.46),
                    );
                    painter.add(Shape::convex_polygon(inner, pal.ear_inner, Stroke::NONE));
                }
            }
            HeadFeature::FoxEars => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let outer = rounded_ear_pts(
                        Pos2::new(c.x + sign * body_r * 0.18, c.y - body_r * 0.66),
                        Pos2::new(c.x + sign * body_r * 0.86, c.y - body_r * 1.42),
                        Pos2::new(c.x + sign * body_r * 0.80, c.y - body_r * 0.28),
                    );
                    painter.add(Shape::convex_polygon(outer, pal.fill, ink_stroke));
                    let inner = rounded_ear_pts(
                        Pos2::new(c.x + sign * body_r * 0.32, c.y - body_r * 0.64),
                        Pos2::new(c.x + sign * body_r * 0.74, c.y - body_r * 1.18),
                        Pos2::new(c.x + sign * body_r * 0.68, c.y - body_r * 0.42),
                    );
                    painter.add(Shape::convex_polygon(inner, pal.ear_inner, Stroke::NONE));
                }
            }
            HeadFeature::TwinHorns => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let hc = Pos2::new(c.x + sign * body_r * 0.50, c.y - body_r * 0.90);
                    painter.add(Shape::convex_polygon(
                        oval_pts(hc, body_r * 0.18, body_r * 0.32, sign * 0.35),
                        pal.accent,
                        soft_ink,
                    ));
                }
            }
            HeadFeature::Antlers => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let base = Pos2::new(c.x + sign * body_r * 0.32, c.y - body_r * 0.72);
                    let tip = Pos2::new(c.x + sign * body_r * 0.68, c.y - body_r * 1.32);
                    let col = Color32::from_rgb(168, 126, 94);
                    painter.line_segment([base, tip], Stroke::new((ink_w * 1.5).max(1.8), col));
                    painter.line_segment(
                        [
                            Pos2::new(c.x + sign * body_r * 0.50, c.y - body_r * 1.02),
                            Pos2::new(c.x + sign * body_r * 0.34, c.y - body_r * 1.24),
                        ],
                        Stroke::new((ink_w * 1.2).max(1.4), col),
                    );
                    painter.circle_filled(tip, (body_r * 0.10).max(1.5), col);
                }
            }
            HeadFeature::Antenna => {
                let stem = [
                    Pos2::new(c.x, c.y - body_r * 0.84),
                    Pos2::new(c.x + (t * 3.0).sin() * body_r * 0.12, c.y - body_r * 1.26),
                ];
                painter.line_segment(stem, ink_stroke);
                painter.circle_filled(stem[1], (body_r * 0.18).max(2.2), pal.accent);
                painter.circle_stroke(stem[1], (body_r * 0.18).max(2.2), soft_ink);
            }
            HeadFeature::PlumeCrest => {
                for (dx_f, dy_f, rot) in [(-0.14_f32, -1.02_f32, -0.35_f32), (0.04, -1.12, 0.15)] {
                    let pc = Pos2::new(c.x + body_r * dx_f, c.y + body_r * dy_f);
                    painter.add(Shape::convex_polygon(
                        oval_pts(pc, body_r * 0.18, body_r * 0.30, rot),
                        pal.accent,
                        soft_ink,
                    ));
                }
            }
            HeadFeature::FinCrown => {
                for (dx_f, r_f) in [(-0.34_f32, 0.18_f32), (0.0, 0.24), (0.34, 0.18)] {
                    let fc = Pos2::new(c.x + body_r * dx_f, c.y - body_r * 0.92);
                    painter.circle_filled(fc, body_r * r_f, pal.accent);
                    painter.circle_stroke(fc, body_r * r_f, soft_ink);
                }
            }
            HeadFeature::CrystalSpike => {
                let spk = rounded_ear_pts(
                    Pos2::new(c.x - body_r * 0.20, c.y - body_r * 0.78),
                    Pos2::new(c.x, c.y - body_r * 1.32),
                    Pos2::new(c.x + body_r * 0.20, c.y - body_r * 0.78),
                );
                painter.add(Shape::convex_polygon(spk, pal.accent, soft_ink));
            }
            HeadFeature::ShadowTuft => {
                for sign in [-1.0_f32, 1.0_f32] {
                    let tc = Pos2::new(c.x + sign * body_r * 0.46, c.y - body_r * 0.86);
                    painter.add(Shape::convex_polygon(
                        oval_pts(tc, body_r * 0.26, body_r * 0.16, sign * -0.45),
                        pal.accent,
                        soft_ink,
                    ));
                }
            }
            HeadFeature::SunHalo => {
                painter.circle_stroke(
                    Pos2::new(c.x, c.y - body_r * 1.08),
                    body_r * 0.26,
                    Stroke::new((ink_w * 1.05).max(1.4), Color32::from_rgb(242, 198, 108)),
                );
            }
            HeadFeature::None => {}
        }

        // Stubby Cute Chibi Feet / Paws peeking beneath the body!
        if !matches!(sp.body, BodyShape::SpiritWisp | BodyShape::Aquatic) {
            let foot_y = c.y + ry * 0.86;
            let foot_col = if sp.body == BodyShape::Avian {
                Color32::from_rgb(242, 184, 102)
            } else {
                pal.shade
            };
            for sign in [-1.0_f32, 1.0_f32] {
                let fx = c.x + sign * rx * 0.44;
                let step = if matches!(action, CompanionAction::Exploring | CompanionAction::Searching) {
                    (t * 10.0 + sign).sin() * body_r * 0.08
                } else {
                    0.0
                };
                painter.add(Shape::convex_polygon(
                    oval_pts(Pos2::new(fx, foot_y + step), body_r * 0.22, body_r * 0.14, sign * 0.12),
                    foot_col,
                    soft_ink,
                ));
            }
        }

        // Main Plush Body Silhouette (9 distinct, ultra-cute designer-toy archetypes!)
        match sp.body {
            BodyShape::GolemHex => {
                // Cozy Ceramic Chibi Tin-Bot (beveled plush pill body, zero harsh cyber edges!)
                let rect = Rect::from_center_size(c, Vec2::new(rx * 2.04, ry * 1.92));
                let cr = CornerRadius::same((body_r * 0.56).clamp(6.0, 28.0) as u8);
                painter.rect_filled(rect, cr, pal.fill);
                // Warm ceramic lower shade
                let shade_r = Rect::from_min_max(
                    Pos2::new(rect.left() + 1.5, c.y + ry * 0.36),
                    Pos2::new(rect.right() - 1.5, rect.bottom() - 1.0),
                );
                painter.rect_filled(
                    shade_r,
                    CornerRadius { nw: 0, ne: 0, sw: cr.sw, se: cr.se },
                    Color32::from_rgba_unmultiplied(pal.shade.r(), pal.shade.g(), pal.shade.b(), 120),
                );
                painter.rect_stroke(rect, cr, ink_stroke, egui::StrokeKind::Outside);
                // Cozy rounded dark-espresso face screen visor
                let visor = Rect::from_center_size(
                    Pos2::new(c.x, c.y + body_r * 0.02),
                    Vec2::new(rx * 1.38, ry * 0.72),
                );
                painter.rect_filled(
                    visor,
                    CornerRadius::same((body_r * 0.28).clamp(4.0, 14.0) as u8),
                    Color32::from_rgb(52, 43, 40),
                );
                // Top-left vinyl gloss
                painter.add(Shape::convex_polygon(
                    oval_pts(Pos2::new(c.x - rx * 0.44, c.y - ry * 0.56), rx * 0.24, ry * 0.12, -0.3),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 130),
                    Stroke::NONE,
                ));
            }
            BodyShape::Ursine => {
                // Chubby teddy-bear ears + squishy bear body
                for sign in [-1.0_f32, 1.0_f32] {
                    let ec = Pos2::new(c.x + sign * rx * 0.72, c.y - ry * 0.72);
                    painter.circle_filled(ec, body_r * 0.34, pal.fill);
                    painter.circle_stroke(ec, body_r * 0.34, ink_stroke);
                    painter.circle_filled(ec, body_r * 0.18, pal.ear_inner);
                }
                let pts = chibi_mochi_pts(c, rx * 1.08, ry * 1.02, 0.14);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
            BodyShape::Dragonoid => {
                // Adorable plump baby-dragon silhouette (pear-shaped cozy body + soft cream tummy stripes)
                let pts = chibi_mochi_pts(c, rx * 1.04, ry * 1.06, 0.18);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
            BodyShape::Vulpine => {
                // Plush rounded fox-mochi with fluffy side-cheek tufts!
                for sign in [-1.0_f32, 1.0_f32] {
                    let tuft = Pos2::new(c.x + sign * rx * 0.90, c.y + ry * 0.14);
                    painter.add(Shape::convex_polygon(
                        oval_pts(tuft, body_r * 0.28, body_r * 0.18, sign * -0.25),
                        pal.fill,
                        soft_ink,
                    ));
                }
                let pts = chibi_mochi_pts(c, rx * 1.04, ry * 0.98, 0.16);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
            BodyShape::Feline => {
                // Squishy round neko-mochi silhouette + delicate espresso whiskers
                let pts = chibi_mochi_pts(c, rx * 1.04, ry * 0.98, 0.14);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
                for sign in [-1.0_f32, 1.0_f32] {
                    for (dy_f, tilt) in [(0.06_f32, -0.08_f32), (0.20, 0.06)] {
                        painter.line_segment(
                            [
                                Pos2::new(c.x + sign * rx * 0.68, c.y + ry * dy_f),
                                Pos2::new(c.x + sign * rx * 1.14, c.y + ry * (dy_f + tilt)),
                            ],
                            Stroke::new((ink_w * 0.65).max(0.8), Color32::from_rgba_unmultiplied(66, 49, 43, 175)),
                        );
                    }
                }
            }
            BodyShape::Avian => {
                // Round chubby round-bird (Finch / Robin plush silhouette!) + tiny side tuck-wings
                let pts = chibi_mochi_pts(c, rx * 1.00, ry * 1.04, 0.15);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
                for sign in [-1.0_f32, 1.0_f32] {
                    let wc = Pos2::new(c.x + sign * rx * 0.86, c.y + ry * 0.16);
                    painter.add(Shape::convex_polygon(
                        oval_pts(wc, body_r * 0.24, body_r * 0.36, sign * -0.22),
                        pal.shade,
                        soft_ink,
                    ));
                }
            }
            BodyShape::Aquatic => {
                // Plump otter/seal/axolotl-inspired water mochi with cute side flippers
                for sign in [-1.0_f32, 1.0_f32] {
                    let fc = Pos2::new(c.x + sign * rx * 0.94, c.y + ry * 0.24);
                    painter.add(Shape::convex_polygon(
                        oval_pts(fc, body_r * 0.30, body_r * 0.16, sign * 0.35),
                        pal.accent,
                        soft_ink,
                    ));
                }
                let pts = chibi_mochi_pts(c, rx * 1.04, ry * 0.96, 0.16);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
            BodyShape::SpiritWisp => {
                // Adorable cloud-ghost / lantern spirit silhouette with gentle wavy bottom
                let pts = vec![
                    Pos2::new(c.x, c.y - ry * 1.12),
                    Pos2::new(c.x + rx * 0.68, c.y - ry * 0.64),
                    Pos2::new(c.x + rx * 0.96, c.y + ry * 0.04),
                    Pos2::new(c.x + rx * 0.78, c.y + ry * 0.84),
                    Pos2::new(c.x + rx * 0.30, c.y + ry * 0.68),
                    Pos2::new(c.x, c.y + ry * 0.88),
                    Pos2::new(c.x - rx * 0.30, c.y + ry * 0.68),
                    Pos2::new(c.x - rx * 0.78, c.y + ry * 0.84),
                    Pos2::new(c.x - rx * 0.96, c.y + ry * 0.04),
                    Pos2::new(c.x - rx * 0.68, c.y - ry * 0.64),
                ];
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
            _ => {
                // ChibiRound classic viral squishy mochi bean!
                let pts = chibi_mochi_pts(c, rx * 1.06, ry * 0.98, 0.16);
                painter.add(Shape::convex_polygon(pts, pal.fill, ink_stroke));
            }
        }

        // Soft Plush Cream Belly Patch + Top-Left Matte Vinyl Specular Gloss (non-Golem)
        if sp.body != BodyShape::GolemHex {
            // Cozy butter-cream belly oval
            if sp.body != BodyShape::SpiritWisp {
                painter.add(Shape::convex_polygon(
                    oval_pts(
                        Pos2::new(c.x, c.y + ry * 0.36),
                        rx * 0.56,
                        ry * 0.40,
                        0.0,
                    ),
                    Color32::from_rgba_unmultiplied(pal.belly.r(), pal.belly.g(), pal.belly.b(), 200),
                    Stroke::NONE,
                ));
            }
            // Tiny stubby side-paws resting happily on the belly
            if !matches!(sp.body, BodyShape::Avian | BodyShape::Aquatic | BodyShape::SpiritWisp) && radius >= 15.0 {
                for sign in [-1.0_f32, 1.0_f32] {
                    let pc = Pos2::new(c.x + sign * rx * 0.52, c.y + ry * 0.42);
                    painter.add(Shape::convex_polygon(
                        oval_pts(pc, body_r * 0.17, body_r * 0.13, sign * -0.4),
                        pal.fill,
                        Stroke::new((ink_w * 0.75).max(0.85), pal.ink),
                    ));
                }
            }
            // Soft top-left storybook bounce light
            painter.add(Shape::convex_polygon(
                oval_pts(
                    Pos2::new(c.x - rx * 0.36, c.y - ry * 0.48),
                    rx * 0.24,
                    ry * 0.13,
                    -0.42,
                ),
                Color32::from_rgba_unmultiplied(pal.highlight.r(), pal.highlight.g(), pal.highlight.b(), 140),
                Stroke::NONE,
            ));
        }

        // Stage 4+ delicate golden charm badge on forehead (refined, never loud!)
        if stage_idx >= 4 && radius >= 15.0 {
            let gy = c.y - ry * 0.58;
            let gem = vec![
                Pos2::new(c.x, gy - body_r * 0.14),
                Pos2::new(c.x + body_r * 0.11, gy),
                Pos2::new(c.x, gy + body_r * 0.14),
                Pos2::new(c.x - body_r * 0.11, gy),
            ];
            painter.add(Shape::convex_polygon(
                gem,
                Color32::from_rgb(248, 214, 122),
                Stroke::new(0.8_f32, pal.ink),
            ));
        }

        // ====================================================================
        // VIRAL PICTURE-BOOK FACE: Low-set Glossy Oval Eyes, Peach Blush & ω Mouth
        // ====================================================================
        let blink = ((t * 0.70) % 4.8) > 4.66;
        let eye_y = if sp.body == BodyShape::Avian {
            c.y - ry * 0.10
        } else {
            c.y + ry * 0.02
        };
        let eye_dx = rx * 0.36;
        let eye_rx = (body_r * 0.155).max(1.5);
        let eye_ry = (body_r * 0.185).max(1.8);
        let eye_ink = if sp.body == BodyShape::GolemHex {
            Color32::from_rgb(250, 224, 152)
        } else {
            pal.ink
        };

        // Soft Strawberry-Milk Elliptical Cheek Blush (the ultimate "cute & warm" touch!)
        if sp.body != BodyShape::GolemHex {
            for sign in [-1.0_f32, 1.0_f32] {
                painter.add(Shape::convex_polygon(
                    oval_pts(
                        Pos2::new(c.x + sign * rx * 0.54, eye_y + body_r * 0.22),
                        body_r * 0.19,
                        body_r * 0.11,
                        0.0,
                    ),
                    pal.blush,
                    Stroke::NONE,
                ));
            }
        }

        // Expressive Eyes matching CompanionAction
        for sign in [-1.0_f32, 1.0_f32] {
            let ex = c.x + sign * eye_dx;
            if action == CompanionAction::Sleeping || blink {
                // Gentle curved sleeping/blinking arc `◡`
                let arc: Vec<Pos2> = (0..=6)
                    .map(|k| {
                        let f = (k as f32 / 6.0) * 2.0 - 1.0;
                        Pos2::new(ex + f * eye_rx * 1.15, eye_y + (1.0 - f * f) * eye_ry * 0.38)
                    })
                    .collect();
                painter.add(Shape::line(arc, Stroke::new((ink_w * 0.95).max(1.2), eye_ink)));
            } else if action == CompanionAction::Celebrating || hovered {
                // Joyful curved happy eyes `◠`
                let arc: Vec<Pos2> = (0..=6)
                    .map(|k| {
                        let f = (k as f32 / 6.0) * 2.0 - 1.0;
                        Pos2::new(ex + f * eye_rx * 1.15, eye_y + f * f * eye_ry * 0.65 - eye_ry * 0.25)
                    })
                    .collect();
                painter.add(Shape::line(arc, Stroke::new((ink_w * 1.05).max(1.3), eye_ink)));
            } else {
                // Glossy Vertical-Oval Kawaii Eye + Dual Specular Catchlights!
                painter.add(Shape::convex_polygon(
                    oval_pts(Pos2::new(ex, eye_y), eye_rx, eye_ry, 0.0),
                    eye_ink,
                    Stroke::NONE,
                ));
                if sp.body != BodyShape::GolemHex {
                    // Main upper-left sparkle highlight
                    painter.circle_filled(
                        Pos2::new(ex - eye_rx * 0.32, eye_y - eye_ry * 0.34),
                        (eye_rx * 0.42).max(0.8),
                        Color32::WHITE,
                    );
                    // Secondary lower-right micro twinkle (instant plush character depth!)
                    if radius >= 15.0 {
                        painter.circle_filled(
                            Pos2::new(ex + eye_rx * 0.28, eye_y + eye_ry * 0.34),
                            (eye_rx * 0.20).max(0.6),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                        );
                    }
                }
            }
        }

        // Cute Expressive Mouth / Beak
        let my = eye_y + body_r * 0.20;
        let mouth_stroke = Stroke::new((ink_w * 0.78).max(1.0), eye_ink);
        if sp.body == BodyShape::Avian {
            // Soft rounded golden-peach bird beak
            let beak = oval_pts(Pos2::new(c.x, my + 0.5), (body_r * 0.16).max(2.0), (body_r * 0.11).max(1.5), 0.0);
            painter.add(Shape::convex_polygon(
                beak,
                Color32::from_rgb(245, 186, 102),
                Stroke::new((ink_w * 0.65).max(0.8), pal.ink),
            ));
        } else if action == CompanionAction::Celebrating || hovered {
            // Happy rosy open smile!
            let mw = (body_r * 0.18).max(2.2);
            let smile = vec![
                Pos2::new(c.x - mw, my - 0.4),
                Pos2::new(c.x + mw, my - 0.4),
                Pos2::new(c.x + mw * 0.65, my + mw * 0.85),
                Pos2::new(c.x, my + mw * 1.05),
                Pos2::new(c.x - mw * 0.65, my + mw * 0.85),
            ];
            painter.add(Shape::convex_polygon(
                smile,
                Color32::from_rgb(238, 134, 136),
                Stroke::new((ink_w * 0.68).max(0.85), eye_ink),
            ));
        } else if matches!(action, CompanionAction::Thinking | CompanionAction::Coding | CompanionAction::Searching) {
            // Cute tiny concentrated `o` mouth
            painter.circle_stroke(Pos2::new(c.x, my + 1.0), (body_r * 0.09).max(1.3), mouth_stroke);
        } else {
            // Signature adorable `ω` (w) storybook cat-smile!
            let mw = (body_r * 0.20).max(2.2);
            let mh = (body_r * 0.09).max(1.2);
            let w_pts = vec![
                Pos2::new(c.x - mw, my),
                Pos2::new(c.x - mw * 0.5, my + mh),
                Pos2::new(c.x, my - mh * 0.25),
                Pos2::new(c.x + mw * 0.5, my + mh),
                Pos2::new(c.x + mw, my),
            ];
            painter.add(Shape::line(w_pts, mouth_stroke));
        }
    }

    // Orbiting worker buddy dots when parallel background tasks run
    for i in 0..active_workers.min(4) {
        let a = t * 1.9 + (i as f32) * (TAU / active_workers.min(4) as f32);
        let wp = Pos2::new(c.x + a.cos() * radius * 0.94, c.y + a.sin() * radius * 0.52);
        painter.circle_filled(wp, 2.5, Color32::from_rgb(138, 198, 152));
        painter.circle_stroke(wp, 2.5, Stroke::new(0.8_f32, pal.ink));
    }

    // Layer 2 Front VFX: Storybook sparkles, floating hearts & genuine evolution ceremony burst
    paint_pet_front_vfx(
        painter,
        c,
        radius,
        sp.stage,
        action,
        pal.accent,
        time_secs,
        show_heart,
        evolve_flash,
    );
}

/// Draws hand-outlined wearable accessories (Scarf / Goggles / Headphones / LeafSprout / TinyCrown / StarCape) + Shiny sparkles.
pub fn paint_pet_overlays(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    accessory: Option<PetAccessory>,
    is_shiny: bool,
    time_secs: f64,
) {
    let t = time_secs as f32;
    let ink = Stroke::new((radius * 0.048).clamp(0.85, 1.5), STORYBOOK_INK);

    if let Some(acc) = accessory {
        match acc {
            PetAccessory::Scarf => {
                let r = Rect::from_center_size(
                    Pos2::new(center.x, center.y + radius * 0.44),
                    Vec2::new(radius * 1.14, radius * 0.24),
                );
                painter.rect_filled(r, CornerRadius::same(5), Color32::from_rgb(224, 126, 108));
                painter.rect_stroke(r, CornerRadius::same(5), ink, egui::StrokeKind::Outside);
                let tail = Rect::from_min_size(
                    Pos2::new(center.x + radius * 0.24, center.y + radius * 0.48),
                    Vec2::new(radius * 0.24, radius * 0.36),
                );
                painter.rect_filled(tail, CornerRadius::same(4), Color32::from_rgb(236, 150, 128));
                painter.rect_stroke(tail, CornerRadius::same(4), ink, egui::StrokeKind::Outside);
            }
            PetAccessory::Goggles => {
                let gy = center.y - radius * 0.46;
                let strap = Color32::from_rgb(186, 146, 102);
                painter.line_segment(
                    [Pos2::new(center.x - radius * 0.56, gy), Pos2::new(center.x + radius * 0.56, gy)],
                    Stroke::new(2.0_f32, strap),
                );
                for sign in [-1.0_f32, 1.0_f32] {
                    let gc = Pos2::new(center.x + sign * radius * 0.26, gy);
                    painter.circle_filled(gc, radius * 0.19, Color32::from_rgb(166, 214, 224));
                    painter.circle_stroke(gc, radius * 0.19, ink);
                    painter.circle_filled(Pos2::new(gc.x - radius * 0.06, gc.y - radius * 0.06), radius * 0.05, Color32::WHITE);
                }
            }
            PetAccessory::Headphones => {
                let col = Color32::from_rgb(222, 166, 124);
                let arc: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let a = PI + (i as f32 / 12.0) * PI;
                        Pos2::new(center.x + a.cos() * radius * 0.68, center.y - radius * 0.08 + a.sin() * radius * 0.68)
                    })
                    .collect();
                painter.add(Shape::line(arc, Stroke::new(2.6_f32, STORYBOOK_INK)));
                let arc_in: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let a = PI + (i as f32 / 12.0) * PI;
                        Pos2::new(center.x + a.cos() * radius * 0.68, center.y - radius * 0.08 + a.sin() * radius * 0.68)
                    })
                    .collect();
                painter.add(Shape::line(arc_in, Stroke::new(1.5_f32, col)));
                for sign in [-1.0_f32, 1.0_f32] {
                    let cup = Rect::from_center_size(
                        Pos2::new(center.x + sign * radius * 0.68, center.y - radius * 0.02),
                        Vec2::new(radius * 0.22, radius * 0.40),
                    );
                    painter.rect_filled(cup, CornerRadius::same(5), col);
                    painter.rect_stroke(cup, CornerRadius::same(5), ink, egui::StrokeKind::Outside);
                }
            }
            PetAccessory::LeafSprout => {
                let top = Pos2::new(center.x, center.y - radius * 0.58);
                let tip = Pos2::new(center.x, center.y - radius * 0.88);
                painter.line_segment([top, tip], Stroke::new(1.8_f32, STORYBOOK_INK));
                for (sign, rot) in [(-1.0_f32, -0.5_f32), (1.0, 0.5)] {
                    let lc = Pos2::new(tip.x + sign * radius * 0.16, tip.y - radius * 0.04);
                    painter.add(Shape::convex_polygon(
                        oval_pts(lc, radius * 0.16, radius * 0.10, rot),
                        Color32::from_rgb(152, 206, 144),
                        ink,
                    ));
                }
            }
            PetAccessory::TinyCrown => {
                let y0 = center.y - radius * 0.58;
                let pts = vec![
                    Pos2::new(center.x - radius * 0.26, y0),
                    Pos2::new(center.x - radius * 0.28, y0 - radius * 0.26),
                    Pos2::new(center.x - radius * 0.10, y0 - radius * 0.12),
                    Pos2::new(center.x, y0 - radius * 0.32),
                    Pos2::new(center.x + radius * 0.10, y0 - radius * 0.12),
                    Pos2::new(center.x + radius * 0.28, y0 - radius * 0.26),
                    Pos2::new(center.x + radius * 0.26, y0),
                ];
                painter.add(Shape::convex_polygon(pts, Color32::from_rgb(246, 208, 114), ink));
                painter.circle_filled(Pos2::new(center.x, y0 - radius * 0.10), (radius * 0.05).max(1.2), Color32::from_rgb(236, 128, 128));
            }
            PetAccessory::StarCape => {
                let cape = vec![
                    Pos2::new(center.x - radius * 0.54, center.y + radius * 0.22),
                    Pos2::new(center.x + radius * 0.54, center.y + radius * 0.22),
                    Pos2::new(center.x + radius * 0.68, center.y + radius * 0.74),
                    Pos2::new(center.x - radius * 0.68, center.y + radius * 0.74),
                ];
                painter.add(Shape::convex_polygon(
                    cape,
                    Color32::from_rgba_unmultiplied(186, 162, 218, 165),
                    ink,
                ));
            }
        }
    }

    if is_shiny {
        for i in 0..3 {
            let phase = (t * 2.0 + i as f32 * 2.1).sin();
            if phase > -0.15 {
                let ang = i as f32 * (TAU / 3.0) + 0.5;
                let sx = center.x + ang.cos() * radius * 0.88;
                let sy = center.y + ang.sin() * radius * 0.70;
                let sz = 2.0 + phase.max(0.0) * 2.0;
                let col = Color32::from_rgba_unmultiplied(248, 218, 134, 215);
                painter.line_segment([Pos2::new(sx - sz, sy), Pos2::new(sx + sz, sy)], Stroke::new(1.2_f32, col));
                painter.line_segment([Pos2::new(sx, sy - sz), Pos2::new(sx, sy + sz)], Stroke::new(1.2_f32, col));
            }
        }
    }
}

/// Paints a cozy, storybook-illustrated Meadow Vignette (luminous pastel sky, puffy clouds,
/// silky mathematically-convex rolling sage hills & tiny daisy wildflowers — zero harsh stripes!).
pub fn paint_sunlit_meadow(
    painter: &egui::Painter,
    rect: Rect,
    is_dark: bool,
    time_secs: f64,
    compact: bool,
) {
    let painter = painter.with_clip_rect(rect);
    let t = time_secs as f32;
    let w = rect.width();
    let h = rect.height();
    let horizon_y = rect.top() + h * (if compact { 0.60 } else { 0.62 });

    let (sky_top, sky_mid, sky_hor, hill_far, hill_near, meadow_floor, sun_col) = if is_dark {
        (
            Color32::from_rgb(24, 36, 44),   // Deep alpine twilight indigo-teal
            Color32::from_rgb(34, 50, 56),   // Mid misty dusk
            Color32::from_rgb(46, 66, 66),   // Soft horizon mist
            Color32::from_rgb(44, 68, 58),   // Far pine hill
            Color32::from_rgb(35, 56, 48),   // Near moss hill
            Color32::from_rgb(28, 46, 39),   // Grounded meadow floor
            Color32::from_rgb(250, 236, 186),
        )
    } else {
        (
            Color32::from_rgb(198, 224, 226), // Luminous pastel morning sky blue-mint
            Color32::from_rgb(224, 238, 234), // Breezy soft mid-sky
            Color32::from_rgb(250, 243, 222), // Warm butter-cream sunrise horizon
            Color32::from_rgb(186, 210, 178), // Pastel sage distant hill
            Color32::from_rgb(156, 188, 148), // Warm matcha near slope
            Color32::from_rgb(138, 174, 132), // Cozy illustrated meadow grass
            Color32::from_rgb(255, 236, 174), // Warm morning sun
        )
    };

    // 1. Soft 3-step Storybook Sky Gradient (crisp contrast for puffy cream clouds!)
    painter.rect_filled(rect, CornerRadius::same(12), sky_top);
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.24), Pos2::new(rect.right(), horizon_y + 4.0)),
        CornerRadius::ZERO,
        sky_mid,
    );
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.44), Pos2::new(rect.right(), horizon_y + 8.0)),
        CornerRadius::ZERO,
        sky_hor,
    );

    // 2. Warm Sun / Moon Glow (gentle, never washes out sky)
    let sun_c = Pos2::new(rect.left() + w * (if compact { 0.80 } else { 0.20 }), rect.top() + h * 0.22);
    painter.circle_filled(
        sun_c,
        if compact { 9.0 } else { 20.0 },
        Color32::from_rgba_unmultiplied(sun_col.r(), sun_col.g(), sun_col.b(), 58),
    );
    painter.circle_filled(
        sun_c,
        if compact { 4.2 } else { 8.5 },
        Color32::from_rgba_unmultiplied(sun_col.r(), sun_col.g(), sun_col.b(), 215),
    );

    // 3. Puffy Cream Storybook Clouds (Light) or Twinkling Fireflies (Dark)
    if is_dark {
        for i in 0..(if compact { 3 } else { 6 }) {
            let fx = rect.left() + w * (0.14 + (i as f32 * 0.17) % 0.78);
            let fy = rect.top() + h * (0.16 + ((i * 3) as f32 * 0.10) % 0.34) + (t * 1.2 + i as f32).sin() * 2.0;
            let a = (110.0 + 85.0 * (t * 2.0 + i as f32 * 1.3).sin().abs()) as u8;
            painter.circle_filled(Pos2::new(fx, fy), if compact { 1.3 } else { 1.9 }, Color32::from_rgba_unmultiplied(248, 236, 186, a));
        }
    } else {
        let cloud_col = Color32::from_rgba_unmultiplied(255, 253, 248, 232);
        let drift = ((t * 3.0) % (w + 48.0)) - 24.0;
        let cy = rect.top() + h * 0.22;
        let rb = if compact { 4.2 } else { 7.2 };
        painter.circle_filled(Pos2::new(rect.left() + drift, cy), rb, cloud_col);
        painter.circle_filled(Pos2::new(rect.left() + drift + rb * 1.15, cy - rb * 0.35), rb * 1.25, cloud_col);
        painter.circle_filled(Pos2::new(rect.left() + drift + rb * 2.3, cy), rb * 0.92, cloud_col);
    }

    // 4. Silky Mathematically-Convex Rolling Hills (smooth parabolic arches — zero polygon clip artifacts!)
    let mut far_arch = Vec::with_capacity(20);
    far_arch.push(Pos2::new(rect.left(), rect.bottom()));
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        // Convex dome peaking on the left-center (u = 0.28)
        let d = (u - 0.28) / 0.78;
        let lift = (1.0 - d * d).max(0.0) * h * 0.16;
        far_arch.push(Pos2::new(rect.left() + u * w, horizon_y + h * 0.04 - lift));
    }
    far_arch.push(Pos2::new(rect.right(), rect.bottom()));
    painter.add(Shape::convex_polygon(far_arch, hill_far, Stroke::NONE));

    let mut near_arch = Vec::with_capacity(20);
    near_arch.push(Pos2::new(rect.left(), rect.bottom()));
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        // Convex dome peaking on the right-center (u = 0.76)
        let d = (u - 0.76) / 0.80;
        let lift = (1.0 - d * d).max(0.0) * h * 0.14;
        near_arch.push(Pos2::new(rect.left() + u * w, horizon_y + h * 0.10 - lift));
    }
    near_arch.push(Pos2::new(rect.right(), rect.bottom()));
    painter.add(Shape::convex_polygon(near_arch, hill_near, Stroke::NONE));

    // 5. Cozy Meadow Foreground & Tiny Daisy Wildflowers
    let floor_rect = Rect::from_min_max(
        Pos2::new(rect.left(), horizon_y + h * 0.12),
        Pos2::new(rect.right(), rect.bottom()),
    );
    painter.rect_filled(floor_rect, CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 }, meadow_floor);

    if w >= 42.0 {
        let flower_positions = if compact {
            vec![(0.15_f32, 0.85_f32), (0.85, 0.81)]
        } else {
            vec![(0.12, 0.82), (0.28, 0.88), (0.76, 0.85), (0.89, 0.78)]
        };
        for (i, (fx, fy)) in flower_positions.into_iter().enumerate() {
            let fp = Pos2::new(rect.left() + w * fx, rect.top() + h * fy);
            let petal = if i % 2 == 0 {
                Color32::from_rgba_unmultiplied(255, 250, 238, if is_dark { 135 } else { 235 })
            } else {
                Color32::from_rgba_unmultiplied(248, 206, 204, if is_dark { 125 } else { 225 })
            };
            painter.circle_filled(fp, if compact { 2.0 } else { 2.8 }, petal);
            painter.circle_filled(fp, if compact { 0.9 } else { 1.3 }, Color32::from_rgb(244, 206, 108));
        }
    }
}

/// Subtle pure-Rust micro-scene decors inside the Sidebar Habitat card.
pub fn paint_habitat_decors(painter: &egui::Painter, rect: Rect, decors: &[HabitatDecor], time_secs: f64) {
    let t = time_secs as f32;
    for &d in decors {
        match d {
            HabitatDecor::WarmLamp => {
                let lx = rect.right() - 16.0;
                let ly = rect.top() + 14.0;
                painter.circle_filled(Pos2::new(lx, ly), 12.0, Color32::from_rgba_unmultiplied(244, 206, 132, 26));
                painter.circle_filled(Pos2::new(lx, ly), 3.0, Color32::from_rgba_unmultiplied(246, 212, 138, 165));
            }
            HabitatDecor::RainWindow => {
                for i in 0..5 {
                    let rx = rect.left() + 14.0 + i as f32 * 38.0;
                    let ry = rect.top() + ((t * 22.0 + i as f32 * 19.0) % (rect.height() - 10.0));
                    painter.line_segment(
                        [Pos2::new(rx, ry), Pos2::new(rx - 2.0, ry + 5.0)],
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(154, 186, 206, 72)),
                    );
                }
            }
            HabitatDecor::StarryWindow => {
                for i in 0..4 {
                    let sx = rect.left() + 26.0 + i as f32 * 44.0;
                    let sy = rect.top() + 10.0 + ((i * 7) % 16) as f32;
                    let alpha = (95.0 + 70.0 * (t * 2.0 + i as f32).sin()) as u8;
                    painter.circle_filled(Pos2::new(sx, sy), 1.3, Color32::from_rgba_unmultiplied(246, 222, 152, alpha));
                }
            }
            HabitatDecor::PottedPlant => {
                let px = rect.left() + 10.0;
                let py = rect.bottom() - 8.0;
                painter.rect_filled(Rect::from_center_size(Pos2::new(px, py), Vec2::new(8.0, 6.0)), CornerRadius::same(2), Color32::from_rgba_unmultiplied(204, 138, 102, 165));
                painter.circle_filled(Pos2::new(px, py - 5.0), 4.0, Color32::from_rgba_unmultiplied(136, 186, 134, 175));
            }
            HabitatDecor::SteamingCoffee => {
                let cx = rect.right() - 12.0;
                let cy = rect.bottom() - 8.0;
                painter.rect_filled(Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(7.0, 6.0)), CornerRadius::same(2), Color32::from_rgba_unmultiplied(226, 212, 194, 155));
                let drift = (t * 2.4).sin() * 1.5;
                painter.line_segment(
                    [Pos2::new(cx + drift, cy - 5.0), Pos2::new(cx - drift, cy - 11.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(230, 222, 210, 105)),
                );
            }
            HabitatDecor::MiniKeyboard => {
                let kr = Rect::from_min_size(Pos2::new(rect.left() + 56.0, rect.bottom() - 6.0), Vec2::new(26.0, 3.5));
                painter.rect_filled(kr, CornerRadius::same(1), Color32::from_rgba_unmultiplied(178, 168, 156, 95));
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
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, p.border))
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    paint_sunlit_meadow(ui.painter(), rect, p.is_dark, time_secs, true);
                    paint_species_creature(
                        ui.painter(),
                        rect.center(),
                        9.0,
                        &sp,
                        0.35,
                        CompanionAction::Idle,
                        time_secs,
                        0,
                        resp.hovered(),
                        false,
                        false,
                    );
                    ui.label(RichText::new("数码蛋伴侣").color(p.fg_muted).size(11.4))
                        .on_hover_text("10 系手工釉艺 · 240 种进化形态，陪你专注与休息");
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("领养").color(p.accent_fg).size(10.6),
                                )
                                .fill(p.accent_surface)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .on_hover_text("挑选你的专属典藏数码蛋")
                            .clicked()
                        {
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
                        16.5,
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
                    paint_pet_overlays(ui.painter(), rect.center(), 17.0, shown_acc, is_shiny, time_secs);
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

    paint_habitat_decors(ui.painter(), card_resp.response.rect, &st.equipped_decors, time_secs);

    evt
}
