//! Museum-Grade Procedural 60fps Collectible Digital Egg Renderer (10 Artisanal NZ-Inspired Finishes).
//!
//! Replaces flat two-circle silhouettes with a mathematically tapered 36-vertex sculpted ovoid mesh,
//! layered ceramic/mineral 3D shading, 10 distinct collectible shell crafts, Kintsugi golden hatching cracks,
//! and living heartbeat anticipation as XP approaches 100%.

use eframe::egui::{self, Color32, Pos2, Shape, Stroke};
use focusdeck_core::companion::CompanionAction;
use focusdeck_core::pet_dex::PetFamily;
use std::f32::consts::{PI, TAU};

/// Artisanal ceramic/mineral finish badge for each of the 10 collectible bloodlines.
pub fn egg_craft_badge(family: PetFamily) -> &'static str {
    match family {
        PetFamily::Ember => "曜金熔纹瓷",
        PetFamily::Frost => "冰川霜青瓷",
        PetFamily::Verdant => "银蕨苔釉陶",
        PetFamily::Astral => "星轨曜石瓷",
        PetFamily::Iron => "金缮玄铁瓷",
        PetFamily::Volt => "雷丝琉璃瓷",
        PetFamily::Tide => "海沫青瓷鳞",
        PetFamily::Terra => "磐岩琥珀陶",
        PetFamily::Shade => "月影墨玉瓷",
        PetFamily::Dawn => "晨曦象牙瓷",
    }
}

/// Evocative one-line collectible narrative shown in the adoption gallery & nest.
pub fn egg_narrative_whisper(family: PetFamily) -> &'static str {
    match family {
        PetFamily::Ember => "墨黑哑光瓷壳下封存着一缕熔金余温，每次构建通过都会让金纹更亮一分。",
        PetFamily::Frost => "南阿尔卑斯冰川凝就的霜青瓷釉，安静折射理性寒光，守护你的零回归防线。",
        PetFamily::Verdant => "新西兰原生银蕨轻拥的莫兰迪苔釉陶蛋，挂着晨露，随每一次整理与重构缓慢舒展。",
        PetFamily::Astral => "蒂卡波暗夜星穹烧制的深蓝珠釉，细金星环绕壳流转，最懂探索与洞察。",
        PetFamily::Iron => "冷峻拉丝玄铁陶配传统金缮裂纹，越是经受高危拦截与测试锁打磨越显锋芒。",
        PetFamily::Volt => "深海风暴青琉璃内藏香槟金电丝，后台多 Worker 并行全速推进时会微微共振。",
        PetFamily::Tide => "如海沫般清透的宋代青瓷质感，层叠水波暗纹，陪你把复杂需求写得行云流水。",
        PetFamily::Terra => "温润高地石灰岩陶胎镶嵌天然蜜色琥珀，沉稳厚重，见证长周期项目的扎实沉淀。",
        PetFamily::Shade => "丝绒墨玉哑光釉面嵌着一钩银白弯月，专精捕捉深夜边界 Bug 与隐蔽隐患。",
        PetFamily::Dawn => "如骨瓷般通透的象牙香槟蛋壳，一道破晓金弧横贯其间，代表新阶段的完美启程。",
    }
}

