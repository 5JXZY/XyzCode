//! Pure-Rust 60fps Procedural Pet VFX Engine (`egui::Painter`).
//!
//! Craft-first, restrained visual elegance (Gold / Seafoam-Teal / Pearl / Family-tinted) — zero harsh neon:
//! - Stage-Tiered Ambient Auras (Stage 0 warm cradle -> Stage 4 3D orbital star-ring -> Stage 6 dual gyro rings -> Stage 7 Golden Ascension Nebula)
//! - Action-Reactive Micro-VFX (Coding sparks, Guarding hexagonal Aegis barrier, Searching compass sweep, Celebrating star fountain, NeedsApproval pulse)
//! - Evolution & Hatching Ceremony Burst (rotating 12-ray sunburst, staggered shockwave rings, 16-particle phyllotaxis star-sparkle bloom)

use eframe::egui::{self, Color32, Pos2, Shape, Stroke};
use focusdeck_core::companion::{CompanionAction, EvolutionStage};
use std::f32::consts::{PI, TAU};

/// Helper: draws a crisp 4-point diamond star centered at `p`.
pub fn paint_four_point_star(painter: &egui::Painter, p: Pos2, r: f32, fill: Color32) {
    let inner = r * 0.30;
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
        EvolutionStage::Egg => "金缮微光裂纹 · 呼吸暖晕",
        EvolutionStage::Hatchling => "破壳星尘 · 轻抚爱心绽放",
        EvolutionStage::Rookie => "三点流光伴星 · 工具微特效",
        EvolutionStage::Champion => "双层生态光环 · 并发跟班阵",
        EvolutionStage::Ultimate => "3D 倾斜星轨环 · 能量珠流转",
        EvolutionStage::Mega => "双轴星环共振 · 拖尾粒子流",
        EvolutionStage::Ultra => "交错陀螺圣环 · 四芒星阵",
        EvolutionStage::Ascended => "飞升金色星云 · 十二道圣芒光晕",
    }
}

/// Layer 1 (Behind Creature): Stage-tiered ambient aura, orbital rings, and Evolution Ceremony Sunburst.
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
    let gold = Color32::from_rgb(242, 206, 122);
    let seafoam = Color32::from_rgb(45, 212, 191);

    // 1. Evolution / Hatching Ceremony Sunburst Rays + Expanding Shockwave Rings (behind pet!)
    if evolve_flash {
        // Soft warm golden backdrop bloom
        let bloom = 1.0 + 0.12 * (t * 6.0).sin();
        painter.circle_filled(
            center,
            radius * 1.48 * bloom,
            Color32::from_rgba_unmultiplied(248, 220, 140, 44),
        );
        // 12 Rotating Golden Sunburst Rays
        for i in 0..12 {
            let a = t * 0.9 + (i as f32 / 12.0) * TAU;
            let len = radius * (if i % 2 == 0 { 1.55 } else { 1.18 });
            let p_in = Pos2::new(center.x + a.cos() * radius * 0.36, center.y + a.sin() * radius * 0.36);
            let p_out = Pos2::new(center.x + a.cos() * len, center.y + a.sin() * len);
            let col = if i % 2 == 0 {
                Color32::from_rgba_unmultiplied(245, 212, 128, 125)
            } else {
                Color32::from_rgba_unmultiplied(94, 234, 212, 90)
            };
            painter.line_segment([p_in, p_out], Stroke::new((radius * 0.06).clamp(1.2, 2.6), col));
        }
        // Two staggered expanding shockwave rings
        for k in 0..2 {
            let ph = (t * 1.35 + k as f32 * 0.5) % 1.0;
            let rr = radius * (0.55 + ph * 1.15);
            let alpha = ((1.0 - ph) * 165.0) as u8;
            let ring_col = if k == 0 {
                Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), alpha)
            } else {
                Color32::from_rgba_unmultiplied(seafoam.r(), seafoam.g(), seafoam.b(), alpha)
            };
            painter.circle_stroke(center, rr, Stroke::new((2.2 * (1.0 - ph)).max(0.8), ring_col));
        }
    }

    // 2. Stage 3+ Layered Breathing Ambient Halo
    if idx >= 3 {
        let pulse = 1.0 + 0.05 * (t * 2.6).sin();
        let aura_col = if stage == EvolutionStage::Ascended {
            Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), 46)
        } else {
            Color32::from_rgba_unmultiplied(primary.r(), primary.g(), primary.b(), 30)
        };
        painter.circle_filled(center, radius * 1.18 * pulse, aura_col);
    }

    // 3. Stage 4+ (Ultimate / Mega / Ultra / Ascended): 3D Tilted Orbital Star-Ring!
    if idx >= 4 {
        let tilt: f32 = if idx >= 6 { -0.34 } else { -0.22 };
        let (st, ct) = tilt.sin_cos();
        let rx = radius * 1.18;
        let ry = radius * 0.34;
        let pts: Vec<Pos2> = (0..=28)
            .map(|i| {
                let a = (i as f32 / 28.0) * TAU;
                let lx = a.cos() * rx;
                let ly = a.sin() * ry;
                Pos2::new(center.x + lx * ct - ly * st, center.y + lx * st + ly * ct)
            })
            .collect();
        let ring_c = if stage == EvolutionStage::Ascended {
            Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), 155)
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 135)
        };
        painter.add(Shape::line(pts, Stroke::new((radius * 0.04).clamp(0.9, 1.8), ring_c)));
    }

    // 4. Stage 6+ (Ultra / Ascended): Second Cross-Tilted Gyro Ring!
    if idx >= 6 {
        let tilt2: f32 = 0.38;
        let (st, ct) = tilt2.sin_cos();
        let rx = radius * 1.24;
        let ry = radius * 0.38;
        let pts: Vec<Pos2> = (0..=28)
            .map(|i| {
                let a = (i as f32 / 28.0) * TAU;
                let lx = a.cos() * rx;
                let ly = a.sin() * ry;
                Pos2::new(center.x + lx * ct - ly * st, center.y + lx * st + ly * ct)
            })
            .collect();
        painter.add(Shape::line(
            pts,
            Stroke::new(
                (radius * 0.036).clamp(0.8, 1.6),
                Color32::from_rgba_unmultiplied(seafoam.r(), seafoam.g(), seafoam.b(), 120),
            ),
        ));
    }

    // 5. Stage 7 (Ascended): Celestial Golden Crown-Arc & Subtle Radiant Rays
    if stage == EvolutionStage::Ascended {
        for i in 0..8 {
            let a = t * 0.35 + (i as f32 / 8.0) * TAU;
            let p0 = Pos2::new(center.x + a.cos() * radius * 0.86, center.y + a.sin() * radius * 0.86);
            let p1 = Pos2::new(center.x + a.cos() * radius * 1.26, center.y + a.sin() * radius * 1.26);
            painter.line_segment(
                [p0, p1],
                Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), 88)),
            );
        }
    }
}

