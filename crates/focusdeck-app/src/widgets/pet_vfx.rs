//! Pure-Rust 60fps Storybook Pet VFX Engine (`egui::Painter`).
//!
//! Soft picture-book restraint (Butter Gold / Sage Mint / Peach Rose / Warm Cream) — zero sci-fi HUD clutter:
//! - Calm everyday presence: gentle soft halo & tiny twinkling storybook stars (never obscures the pet!)
//! - Expressive Action Micro-VFX: cozy rising spark-motes, warm sage protection aura, gentle star-petals
//! - Genuine Evolution / Hatching Ceremony (`evolve_flash`): celebratory warm golden sunburst & spiral sparkles

use eframe::egui::{self, Color32, Pos2, Shape, Stroke};
use focusdeck_core::companion::{CompanionAction, EvolutionStage};
use std::f32::consts::{PI, TAU};

/// Helper: draws a crisp 4-point storybook sparkle star centered at `p`.
pub fn paint_four_point_star(painter: &egui::Painter, p: Pos2, r: f32, fill: Color32) {
    let inner = r * 0.34;
    let pts = vec![
        Pos2::new(p.x, p.y - r),
        Pos2::new(p.x + inner, p.y - inner),
        Pos2::new(p.x + r, p.y),
        Pos2::new(p.x + inner, p.y + inner),
        Pos2::new(p.x, p.y + r),
        Pos2::new(p.x - inner, p.y + inner),
        Pos2::new(p.x - r, p.y),
        Pos2::new(p.x - inner, p.y - inner),
    ];
    painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

/// Returns a concise Chinese description of the VFX tier unlocked at each evolution stage.
pub fn stage_vfx_label(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => "金缮微光裂纹 · 暖巢呼吸晕",
        EvolutionStage::Hatchling => "破壳星尘 · 轻抚爱心绽放",
        EvolutionStage::Rookie => "柔光伴星 · 互动微星点",
        EvolutionStage::Champion => "柔和生态暖晕 · 并发跟班阵",
        EvolutionStage::Ultimate => "绘本星带环 · 珠光浮尘",
        EvolutionStage::Mega => "双点流萤星轨 · 温润光晕",
        EvolutionStage::Ultra => "典藏星环光圈 · 四芒微星",
        EvolutionStage::Ascended => "飞升柔金光环 · 暖光星花",
    }
}

/// Layer 1 (Behind Creature): Soft storybook halo & genuine Evolution Ceremony Sunburst.
#[allow(clippy::too_many_arguments)]
pub fn paint_pet_back_vfx(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    stage: EvolutionStage,
    primary: Color32,
    accent: Color32,
    time_secs: f64,
    evolve_flash: bool,
) {
    let t = time_secs as f32;
    let idx = stage.index();
    let butter_gold = Color32::from_rgb(248, 220, 146);
    let sage_mint = Color32::from_rgb(142, 206, 174);

    // 1. Genuine Evolution / Hatching Ceremony Burst ONLY!
    if evolve_flash {
        let bloom = 1.0 + 0.09 * (t * 5.0).sin();
        painter.circle_filled(
            center,
            radius * 1.40 * bloom,
            Color32::from_rgba_unmultiplied(252, 232, 168, 52),
        );
        for i in 0..10 {
            let a = t * 0.75 + (i as f32 / 10.0) * TAU;
            let len = radius * (if i % 2 == 0 { 1.42 } else { 1.12 });
            let p_in = Pos2::new(center.x + a.cos() * radius * 0.45, center.y + a.sin() * radius * 0.45);
            let p_out = Pos2::new(center.x + a.cos() * len, center.y + a.sin() * len);
            let col = if i % 2 == 0 {
                Color32::from_rgba_unmultiplied(248, 218, 138, 130)
            } else {
                Color32::from_rgba_unmultiplied(156, 214, 184, 100)
            };
            painter.line_segment([p_in, p_out], Stroke::new((radius * 0.055).clamp(1.2, 2.2), col));
        }
        let ph = (t * 1.2) % 1.0;
        let rr = radius * (0.62 + ph * 0.95);
        let alpha = ((1.0 - ph) * 140.0) as u8;
        painter.circle_stroke(
            center,
            rr,
            Stroke::new(
                (2.0 * (1.0 - ph)).max(0.8),
                Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), alpha),
            ),
        );
    }

    // 2. Stage 3+ Soft Watercolor Warm Back-Glow (gentle, never obscures silhouette)
    if idx >= 3 {
        let pulse = 1.0 + 0.04 * (t * 2.1).sin();
        let aura_col = if stage == EvolutionStage::Ascended {
            Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), 38)
        } else {
            Color32::from_rgba_unmultiplied(primary.r(), primary.g(), primary.b(), 24)
        };
        painter.circle_filled(center, radius * 1.12 * pulse, aura_col);
    }

    // 3. Stage 5+ Delicate Pastel Ribbon Arc (replaces harsh sci-fi dual gyro HUD rings)
    if idx >= 5 {
        let tilt: f32 = -0.20;
        let (st, ct) = tilt.sin_cos();
        let rx = radius * 1.14;
        let ry = radius * 0.28;
        let pts: Vec<Pos2> = (0..=24)
            .map(|i| {
                let a = (i as f32 / 24.0) * TAU;
                let lx = a.cos() * rx;
                let ly = a.sin() * ry;
                Pos2::new(center.x + lx * ct - ly * st, center.y + lx * st + ly * ct)
            })
            .collect();
        let ring_c = if stage == EvolutionStage::Ascended {
            Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), 120)
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 95)
        };
        painter.add(Shape::line(pts, Stroke::new((radius * 0.035).clamp(0.8, 1.4), ring_c)));
    }

    // 4. Stage 7 Ascended subtle warm dawn pearl halo
    if stage == EvolutionStage::Ascended {
        painter.circle_stroke(
            center,
            radius * 1.24,
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(sage_mint.r(), sage_mint.g(), sage_mint.b(), 72),
            ),
        );
    }
}