/// Returns `(outer_shade, mid_ceramic, inner_light, ornament_gold, crack_glow)` for each luxury egg.
pub fn egg_luxury_palette(family: PetFamily) -> (Color32, Color32, Color32, Color32, Color32) {
    match family {
        PetFamily::Ember => (
            Color32::from_rgb(48, 42, 40),
            Color32::from_rgb(74, 62, 58),
            Color32::from_rgb(104, 86, 78),
            Color32::from_rgb(232, 184, 102),
            Color32::from_rgb(252, 224, 152),
        ),
        PetFamily::Frost => (
            Color32::from_rgb(156, 188, 198),
            Color32::from_rgb(206, 228, 235),
            Color32::from_rgb(240, 249, 252),
            Color32::from_rgb(112, 162, 182),
            Color32::from_rgb(220, 246, 255),
        ),
        PetFamily::Verdant => (
            Color32::from_rgb(122, 148, 128),
            Color32::from_rgb(174, 196, 178),
            Color32::from_rgb(224, 236, 224),
            Color32::from_rgb(74, 104, 82),
            Color32::from_rgb(242, 224, 156),
        ),
        PetFamily::Astral => (
            Color32::from_rgb(44, 54, 78),
            Color32::from_rgb(68, 82, 114),
            Color32::from_rgb(106, 122, 158),
            Color32::from_rgb(230, 198, 126),
            Color32::from_rgb(250, 234, 182),
        ),
        PetFamily::Iron => (
            Color32::from_rgb(78, 88, 96),
            Color32::from_rgb(116, 128, 138),
            Color32::from_rgb(164, 176, 186),
            Color32::from_rgb(218, 182, 106),
            Color32::from_rgb(250, 228, 168),
        ),
        PetFamily::Volt => (
            Color32::from_rgb(38, 66, 74),
            Color32::from_rgb(58, 96, 104),
            Color32::from_rgb(96, 140, 148),
            Color32::from_rgb(242, 206, 118),
            Color32::from_rgb(255, 242, 188),
        ),
        PetFamily::Tide => (
            Color32::from_rgb(112, 162, 158),
            Color32::from_rgb(168, 210, 204),
            Color32::from_rgb(224, 244, 240),
            Color32::from_rgb(68, 124, 122),
            Color32::from_rgb(236, 250, 226),
        ),
        PetFamily::Terra => (
            Color32::from_rgb(154, 134, 114),
            Color32::from_rgb(198, 180, 160),
            Color32::from_rgb(234, 224, 210),
            Color32::from_rgb(206, 144, 68),
            Color32::from_rgb(250, 222, 158),
        ),
        PetFamily::Shade => (
            Color32::from_rgb(38, 52, 48),
            Color32::from_rgb(58, 76, 72),
            Color32::from_rgb(92, 114, 108),
            Color32::from_rgb(218, 228, 224),
            Color32::from_rgb(242, 240, 214),
        ),
        PetFamily::Dawn => (
            Color32::from_rgb(208, 198, 182),
            Color32::from_rgb(238, 232, 220),
            Color32::from_rgb(252, 250, 244),
            Color32::from_rgb(212, 166, 86),
            Color32::from_rgb(255, 240, 186),
        ),
    }
}

/// Computes a smooth 32-vertex anatomically tapered ovoid egg polygon rotated by `tilt_rad`.
fn egg_ovoid_points(center: Pos2, rx: f32, ry: f32, tilt_rad: f32) -> Vec<Pos2> {
    let steps = 32;
    let (sin_t, cos_t) = tilt_rad.sin_cos();
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * TAU;
        // Classic natural egg curve: narrower crown (y < 0), fuller base (y > 0)
        let cy = a.cos(); // -1 at top? let's make -sin top: use standard parametric
        let sy = a.sin();
        let raw_y = -cy; // -1 at top (a=0), +1 at bottom (a=PI)
        let taper = 1.0 + 0.17 * raw_y - 0.04 * raw_y * raw_y;
        let lx = sy * rx * taper;
        let ly = raw_y * ry;
        let gx = lx * cos_t - ly * sin_t;
        let gy = lx * sin_t + ly * cos_t;
        pts.push(Pos2::new(center.x + gx, center.y + gy));
    }
    pts
}

fn rot_pt(center: Pos2, dx: f32, dy: f32, tilt_rad: f32) -> Pos2 {
    let (s, c) = tilt_rad.sin_cos();
    Pos2::new(center.x + dx * c - dy * s, center.y + dx * s + dy * c)
}