/// Layer 2 (Foreground Over Creature): Orbiting energy beads, Action Micro-VFX, Hearts & Evolution Star Burst.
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
    let gold = Color32::from_rgb(246, 214, 128);
    let seafoam = Color32::from_rgb(45, 212, 191);

    // 1. Stage 2+ Orbiting Luminous Beads / 4-Point Stars
    if idx >= 2 && radius >= 14.0 {
        let count = match idx {
            2..=3 => 2,
            4..=5 => 3,
            _ => 4,
        };
        for i in 0..count {
            let a = t * (1.35 + idx as f32 * 0.12) + (i as f32 / count as f32) * TAU;
            let sx = center.x + a.cos() * radius * 1.06;
            let sy = center.y + a.sin() * radius * 0.44 - radius * 0.10;
            let sr = (radius * 0.10).clamp(1.8, 4.4);
            let col = if i % 2 == 0 {
                Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), 205)
            } else {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 195)
            };
            if idx >= 5 {
                paint_four_point_star(painter, Pos2::new(sx, sy), sr * 1.35, col);
            } else {
                painter.circle_filled(Pos2::new(sx, sy), sr * 0.72, col);
            }
        }
    }

    // 2. Action-Reactive Micro-VFX (distinct physical feedback!)
    match action {
        CompanionAction::Coding | CompanionAction::RunningShell if radius >= 14.0 => {
            // Rising minimal seafoam-gold spark motes
            for i in 0..3 {
                let ph = (t * 1.9 + i as f32 * 0.33) % 1.0;
                let x = center.x + ((i as f32 - 1.0) * radius * 0.54) + (t * 4.0 + i as f32).sin() * 2.0;
                let y = center.y - radius * (0.25 + ph * 0.85);
                let a = ((1.0 - ph) * 200.0) as u8;
                paint_four_point_star(
                    painter,
                    Pos2::new(x, y),
                    (radius * 0.09).clamp(1.6, 3.6),
                    Color32::from_rgba_unmultiplied(seafoam.r(), seafoam.g(), seafoam.b(), a),
                );
            }
        }
        CompanionAction::Guarding => {
            // Crisp Hexagonal Seafoam Aegis Shield Barrier
            let pulse = 1.0 + 0.07 * (t * 4.8).sin();
            let hr = radius * 1.12 * pulse;
            let hex: Vec<Pos2> = (0..6)
                .map(|i| {
                    let a = (i as f32 / 6.0) * TAU - PI / 2.0;
                    Pos2::new(center.x + a.cos() * hr, center.y + a.sin() * hr)
                })
                .collect();
            painter.add(Shape::closed_line(
                hex,
                Stroke::new((radius * 0.055).clamp(1.1, 2.2), Color32::from_rgba_unmultiplied(13, 148, 136, 175)),
            ));
        }
        CompanionAction::Searching | CompanionAction::Exploring if radius >= 14.0 => {
            // Rotating golden scan-arc sweep
            let start = t * 3.8;
            let pts: Vec<Pos2> = (0..=8)
                .map(|k| {
                    let a = start + (k as f32 / 8.0) * 1.15;
                    Pos2::new(center.x + a.cos() * radius * 1.04, center.y + a.sin() * radius * 1.04)
                })
                .collect();
            painter.add(Shape::line(
                pts,
                Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), 175)),
            ));
        }
        CompanionAction::Celebrating => {
            // Joyful radial gold & mint star-confetti fountain
            for i in 0..6 {
                let ph = (t * 1.6 + i as f32 * 0.16) % 1.0;
                let a = -PI * 0.15 - (i as f32 / 5.0) * PI * 0.70;
                let dist = radius * (0.45 + ph * 0.95);
                let px = center.x + a.cos() * dist;
                let py = center.y + a.sin() * dist + ph * ph * radius * 0.25;
                let alpha = ((1.0 - ph) * 225.0) as u8;
                let col = if i % 2 == 0 {
                    Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), alpha)
                } else {
                    Color32::from_rgba_unmultiplied(seafoam.r(), seafoam.g(), seafoam.b(), alpha)
                };
                paint_four_point_star(painter, Pos2::new(px, py), (radius * 0.11).clamp(2.0, 4.2), col);
            }
        }
        CompanionAction::NeedsApproval => {
            let ph = (t * 1.3) % 1.0;
            let rr = radius * (0.85 + ph * 0.45);
            let alpha = ((1.0 - ph) * 155.0) as u8;
            painter.circle_stroke(
                center,
                rr,
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(249, 115, 22, alpha)),
            );
        }
        _ => {}
    }

    // 3. Multi-Heart Warm Floating Bloom on Petting!
    if show_heart {
        for i in 0..2 {
            let ph = (t * 1.8 + i as f32 * 0.45) % 1.0;
            let hx = center.x + (if i == 0 { 0.48 } else { -0.44 }) * radius;
            let hy = center.y - radius * (0.55 + ph * 0.48);
            let a = ((1.0 - ph * 0.7) * 225.0) as u8;
            let hc = Color32::from_rgba_unmultiplied(244, 114, 134, a);
            let hr = (radius * 0.11).clamp(2.2, 4.4);
            painter.circle_filled(Pos2::new(hx - hr * 0.45, hy), hr * 0.68, hc);
            painter.circle_filled(Pos2::new(hx + hr * 0.45, hy), hr * 0.68, hc);
            painter.add(Shape::convex_polygon(
                vec![
                    Pos2::new(hx - hr * 1.05, hy + hr * 0.2),
                    Pos2::new(hx + hr * 1.05, hy + hr * 0.2),
                    Pos2::new(hx, hy + hr * 1.35),
                ],
                hc,
                Stroke::NONE,
            ));
        }
    }

    // 4. Evolution Ceremony Spiral Phyllotaxis Star-Sparkle Burst!
    if evolve_flash {
        const GOLDEN_ANGLE: f32 = 2.399_963_2;
        for i in 0..14 {
            let ph = (t * 1.45 + (i as f32) * 0.07) % 1.0;
            let ang = (i as f32) * GOLDEN_ANGLE + t * 1.2;
            let dist = radius * (0.35 + ph * 1.15);
            let px = center.x + ang.cos() * dist;
            let py = center.y + ang.sin() * dist;
            let a = ((1.0 - ph) * 235.0) as u8;
            let col = if i % 3 == 0 {
                Color32::from_rgba_unmultiplied(255, 250, 224, a)
            } else if i % 3 == 1 {
                Color32::from_rgba_unmultiplied(gold.r(), gold.g(), gold.b(), a)
            } else {
                Color32::from_rgba_unmultiplied(seafoam.r(), seafoam.g(), seafoam.b(), a)
            };
            paint_four_point_star(
                painter,
                Pos2::new(px, py),
                ((radius * 0.15) * (1.0 - ph * 0.5)).clamp(2.0, 5.5),
                col,
            );
        }
    }
}
