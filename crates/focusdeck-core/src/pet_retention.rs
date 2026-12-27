//! High-Retention Virtual Pet Systems (100% Pure Rust, Zero External Assets, Zero Guilt):
//! 1. 12 Secret Discovery Recipes & Shiny Variants (Spirit City / Digimon inspired)
//! 2. Code-World Passive Adventures, Keepsake Souvenirs & Postcards (Finch inspired)
//! 3. Workshop Stardust, Mystery Chests & 6 Habitat Decors + 6 Pet Accessories (Bongo Cat / Spirit City)
//! 4. Pet Personality Natures (Pokemon Sleep inspired)
//! 5. Zero-Token 25-Minute Focus Companion Timer (Focus Friend / Rusty's Retirement)
//! 6. Offline 16-Char Cross-Family Jogress Resonance Code + Shareable Markdown & SVG Profile Card
//! 7. Non-Punitive Warm Return (48h+ away -> cozy blanket + reunion chest, never dies!)

use crate::companion::{CompanionState, EvolutionStage};
use crate::pet_dex::{get_species_by_id, resolve_species, PetFamily};
use chrono::{Local, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

// ============================================================================
// 1. Pet Personality Nature (rolled on hatch, never penalizes workflow)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PetNature {
    #[default]
    Craftsman,     // 稳重工匠
    NightOwl,      // 深夜猫头鹰
    SparkBolt,     // 急性子闪电
    Perfectionist, // 完美主义者
    ZenMonk,       // 静水流深
    Pathfinder,    // 好奇探路者
}

impl PetNature {
    pub fn label(self) -> &'static str {
        match self {
            PetNature::Craftsman => "稳重工匠",
            PetNature::NightOwl => "深夜猫头鹰",
            PetNature::SparkBolt => "急性子闪电",
            PetNature::Perfectionist => "完美主义者",
            PetNature::ZenMonk => "静水流深",
            PetNature::Pathfinder => "好奇探路者",
        }
    }

    pub fn flavor(self) -> &'static str {
        match self {
            PetNature::Craftsman => "偏爱小步稳改，看到单测全绿最开心",
            PetNature::NightOwl => "夜深人静时精神最好，会默默陪你值守",
            PetNature::SparkBolt => "喜欢高并发推进，讨厌卡在无意义等待",
            PetNature::Perfectionist => "在意代码整洁与边界安全，最爱帮你挑毛病",
            PetNature::ZenMonk => "节奏平稳不急躁，擅长守护长时间心流",
            PetNature::Pathfinder => "总想翻看新线索与文档，热衷收集图鉴",
        }
    }

    pub fn code_idx(self) -> u8 {
        match self {
            PetNature::Craftsman => 0,
            PetNature::NightOwl => 1,
            PetNature::SparkBolt => 2,
            PetNature::Perfectionist => 3,
            PetNature::ZenMonk => 4,
            PetNature::Pathfinder => 5,
        }
    }

    pub fn from_code_idx(idx: u8) -> Self {
        match idx % 6 {
            0 => PetNature::Craftsman,
            1 => PetNature::NightOwl,
            2 => PetNature::SparkBolt,
            3 => PetNature::Perfectionist,
            4 => PetNature::ZenMonk,
            _ => PetNature::Pathfinder,
        }
    }

    pub fn roll_for_hatch(family: PetFamily, hour: u32) -> Self {
        if hour >= 23 || hour < 5 {
            return PetNature::NightOwl;
        }
        match family {
            PetFamily::Ember | PetFamily::Volt => PetNature::SparkBolt,
            PetFamily::Iron | PetFamily::Terra => PetNature::Perfectionist,
            PetFamily::Frost | PetFamily::Tide => PetNature::ZenMonk,
            PetFamily::Astral | PetFamily::Shade => PetNature::Pathfinder,
            PetFamily::Verdant | PetFamily::Dawn => PetNature::Craftsman,
        }
    }
}

// ============================================================================
// 2. Habitat Micro-Scene Decors (6) & Wearable Pet Accessories (6)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HabitatDecor {
    WarmLamp,
    RainWindow,
    StarryWindow,
    PottedPlant,
    SteamingCoffee,
    MiniKeyboard,
}