/// Renders a luxury, high-craft collectible Stage 0 Digital Egg at 60fps.
#[allow(clippy::too_many_arguments)]
pub fn paint_luxury_collectible_egg(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    family: PetFamily,
    stage_progress: f32,
    action: CompanionAction,
    time_secs: f64,
    hovered: bool,
    show_heart: bool,
    evolve_flash: bool,
) {
    let t = time_secs as f32;
    let (shade, mid, light, ornament, crack_glow) = egg_luxury_palette(family);

    // Living anticipation tilt: calm breathing normally, playful heartbeat wobble when near hatching or hovered!
    let tilt = if evolve_flash || action == CompanionAction::Celebrating {
        (t * 7.5).sin() * 0.13
    } else if stage_progress >= 0.78 {
        let phase = t % 2.4;
        if phase < 0.55 {
            (phase / 0.55 * PI * 3.0).sin() * 0.11
        } else {
            (t * 1.8).sin() * 0.025
        }
    } else if hovered {
        (t * 4.5).sin() * 0.08
    } else {
        (t * 1.6).sin() * 0.025
    };

    let rx = radius * 0.64;
    let ry = radius * 0.84;
    let c = Pos2::new(center.x, center.y + (t * 1.8).sin() * radius * 0.02);

    // 1. Soft Ambient Aura Behind Egg (intensifies smoothly as hatching nears!)
    let aura_alpha = if evolve_flash {
        86
    } else if stage_progress >= 0.75 {
        (36.0 + 22.0 * (t * 3.2).sin().abs()) as u8
    } else if hovered {
        38
    } else {
        22
    };
    painter.circle_filled(
        c,
        radius * 1.05,
        Color32::from_rgba_unmultiplied(crack_glow.r(), crack_glow.g(), crack_glow.b(), aura_alpha),
    );

    // 2. Grounded Ambient Contact Shadow + Cozy Woven Storybook Nest cradling the egg base!
    let sh_y = center.y + ry * 0.94;
    let sh_pts: Vec<Pos2> = (0..18)
        .map(|i| {
            let a = (i as f32 / 18.0) * TAU;
            Pos2::new(center.x + a.cos() * rx * 1.12, sh_y + a.sin() * radius * 0.22)
        })
        .collect();
    painter.add(Shape::convex_polygon(
        sh_pts,
        Color32::from_rgba_unmultiplied(64, 50, 38, 48),
        Stroke::NONE,
    ));

    // Back rim of warm woven straw/twigs nest behind egg bottom
    let nest_y = center.y + ry * 0.72;
    let nest_back: Vec<Pos2> = (0..18)
        .map(|i| {
            let a = (i as f32 / 18.0) * TAU;
            Pos2::new(center.x + a.cos() * rx * 1.06, nest_y + a.sin() * radius * 0.25)
        })
        .collect();
    painter.add(Shape::convex_polygon(
        nest_back,
        Color32::from_rgb(176, 144, 106),
        Stroke::new((radius * 0.045).clamp(0.9, 1.5), Color32::from_rgb(76, 57, 46)),
    ));

    // 3. Sculpted 3-Layer Ceramic Volume (Outer Shade -> Mid Glaze -> Upper-Left Studio Core + Warm Ink Rim)
    let outer_pts = egg_ovoid_points(c, rx, ry, tilt);
    painter.add(Shape::convex_polygon(
        outer_pts.clone(),
        shade,
        Stroke::new((radius * 0.052).clamp(1.0, 1.9), Color32::from_rgb(66, 49, 43)),
    ));

    let mid_c = rot_pt(c, -rx * 0.06, -ry * 0.05, tilt);
    painter.add(Shape::convex_polygon(
        egg_ovoid_points(mid_c, rx * 0.89, ry * 0.90, tilt),
        mid,
        Stroke::NONE,
    ));

    let light_c = rot_pt(c, -rx * 0.15, -ry * 0.16, tilt);
    painter.add(Shape::convex_polygon(
        egg_ovoid_points(light_c, rx * 0.62, ry * 0.66, tilt),
        Color32::from_rgba_unmultiplied(light.r(), light.g(), light.b(), 210),
        Stroke::NONE,
    ));

    // 4. Artisanal Family-Specific Shell Ornament (10 distinct luxury finishes!)
    let sw = (radius * 0.055).clamp(1.0, 2.2);
    match family {
        PetFamily::Ember => {
            // Molten-gold Kintsugi veins radiating gently on dark obsidian porcelain
            let p0 = rot_pt(c, -rx * 0.42, ry * 0.36, tilt);
            let p1 = rot_pt(c, -rx * 0.10, ry * 0.16, tilt);
            let p2 = rot_pt(c, rx * 0.18, ry * 0.30, tilt);
            let p3 = rot_pt(c, rx * 0.46, ry * 0.14, tilt);
            painter.add(Shape::line(vec![p0, p1, p2, p3], Stroke::new(sw, ornament)));
            painter.circle_filled(rot_pt(c, 0.0, ry * 0.18, tilt), radius * 0.11, Color32::from_rgba_unmultiplied(245, 198, 108, 120));
        }
        PetFamily::Frost => {
            // Translucent faceted ice-crystal diamond inlay
            let d = vec![
                rot_pt(c, 0.0, -ry * 0.04, tilt),
                rot_pt(c, rx * 0.24, ry * 0.18, tilt),
                rot_pt(c, 0.0, ry * 0.40, tilt),
                rot_pt(c, -rx * 0.24, ry * 0.18, tilt),
            ];
            painter.add(Shape::convex_polygon(
                d,
                Color32::from_rgba_unmultiplied(255, 255, 255, 130),
                Stroke::new(sw * 0.75, ornament),
            ));
        }
        PetFamily::Verdant => {
            // NZ Silver-Fern botanical embrace arcs + morning dewdrop
            let arc_l = vec![
                rot_pt(c, -rx * 0.72, ry * 0.44, tilt),
                rot_pt(c, -rx * 0.42, ry * 0.64, tilt),
                rot_pt(c, 0.0, ry * 0.72, tilt),
            ];
            let arc_r = vec![
                rot_pt(c, rx * 0.72, ry * 0.44, tilt),
                rot_pt(c, rx * 0.42, ry * 0.64, tilt),
                rot_pt(c, 0.0, ry * 0.72, tilt),
            ];
            painter.add(Shape::line(arc_l, Stroke::new(sw * 1.15, ornament)));
            painter.add(Shape::line(arc_r, Stroke::new(sw * 1.15, ornament)));
            painter.circle_filled(rot_pt(c, rx * 0.26, ry * 0.24, tilt), (radius * 0.08).max(1.8), Color32::from_rgba_unmultiplied(255, 255, 255, 185));
        }
        PetFamily::Astral => {
            // Tilted celestial orbit ring + golden constellation stars
            let ring_pts: Vec<Pos2> = (0..20)
                .map(|i| {
                    let a = (i as f32 / 20.0) * TAU;
                    rot_pt(c, a.cos() * rx * 1.08, a.sin() * ry * 0.26 + ry * 0.12, tilt - 0.22)
                })
                .collect();
            painter.add(Shape::closed_line(
                ring_pts,
                Stroke::new((sw * 0.72).max(0.9), Color32::from_rgba_unmultiplied(ornament.r(), ornament.g(), ornament.b(), 175)),
            ));
            for (sx, sy) in [(-0.24_f32, 0.24_f32), (0.28, -0.18), (0.14, 0.42)] {
                painter.circle_filled(rot_pt(c, rx * sx, ry * sy, tilt), (radius * 0.055).max(1.3), ornament);
            }
        }
        PetFamily::Iron => {
            // Architectural gold Kintsugi double collar band
            let p_l = rot_pt(c, -rx * 0.86, ry * 0.24, tilt);
            let p_m = rot_pt(c, 0.0, ry * 0.36, tilt);
            let p_r = rot_pt(c, rx * 0.86, ry * 0.24, tilt);
            painter.add(Shape::line(vec![p_l, p_m, p_r], Stroke::new(sw, ornament)));
            let gem = vec![
                rot_pt(c, 0.0, ry * 0.22, tilt),
                rot_pt(c, rx * 0.14, ry * 0.36, tilt),
                rot_pt(c, 0.0, ry * 0.50, tilt),
                rot_pt(c, -rx * 0.14, ry * 0.36, tilt),
            ];
            painter.add(Shape::convex_polygon(gem, ornament, Stroke::NONE));
        }
        PetFamily::Volt => {
            // Champagne-gold lightning filigree
            let bolt = vec![
                rot_pt(c, rx * 0.14, ry * 0.02, tilt),
                rot_pt(c, -rx * 0.14, ry * 0.24, tilt),
                rot_pt(c, rx * 0.10, ry * 0.28, tilt),
                rot_pt(c, -rx * 0.12, ry * 0.54, tilt),
            ];
            painter.add(Shape::line(bolt, Stroke::new(sw, ornament)));
        }
        PetFamily::Tide => {
            // Celadon porcelain layered wave scallops
            for row in [0.16_f32, 0.38] {
                let wpts: Vec<Pos2> = (-3..=3)
                    .map(|k| {
                        let fx = k as f32 * 0.25;
                        let fy = row + if k % 2 == 0 { -0.05 } else { 0.06 };
                        rot_pt(c, rx * fx, ry * fy, tilt)
                    })
                    .collect();
                painter.add(Shape::line(
                    wpts,
                    Stroke::new((sw * 0.85).max(1.0), Color32::from_rgba_unmultiplied(ornament.r(), ornament.g(), ornament.b(), 155)),
                ));
            }
        }
        PetFamily::Terra => {
            // Carved stoneware strata + embedded amber medallion
            painter.line_segment(
                [rot_pt(c, -rx * 0.84, ry * 0.28, tilt), rot_pt(c, rx * 0.84, ry * 0.28, tilt)],
                Stroke::new(sw * 0.8, Color32::from_rgba_unmultiplied(120, 96, 74, 130)),
            );
            painter.circle_filled(rot_pt(c, 0.0, ry * 0.28, tilt), (radius * 0.13).max(2.6), ornament);
            painter.circle_filled(rot_pt(c, -radius * 0.03, ry * 0.24, tilt), (radius * 0.045).max(1.1), Color32::from_rgba_unmultiplied(255, 246, 214, 190));
        }
        PetFamily::Shade => {
            // Silver crescent moon inlay on velvet charcoal-jade
            let mc = rot_pt(c, rx * 0.04, ry * 0.24, tilt);
            painter.circle_filled(mc, (radius * 0.15).max(3.0), ornament);
            painter.circle_filled(rot_pt(c, rx * 0.14, ry * 0.20, tilt), (radius * 0.13).max(2.5), mid);
        }
        PetFamily::Dawn => {
            // Rising golden dawn horizon arc on bone porcelain
            let arc: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = PI + (i as f32 / 12.0) * PI;
                    rot_pt(c, a.cos() * rx * 0.46, ry * 0.36 + a.sin() * ry * 0.22, tilt)
                })
                .collect();
            painter.add(Shape::line(arc, Stroke::new(sw, ornament)));
            painter.circle_filled(rot_pt(c, 0.0, ry * 0.20, tilt), (radius * 0.08).max(1.8), Color32::from_rgba_unmultiplied(238, 194, 108, 195));
        }
    }

    // 5. Studio Specular Highlight (silky top-left ceramic sheen)
    let spec_c = rot_pt(c, -rx * 0.32, -ry * 0.34, tilt);
    let spec_pts = egg_ovoid_points(spec_c, rx * 0.18, ry * 0.24, tilt + 0.32);
    painter.add(Shape::convex_polygon(
        spec_pts,
        Color32::from_rgba_unmultiplied(255, 255, 255, 138),
        Stroke::NONE,
    ));

    // 6. Living Kintsugi Hatching Crack (signature #02 glowing golden rift!)
    // Always shows at least a whisper preview crack above 0.12 progress, deepening into a radiant split!
    if stage_progress >= 0.12 || hovered {
        let strength = stage_progress.max(if hovered { 0.35 } else { 0.0 });
        let crack_pts = if strength >= 0.50 {
            vec![
                rot_pt(c, -rx * 0.72, -ry * 0.06, tilt),
                rot_pt(c, -rx * 0.34, ry * 0.08, tilt),
                rot_pt(c, 0.0, -ry * 0.14, tilt),
                rot_pt(c, rx * 0.36, ry * 0.08, tilt),
                rot_pt(c, rx * 0.72, -ry * 0.06, tilt),
            ]
        } else {
            vec![
                rot_pt(c, -rx * 0.34, ry * 0.02, tilt),
                rot_pt(c, 0.0, -ry * 0.14, tilt),
                rot_pt(c, rx * 0.34, ry * 0.04, tilt),
            ]
        };
        let pulse = 0.75 + 0.25 * (t * 4.0).sin();
        // Soft outer warm glow stroke
        painter.add(Shape::line(
            crack_pts.clone(),
            Stroke::new(
                (radius * 0.16 * pulse).clamp(2.5, 6.5),
                Color32::from_rgba_unmultiplied(crack_glow.r(), crack_glow.g(), crack_glow.b(), 105),
            ),
        ));
        // Warm amber-gold core edge
        painter.add(Shape::line(
            crack_pts.clone(),
            Stroke::new((radius * 0.075).clamp(1.3, 3.0), Color32::from_rgb(228, 182, 92)),
        ));
        // Luminous ivory-gold inner filament
        painter.add(Shape::line(
            crack_pts,
            Stroke::new((radius * 0.036).clamp(0.8, 1.5), Color32::from_rgb(255, 248, 224)),
        ));
    }

    // 6b. Front Woven Nest Lip + Tiny Sprout Leaf (hugs the egg warmly into the scene!)
    if radius >= 14.0 {
        let front_lip: Vec<Pos2> = (0..=10)
            .map(|i| {
                let a = (i as f32 / 10.0) * PI; // 0..PI = lower front crescent
                Pos2::new(center.x + a.cos() * rx * 1.04, nest_y + a.sin() * radius * 0.28)
            })
            .collect();
        painter.add(Shape::line(
            front_lip.clone(),
            Stroke::new((radius * 0.14).clamp(2.2, 4.8), Color32::from_rgb(208, 178, 134)),
        ));
        painter.add(Shape::line(
            front_lip,
            Stroke::new((radius * 0.042).clamp(0.9, 1.5), Color32::from_rgb(76, 57, 46)),
        ));
        // Tiny cozy moss sprout tucked into left nest rim
        painter.circle_filled(
            Pos2::new(center.x - rx * 0.88, nest_y + radius * 0.08),
            (radius * 0.11).clamp(1.8, 3.6),
            Color32::from_rgb(154, 198, 138),
        );
    }

    // 7. Floating Anticipation Sparkles when Ready-to-Hatch or Selected!
    if stage_progress >= 0.65 || show_heart || evolve_flash {
        for i in 0..3 {
            let phase = (t * 1.4 + i as f32 * 0.85) % 1.0;
            let sx = c.x + ((i as f32 - 1.0) * radius * 0.56) + (t * 2.0 + i as f32).sin() * radius * 0.08;
            let sy = c.y - ry * 0.65 - phase * radius * 0.42;
            let a = ((1.0 - phase) * 200.0) as u8;
            let sr = (radius * 0.065).clamp(1.4, 3.0);
            painter.circle_filled(
                Pos2::new(sx, sy),
                sr,
                Color32::from_rgba_unmultiplied(250, 230, 162, a),
            );
        }
    }
}