/// Layer 2 (Foreground Over Creature): Gentle storybook twinkles, warm hearts & genuine Evolution Burst.
#[allow(clippy::too_many_arguments)]
pub fn paint_pet_front_vfx(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    stage: EvolutionStage,
    action: CompanionAction,
    accent: Color32,
    time_secs: f64,
    show_heart: bool,
    evolve_flash: bool,
) {
    let t = time_secs as f32;
    let idx = stage.index();
    let butter_gold = Color32::from_rgb(248, 218, 134);
    let sage_mint = Color32::from_rgb(138, 204, 168);

    // 1. Stage 3+ Delicate Floating Storybook Sparkles (2-3 gentle twinkles)
    if idx >= 3 && radius >= 15.0 {
        let count = if idx >= 6 { 3 } else { 2 };
        for i in 0..count {
            let a = t * 0.95 + (i as f32 / count as f32) * TAU;
            let sx = center.x + a.cos() * radius * 0.98;
            let sy = center.y + a.sin() * radius * 0.42 - radius * 0.14;
            let twinkle = 0.65 + 0.35 * (t * 2.8 + i as f32 * 1.7).sin();
            let sr = (radius * 0.095 * twinkle).clamp(1.6, 3.8);
            let col = if i % 2 == 0 {
                Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), 195)
            } else {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 175)
            };
            paint_four_point_star(painter, Pos2::new(sx, sy), sr * 1.25, col);
        }
    }

    // 2. Calm Storybook Action Micro-VFX
    match action {
        CompanionAction::Coding | CompanionAction::RunningShell if radius >= 14.0 => {
            for i in 0..2 {
                let ph = (t * 1.6 + i as f32 * 0.5) % 1.0;
                let x = center.x + (if i == 0 { -0.45 } else { 0.45 }) * radius + (t * 3.0 + i as f32).sin() * 2.0;
                let y = center.y - radius * (0.30 + ph * 0.72);
                let a = ((1.0 - ph) * 190.0) as u8;
                paint_four_point_star(
                    painter,
                    Pos2::new(x, y),
                    (radius * 0.09).clamp(1.6, 3.4),
                    Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), a),
                );
            }
        }
        CompanionAction::Guarding => {
            // Soft double-circle botanical sage protection halo (no harsh cyber hex grid)
            let pulse = 1.0 + 0.04 * (t * 3.8).sin();
            painter.circle_stroke(
                center,
                radius * 1.06 * pulse,
                Stroke::new(
                    (radius * 0.05).clamp(1.1, 2.0),
                    Color32::from_rgba_unmultiplied(sage_mint.r(), sage_mint.g(), sage_mint.b(), 185),
                ),
            );
        }
        CompanionAction::Searching | CompanionAction::Exploring if radius >= 14.0 => {
            // Cute twinkling curiosity star beside ear
            let twinkle = 0.7 + 0.3 * (t * 5.0).sin();
            paint_four_point_star(
                painter,
                Pos2::new(center.x + radius * 0.68, center.y - radius * 0.64),
                (radius * 0.14 * twinkle).clamp(2.2, 4.8),
                Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), 220),
            );
        }
        CompanionAction::Celebrating => {
            // Cheerful pastel petal & gold star confetti
            for i in 0..5 {
                let ph = (t * 1.45 + i as f32 * 0.19) % 1.0;
                let a = -PI * 0.18 - (i as f32 / 4.0) * PI * 0.64;
                let dist = radius * (0.48 + ph * 0.85);
                let px = center.x + a.cos() * dist;
                let py = center.y + a.sin() * dist + ph * ph * radius * 0.22;
                let alpha = ((1.0 - ph) * 215.0) as u8;
                let col = match i % 3 {
                    0 => Color32::from_rgba_unmultiplied(248, 214, 126, alpha),
                    1 => Color32::from_rgba_unmultiplied(246, 166, 174, alpha),
                    _ => Color32::from_rgba_unmultiplied(154, 212, 176, alpha),
                };
                paint_four_point_star(painter, Pos2::new(px, py), (radius * 0.11).clamp(1.8, 4.0), col);
            }
        }
        CompanionAction::NeedsApproval => {
            let ph = (t * 1.2) % 1.0;
            let rr = radius * (0.86 + ph * 0.38);
            let alpha = ((1.0 - ph) * 135.0) as u8;
            painter.circle_stroke(
                center,
                rr,
                Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(245, 146, 98, alpha)),
            );
        }
        _ => {}
    }

    // 3. Cozy Floating Peach-Pink Hearts on Petting / Command Reactions!
    if show_heart {
        for i in 0..2 {
            let ph = (t * 1.5 + i as f32 * 0.48) % 1.0;
            let hx = center.x + (if i == 0 { 0.50 } else { -0.46 }) * radius;
            let hy = center.y - radius * (0.58 + ph * 0.44);
            let a = ((1.0 - ph * 0.65) * 235.0) as u8;
            let hc = Color32::from_rgba_unmultiplied(244, 134, 146, a);
            let hr = (radius * 0.12).clamp(2.4, 4.8);
            painter.circle_filled(Pos2::new(hx - hr * 0.44, hy), hr * 0.66, hc);
            painter.circle_filled(Pos2::new(hx + hr * 0.44, hy), hr * 0.66, hc);
            painter.add(Shape::convex_polygon(
                vec![
                    Pos2::new(hx - hr * 1.02, hy + hr * 0.18),
                    Pos2::new(hx + hr * 1.02, hy + hr * 0.18),
                    Pos2::new(hx, hy + hr * 1.32),
                ],
                hc,
                Stroke::NONE,
            ));
            // Subtle glossy speck on heart
            if hr >= 3.2 {
                painter.circle_filled(
                    Pos2::new(hx - hr * 0.45, hy - hr * 0.22),
                    hr * 0.22,
                    Color32::from_rgba_unmultiplied(255, 255, 255, a / 2),
                );
            }
        }
    }

    // 4. Genuine Evolution Ceremony Spiral Star-Sparkle Bloom
    if evolve_flash {
        const GOLDEN_ANGLE: f32 = 2.399_963_2;
        for i in 0..12 {
            let ph = (t * 1.35 + (i as f32) * 0.08) % 1.0;
            let ang = (i as f32) * GOLDEN_ANGLE + t * 1.1;
            let dist = radius * (0.38 + ph * 1.08);
            let px = center.x + ang.cos() * dist;
            let py = center.y + ang.sin() * dist;
            let a = ((1.0 - ph) * 230.0) as u8;
            let col = if i % 3 == 0 {
                Color32::from_rgba_unmultiplied(255, 250, 224, a)
            } else if i % 3 == 1 {
                Color32::from_rgba_unmultiplied(butter_gold.r(), butter_gold.g(), butter_gold.b(), a)
            } else {
                Color32::from_rgba_unmultiplied(sage_mint.r(), sage_mint.g(), sage_mint.b(), a)
            };
            paint_four_point_star(
                painter,
                Pos2::new(px, py),
                ((radius * 0.14) * (1.0 - ph * 0.45)).clamp(2.0, 5.2),
                col,
            );
        }
    }
}