impl HabitatDecor {
    pub const ALL: [HabitatDecor; 6] = [
        HabitatDecor::WarmLamp,
        HabitatDecor::RainWindow,
        HabitatDecor::StarryWindow,
        HabitatDecor::PottedPlant,
        HabitatDecor::SteamingCoffee,
        HabitatDecor::MiniKeyboard,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HabitatDecor::WarmLamp => "暖黄台灯",
            HabitatDecor::RainWindow => "窗外细雨",
            HabitatDecor::StarryWindow => "夜空星窗",
            HabitatDecor::PottedPlant => "桌边盆栽",
            HabitatDecor::SteamingCoffee => "手冲热咖",
            HabitatDecor::MiniKeyboard => "机械键盘",
        }
    }

    pub fn cost(self) -> u32 {
        match self {
            HabitatDecor::WarmLamp => 35,
            HabitatDecor::PottedPlant => 40,
            HabitatDecor::SteamingCoffee => 45,
            HabitatDecor::MiniKeyboard => 55,
            HabitatDecor::RainWindow => 65,
            HabitatDecor::StarryWindow => 75,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetAccessory {
    Scarf,
    Goggles,
    TinyCrown,
    Headphones,
    LeafSprout,
    StarCape,
}

impl PetAccessory {
    pub const ALL: [PetAccessory; 6] = [
        PetAccessory::Scarf,
        PetAccessory::Goggles,
        PetAccessory::Headphones,
        PetAccessory::LeafSprout,
        PetAccessory::TinyCrown,
        PetAccessory::StarCape,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PetAccessory::Scarf => "暖绒围巾",
            PetAccessory::Goggles => "工匠护目镜",
            PetAccessory::Headphones => "专注耳机",
            PetAccessory::LeafSprout => "幸运嫩芽",
            PetAccessory::TinyCrown => "古铜小王冠",
            PetAccessory::StarCape => "星尘披风",
        }
    }

    pub fn cost(self) -> u32 {
        match self {
            PetAccessory::LeafSprout => 30,
            PetAccessory::Scarf => 40,
            PetAccessory::Headphones => 50,
            PetAccessory::Goggles => 60,
            PetAccessory::StarCape => 75,
            PetAccessory::TinyCrown => 90,
        }
    }
}

// ============================================================================
// 3. 12 Secret Discovery Recipes (Spirit City / Digimon Clues -> Shiny Unlock!)
// ============================================================================

#[derive(Debug, Clone)]
pub struct SecretRecipe {
    pub id: &'static str,
    pub title: &'static str,
    pub clue: &'static str,
    pub reward_label: &'static str,
    pub stardust_bonus: u32,
}

pub fn all_secret_recipes() -> &'static [SecretRecipe] {
    const RECIPES: &[SecretRecipe] = &[
        SecretRecipe {
            id: "night_owl",
            title: "午夜守灯人",
            clue: "线索：在深夜 23:00 至凌晨 05:00 之间推进一次真实工作",
            reward_label: "当前物种异色闪光 + 40 星尘",
            stardust_bonus: 40,
        },
        SecretRecipe {
            id: "zero_regression",
            title: "零回归匠心",
            clue: "线索：累计完成 3 次一次验真通过并拍板验收",
            reward_label: "当前物种异色闪光 + 50 星尘",
            stardust_bonus: 50,
        },
        SecretRecipe {
            id: "iron_shield",
            title: "玄铁护盾手",
            clue: "线索：护栏累计为你拦截 2 次高危命令或红线越界",
            reward_label: "当前物种异色闪光 + 45 星尘",
            stardust_bonus: 45,
        },
        SecretRecipe {
            id: "bank_master",
            title: "记忆炼金师",
            clue: "线索：通过上下文银行 `#` 快捷复用累计达 5 次",
            reward_label: "当前物种异色闪光 + 40 星尘",
            stardust_bonus: 40,
        },
        SecretRecipe {
            id: "oracle_combo",
            title: "先手预言家",
            clue: "线索：通过任务预言机成功触发 1 次提前出招连招",
            reward_label: "当前物种异色闪光 + 50 星尘",
            stardust_bonus: 50,
        },
        SecretRecipe {
            id: "memory_keeper",
            title: "轻装整理术",
            clue: "线索：累计执行 2 次上下文 0.60E 软压整理",
            reward_label: "当前物种异色闪光 + 35 星尘",
            stardust_bonus: 35,
        },
        SecretRecipe {
            id: "pomodoro_zen",
            title: "心流陪读官",
            clue: "线索：与宠物共同完成 1 轮 25 分钟专注陪读钟",
            reward_label: "当前物种异色闪光 + 45 星尘",
            stardust_bonus: 45,
        },
        SecretRecipe {
            id: "explorer_gift",
            title: "远行明信片",
            clue: "线索：让宠物完成 1 次代码世界探险并带回纪念物",
            reward_label: "当前物种异色闪光 + 40 星尘",
            stardust_bonus: 40,
        },
        SecretRecipe {
            id: "collector_5",
            title: "博物启程",
            clue: "线索：在 240 种图鉴中点亮至少 5 种不同形态",
            reward_label: "当前物种异色闪光 + 55 星尘",
            stardust_bonus: 55,
        },
        SecretRecipe {
            id: "jogress_bond",
            title: "双星联展共鸣",
            clue: "线索：输入 1 枚好友的 16 位离线联展码完成跨血统共鸣",
            reward_label: "当前物种异色闪光 + 60 星尘",
            stardust_bonus: 60,
        },
        SecretRecipe {
            id: "deep_bond",
            title: "长情陪伴者",
            clue: "线索：与宠物互动或协同完成累计 15 次",
            reward_label: "当前物种异色闪光 + 35 星尘",
            stardust_bonus: 35,
        },
        SecretRecipe {
            id: "warm_reunion",
            title: "久别重逢",
            clue: "线索：阔别 48 小时后回归，或在宠物殿堂轻抚互动触发暖心彩蛋",
            reward_label: "当前物种异色闪光 + 50 星尘",
            stardust_bonus: 50,
        },
    ];
    RECIPES
}

/// Evaluates all 12 secret recipes against live `CompanionState`. Returns newly unlocked titles.
pub fn evaluate_secret_recipes(st: &mut CompanionState, current_hour: u32) -> Vec<String> {
    let mut newly = Vec::new();
    let checks: [(&str, bool); 12] = [
        ("night_owl", st.interactions > 0 && (current_hour >= 23 || current_hour < 5)),
        ("zero_regression", st.tasks_accepted >= 3),
        ("iron_shield", st.guardrails_blocked >= 2),
        ("bank_master", st.bank_uses_count >= 5),
        ("oracle_combo", st.oracle_combos_count >= 1),
        ("memory_keeper", st.compactions_done >= 2),
        ("pomodoro_zen", st.focus_sessions_done >= 1),
        ("explorer_gift", st.adventures_completed >= 1),
        ("collector_5", st.unlocked_species.len() >= 5),
        ("jogress_bond", st.jogress_count >= 1),
        ("deep_bond", st.interactions >= 15),
        ("warm_reunion", st.warm_reunions >= 1),
    ];

    for (rid, met) in checks {
        if met && !st.unlocked_recipes.iter().any(|x| x == rid) {
            st.unlocked_recipes.push(rid.to_string());
            if let Some(rec) = all_secret_recipes().iter().find(|r| r.id == rid) {
                st.stardust = st.stardust.saturating_add(rec.stardust_bonus);
                st.pending_chests = st.pending_chests.saturating_add(1);
                let cur_id = st.current_species().id;
                if !st.shiny_species.contains(&cur_id) {
                    st.shiny_species.push(cur_id);
                    st.shiny_species.sort_unstable();
                }
                st.push_diary(format!("奇遇达成「{}」：解锁异色闪光与 +{} 星尘、1 个工坊礼盒", rec.title, rec.stardust_bonus));
                newly.push(rec.title.to_string());
            }
        }
    }
    newly
}

// ============================================================================
// 4. Code-World Passive Adventures, Keepsake Souvenirs & Handwritten Postcards
// ============================================================================

const SOUVENIR_POOL: [&str; 8] = [
    "零回归铜徽",
    "午夜手冲杯",
    "复古机械键帽",
    "黄铜指南罗盘",
    "银杏脉络书签",
    "手作架构草图",
    "暖光迷你台灯",
    "青瓷茶盏",
];

/// Advances passive adventure progress silently while user works. Returns postcard if an expedition finished.
pub fn advance_adventure(st: &mut CompanionState, step: u8) -> Option<String> {
    if !st.adopted {
        return None;
    }
    let next = st.adventure_progress.saturating_add(step);
    if next < 100 {
        st.adventure_progress = next;
        return None;
    }
    st.adventure_progress = next.saturating_sub(100);
    st.adventures_completed = st.adventures_completed.saturating_add(1);
    st.stardust = st.stardust.saturating_add(25);
    st.pending_chests = st.pending_chests.saturating_add(1);

    let idx = (st.adventures_completed as usize - 1) % SOUVENIR_POOL.len();
    let item = SOUVENIR_POOL[idx].to_string();
    if !st.souvenirs.contains(&item) {
        st.souvenirs.push(item.clone());
    }
    let date = Local::now().format("%m-%d %H:%M");
    let postcard = format!(
        "[{}] {} 探险归来，带回了「{}」：今天陪你完成了 {} 次拍板、{} 次守卫，继续按自己的节奏前进吧。",
        date,
        st.display_name(),
        item,
        st.tasks_accepted,
        st.guardrails_blocked
    );
    st.postcards.insert(0, postcard.clone());
    st.postcards.truncate(16);
    st.push_diary(format!("代码世界探险归来：带回纪念物「{}」与 1 个工坊礼盒", item));
    Some(postcard)
}

// ============================================================================
// 5. Mystery Chest Opening (Bongo Cat / Spirit City reward sink)
// ============================================================================

pub fn open_mystery_chest(st: &mut CompanionState) -> Result<String, String> {
    if st.pending_chests == 0 {
        return Err("当前暂无待开启的工坊礼盒，完成任务、专注钟或探险会自动掉落".into());
    }
    st.pending_chests -= 1;
    let seed = (st.interactions as usize)
        .wrapping_add(st.adventures_completed as usize * 7)
        .wrapping_add(st.stardust as usize * 3)
        .wrapping_add(st.unlocked_species.len() * 11);

    // Priority 1: Unlock an unowned accessory or decor for instant delight!
    let unowned_acc: Vec<PetAccessory> = PetAccessory::ALL
        .iter()
        .copied()
        .filter(|a| !st.unlocked_accessories.contains(a))
        .collect();
    let unowned_dec: Vec<HabitatDecor> = HabitatDecor::ALL
        .iter()
        .copied()
        .filter(|d| !st.unlocked_decors.contains(d))
        .collect();

    let msg = if !unowned_acc.is_empty() && (seed % 3 == 0 || unowned_dec.is_empty()) {
        let pick = unowned_acc[seed % unowned_acc.len()];
        st.unlocked_accessories.push(pick);
        if st.equipped_accessory.is_none() {
            st.equipped_accessory = Some(pick);
        }
        st.stardust = st.stardust.saturating_add(15);
        format!("打开工坊礼盒：获得新配饰「{}」+ 15 星尘！", pick.label())
    } else if !unowned_dec.is_empty() && seed % 2 == 0 {
        let pick = unowned_dec[seed % unowned_dec.len()];
        st.unlocked_decors.push(pick);
        if st.equipped_decors.len() < 3 && !st.equipped_decors.contains(&pick) {
            st.equipped_decors.push(pick);
        }
        st.stardust = st.stardust.saturating_add(15);
        format!("打开工坊礼盒：获得窝棚软装「{}」+ 15 星尘！", pick.label())
    } else {
        let cur_id = st.current_species().id;
        if !st.shiny_species.contains(&cur_id) && seed % 4 == 1 {
            st.shiny_species.push(cur_id);
            st.shiny_species.sort_unstable();
            st.stardust = st.stardust.saturating_add(20);
            format!("惊喜掉落！礼盒里闪出异色星辉，#{} 已解锁闪光外观 + 20 星尘！", cur_id)
        } else {
            let bonus = 30 + (seed % 26) as u32;
            st.stardust = st.stardust.saturating_add(bonus);
            format!("打开工坊礼盒：获得 +{} 工坊星尘", bonus)
        }
    };
    st.push_diary(msg.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

// ============================================================================
// 6. Non-Punitive 48h Warm Return Check (Finch principle: NEVER dies!)
// ============================================================================

pub fn check_warm_return(st: &mut CompanionState) -> Option<String> {
    if !st.adopted {
        return None;
    }
    let last = chrono::DateTime::parse_from_rfc3339(&st.updated_at).ok()?;
    let hours = (Utc::now() - last.with_timezone(&Utc)).num_hours();
    if hours < 48 {
        return None;
    }
    st.warm_reunions = st.warm_reunions.saturating_add(1);
    st.pending_chests = st.pending_chests.saturating_add(1);
    let _ = evaluate_secret_recipes(st, Local::now().hour());
    let line = format!(
        "好久不见（隔了 {} 天）！{} 帮你把上次的工作区和上下文都原样看好了，还准备了 1 个重逢小礼盒。",
        hours / 24,
        st.display_name()
    );
    st.push_diary(line.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Some(line)
}

// ============================================================================
// 7. Offline 16-Char Cross-Family Jogress Code (Digimon DNA Resonance)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JogressPayload {
    pub family: PetFamily,
    pub species_id: u16,
    pub stage_idx: u8,
    pub nature: PetNature,
    pub shiny: bool,
}

fn crc8_simple(bytes: &[u8]) -> u8 {
    let mut c: u8 = 0x5A;
    for &b in bytes {
        c = c.wrapping_mul(31).wrapping_add(b ^ 0xA5);
    }
    c
}

/// Encodes current pet state into a 16-char offline shareable code: `XZ-XXXX-XXXX-XXXX`.
pub fn encode_jogress_code(st: &CompanionState) -> String {
    let sp = st.current_species();
    let shiny_bit = if st.shiny_species.contains(&sp.id) { 1u8 } else { 0u8 };
    let raw: [u8; 5] = [
        sp.family.index() as u8,
        ((sp.id >> 8) & 0xFF) as u8,
        (sp.id & 0xFF) as u8,
        ((sp.stage.index() as u8) << 4) | (st.nature.code_idx() & 0x07) | (shiny_bit << 3),
        (st.generation.min(255)) as u8,
    ];
    let chk = crc8_simple(&raw);
    format!(
        "XZ-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}",
        raw[0], raw[1], raw[2], raw[3], raw[4], chk
    )
}

/// Validates and decodes an offline 16-char Jogress code (`XZ-XXXX-XXXX-XXXX` or legacy `FD-XXXX-XXXX-XXXX`).
pub fn decode_jogress_code(code: &str) -> Result<JogressPayload, String> {
    let upper = code.trim().to_uppercase();
    let stripped = upper
        .strip_prefix("XZ-")
        .or_else(|| upper.strip_prefix("FD-"))
        .or_else(|| upper.strip_prefix("XZ"))
        .or_else(|| upper.strip_prefix("FD"))
        .unwrap_or(&upper);
    let hex_part: String = stripped.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex_part.len() != 12 {
        return Err("联展码格式应为 XZ-XXXX-XXXX-XXXX（共 12 位十六进制数据）".into());
    }
    let mut bytes = [0u8; 6];
    for i in 0..6 {
        bytes[i] = u8::from_str_radix(&hex_part[i * 2..i * 2 + 2], 16)
            .map_err(|_| "联展码包含无效字符".to_string())?;
    }
    if crc8_simple(&bytes[0..5]) != bytes[5] {
        return Err("联展码校验未通过，请确认复制完整".into());
    }
    let fam_idx = bytes[0] as usize;
    if fam_idx >= PetFamily::ALL.len() {
        return Err("联展码血统标识超出范围".into());
    }
    let species_id = (((bytes[1] as u16) << 8) | (bytes[2] as u16)).clamp(1, 240);
    let stage_idx = (bytes[3] >> 4).min(7);
    let shiny = ((bytes[3] >> 3) & 1) == 1;
    let nature = PetNature::from_code_idx(bytes[3] & 0x07);
    Ok(JogressPayload {
        family: PetFamily::ALL[fam_idx],
        species_id,
        stage_idx,
        nature,
        shiny,
    })
}

/// Applies a friend's Jogress code offline: unlocks their family egg in Dex + Shiny spark + Stardust + Chest!
pub fn apply_jogress_code(st: &mut CompanionState, code: &str) -> Result<String, String> {
    let payload = decode_jogress_code(code)?;
    let partner_sp = get_species_by_id(payload.species_id);
    let egg_sp = resolve_species(payload.family, EvolutionStage::Egg, &st.genes);
    st.unlock_species(egg_sp.id);
    st.unlock_species(partner_sp.id);

    let cur_id = st.current_species().id;
    if !st.shiny_species.contains(&cur_id) {
        st.shiny_species.push(cur_id);
        st.shiny_species.sort_unstable();
    }
    st.jogress_count = st.jogress_count.saturating_add(1);
    st.stardust = st.stardust.saturating_add(50);
    st.pending_chests = st.pending_chests.saturating_add(1);
    let _ = evaluate_secret_recipes(st, Local::now().hour());

    let msg = format!(
        "联展共鸣成功！与 #{}「{}」({}系·{})产生共鸣：收录其图鉴、点亮当前宠物异色闪光，获 +50 星尘与 1 个礼盒！",
        partner_sp.id,
        partner_sp.name,
        payload.family.label(),
        payload.nature.label()
    );
    st.push_diary(msg.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

// ============================================================================
// 8. Shareable Markdown Badge & Pure-Rust SVG Profile Card Exporter
// ============================================================================

pub fn render_profile_markdown(st: &CompanionState) -> String {
    let sp = st.current_species();
    let shiny = if st.shiny_species.contains(&sp.id) { "✦ 异色" } else { "" };
    let code = encode_jogress_code(st);
    format!(
        "### XyzCode 宠物档案 · #{:03} {} {}\n- **血统与时期**：{}系 · {}（第 {} 代 · {}）\n- **图鉴进度**：{}/240 形态 · 奇遇 {}/12 · 专注 {} 轮 · 探险 {} 次\n- **工程战绩**：{} XP · 一次验真 {} 次 · 护栏挡险 {} 次\n- **离线联展码**：`{}`（粘贴到 XyzCode 即可跨血统共鸣）",
        sp.id,
        sp.name,
        shiny,
        sp.family.label(),
        sp.stage.label(),
        st.generation,
        st.nature.label(),
        st.unlocked_species.len(),
        st.unlocked_recipes.len(),
        st.focus_sessions_done,
        st.adventures_completed,
        st.xp,
        st.tasks_accepted,
        st.guardrails_blocked,
        code
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Exports a clean, warm-walnut vector SVG Pet Profile Card (zero external dependencies).
pub fn export_profile_svg(st: &CompanionState, out_path: &Path) -> Result<std::path::PathBuf, String> {
    let sp = st.current_species();
    let code = encode_jogress_code(st);
    let shiny = st.shiny_species.contains(&sp.id);
    let p_hex = format!("#{:02X}{:02X}{:02X}", sp.primary_rgb[0], sp.primary_rgb[1], sp.primary_rgb[2]);
    let a_hex = format!("#{:02X}{:02X}{:02X}", sp.accent_rgb[0], sp.accent_rgb[1], sp.accent_rgb[2]);
    let shiny_badge = if shiny { " ✦ SHINY" } else { "" };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="540" height="220" viewBox="0 0 540 220">
  <rect width="540" height="220" rx="14" fill="#1C1917" stroke="#36312D" stroke-width="1.5"/>
  <rect x="20" y="20" width="124" height="124" rx="12" fill="#23201E" stroke="#36312D"/>
  <circle cx="82" cy="86" r="34" fill="{p_hex}"/>
  <circle cx="82" cy="96" r="16" fill="#FFFFFF" fill-opacity="0.18"/>
  <circle cx="71" cy="81" r="4" fill="#1A1614"/>
  <circle cx="93" cy="81" r="4" fill="#1A1614"/>
  <circle cx="82" cy="48" r="7" fill="{a_hex}"/>
  <text x="164" y="48" fill="#EAE4DC" font-family="sans-serif" font-size="20" font-weight="700">#{id:03} {name}{shiny_badge}</text>
  <text x="164" y="72" fill="#A89F96" font-family="sans-serif" font-size="13">{fam}系 · {stage} · {nature} · 第 {gen} 代</text>
  <text x="164" y="102" fill="#D4C9BC" font-family="sans-serif" font-size="13">图鉴 {dex}/240  ·  奇遇 {rec}/12  ·  星尘 {dust}</text>
  <text x="164" y="126" fill="#A89F96" font-family="sans-serif" font-size="12">XP {xp}  ·  验收 {acc}  ·  挡险 {grd}  ·  专注 {foc} 轮  ·  探险 {adv} 次</text>
  <line x1="20" y1="164" x2="520" y2="164" stroke="#322D29"/>
  <text x="22" y="192" fill="#8C837A" font-family="sans-serif" font-size="12">XyzCode · 离线联展共鸣码</text>
  <text x="518" y="192" text-anchor="end" fill="#C46D48" font-family="monospace" font-size="14" font-weight="700">{code}</text>
</svg>"##,
        p_hex = p_hex,
        a_hex = a_hex,
        id = sp.id,
        name = escape_xml(&sp.name),
        shiny_badge = shiny_badge,
        fam = sp.family.label(),
        stage = sp.stage.label(),
        nature = st.nature.label(),
        gen = st.generation,
        dex = st.unlocked_species.len(),
        rec = st.unlocked_recipes.len(),
        dust = st.stardust,
        xp = st.xp,
        acc = st.tasks_accepted,
        grd = st.guardrails_blocked,
        foc = st.focus_sessions_done,
        adv = st.adventures_completed,
        code = code,
    );
    if let Some(parent) = out_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out_path, svg).map_err(|e| format!("写出宠物卡片失败: {}", e))?;
    Ok(out_path.to_path_buf())
}
