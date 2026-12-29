//! XyzCode Digital Egg Metaverse Engine ("EggVerse" — 100% Pure Rust, Zero External Assets).
//!
//! Expands the Digital Egg companion into a persistent, playable 2D Metaverse World:
//! 1. 5 Unlockable Metaverse Biomes (Meadow Hub, Glacier Observatory, Forge Bazaar, Neon Arcade, Sky Sanctuary)
//! 2. Interactive 2D Avatar Plaza (click-to-walk & WASD navigation + living autonomous peer residents)
//! 3. Homestead Landmark Builder (8 craftable landmarks yielding Prosperity & daily passive Stardust aura)
//! 4. Real-Work-Powered World Boss Raid (Git commits / tasks / breaks charge Resonance for ultimate crits!)
//! 5. Zero-Server P2P Metaverse Passport (`XYZMETA:...`) to visit friends & form raid parties across devices

use crate::companion::{CompanionAction, CompanionState, EvolutionStage, GeneAxis};
use crate::pet_dex::{get_species_by_id, PetFamily};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{Local, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// =============================================================================
// 1. 5 Metaverse Biomes (Playable Floating Islands)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetaverseBiome {
    MeadowHub,
    GlacierObservatory,
    ForgeBazaar,
    NeonArcade,
    SkySanctuary,
}

impl MetaverseBiome {
    pub const ALL: [Self; 5] = [
        Self::MeadowHub,
        Self::GlacierObservatory,
        Self::ForgeBazaar,
        Self::NeonArcade,
        Self::SkySanctuary,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::MeadowHub => "meadow_hub",
            Self::GlacierObservatory => "glacier_observatory",
            Self::ForgeBazaar => "forge_bazaar",
            Self::NeonArcade => "neon_arcade",
            Self::SkySanctuary => "sky_sanctuary",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "meadow" | "meadow_hub" | "草原" | "广场" => Some(Self::MeadowHub),
            "glacier" | "glacier_observatory" | "冰川" | "观星" => Some(Self::GlacierObservatory),
            "forge" | "forge_bazaar" | "锻造" | "集市" => Some(Self::ForgeBazaar),
            "arcade" | "neon_arcade" | "霓虹" | "游乐场" => Some(Self::NeonArcade),
            "sky" | "sky_sanctuary" | "云端" | "圣殿" => Some(Self::SkySanctuary),
            _ => None,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::MeadowHub => "新绿中央广场",
            Self::GlacierObservatory => "冰川星轨台",
            Self::ForgeBazaar => "星尘锻造集市",
            Self::NeonArcade => "极客霓虹游乐场",
            Self::SkySanctuary => "云端飞升圣殿",
        }
    }

    pub fn tagline_zh(self) -> &'static str {
        match self {
            Self::MeadowHub => "晨雾青草与温暖营火，所有创作者蛋蛋的起点广场",
            Self::GlacierObservatory => "极光冰晶静谧穹顶，深度思考与共鸣充能速度 +20%",
            Self::ForgeBazaar => "手作器物与星尘摊位，每日家园产出星尘 +25%",
            Self::NeonArcade => "复古像素电玩空岛，世界 Boss 协同暴击伤害 +20%",
            Self::SkySanctuary => "浮空云海神殿，究极与飞升形态聚首的星穹圣地",
        }
    }

    pub fn unlock_cost_stardust(self) -> u32 {
        match self {
            Self::MeadowHub | Self::GlacierObservatory | Self::ForgeBazaar => 0,
            Self::NeonArcade => 45,
            Self::SkySanctuary => 90,
        }
    }
}

// =============================================================================
// 2. Homestead Craftable Landmarks (Placeable in Your Metaverse Plot)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandmarkKind {
    Campfire,
    CoffeeCart,
    StarTelescope,
    WishingFountain,
    RetroArcade,
    SakuraTree,
    CrystalCluster,
    PortalBeacon,
}

impl LandmarkKind {
    pub const ALL: [Self; 8] = [
        Self::Campfire,
        Self::CoffeeCart,
        Self::StarTelescope,
        Self::WishingFountain,
        Self::RetroArcade,
        Self::SakuraTree,
        Self::CrystalCluster,
        Self::PortalBeacon,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Campfire => "campfire",
            Self::CoffeeCart => "coffee_cart",
            Self::StarTelescope => "star_telescope",
            Self::WishingFountain => "wishing_fountain",
            Self::RetroArcade => "retro_arcade",
            Self::SakuraTree => "sakura_tree",
            Self::CrystalCluster => "crystal_cluster",
            Self::PortalBeacon => "portal_beacon",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "campfire" | "篝火" | "营火" => Some(Self::Campfire),
            "coffee" | "coffee_cart" | "咖啡" => Some(Self::CoffeeCart),
            "telescope" | "star_telescope" | "望远镜" => Some(Self::StarTelescope),
            "fountain" | "wishing_fountain" | "祈愿泉" => Some(Self::WishingFountain),
            "arcade" | "retro_arcade" | "街机" => Some(Self::RetroArcade),
            "sakura" | "sakura_tree" | "樱花树" => Some(Self::SakuraTree),
            "crystal" | "crystal_cluster" | "水晶" => Some(Self::CrystalCluster),
            "portal" | "portal_beacon" | "信标" => Some(Self::PortalBeacon),
            _ => None,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Campfire => "温暖营火",
            Self::CoffeeCart => "极客咖啡摊",
            Self::StarTelescope => "星轨望远镜",
            Self::WishingFountain => "代码祈愿泉",
            Self::RetroArcade => "像素街机台",
            Self::SakuraTree => "微风樱花树",
            Self::CrystalCluster => "星尘矿晶簇",
            Self::PortalBeacon => "浮空传送信标",
        }
    }

    pub fn cost_stardust(self) -> u32 {
        match self {
            Self::Campfire => 15,
            Self::CoffeeCart => 20,
            Self::SakuraTree => 25,
            Self::StarTelescope => 30,
            Self::WishingFountain => 35,
            Self::RetroArcade => 40,
            Self::CrystalCluster => 45,
            Self::PortalBeacon => 60,
        }
    }

    pub fn prosperity_points(self) -> u32 {
        match self {
            Self::Campfire => 12,
            Self::CoffeeCart => 16,
            Self::SakuraTree => 20,
            Self::StarTelescope => 24,
            Self::WishingFountain => 28,
            Self::RetroArcade => 32,
            Self::CrystalCluster => 38,
            Self::PortalBeacon => 50,
        }
    }

    pub fn buff_desc(self) -> &'static str {
        match self {
            Self::Campfire => "繁荣 +12 · 夜间广场治愈光环",
            Self::CoffeeCart => "繁荣 +16 · 每日领取额外 +4 星尘",
            Self::SakuraTree => "繁荣 +20 · 广场飘落花瓣与心情加成",
            Self::StarTelescope => "繁荣 +24 · 共鸣充能效率提升",
            Self::WishingFountain => "繁荣 +28 · 提升世界 Boss 遗物掉率",
            Self::RetroArcade => "繁荣 +32 · Boss 协同攻击伤害 +15",
            Self::CrystalCluster => "繁荣 +38 · 每日额外产出 +8 星尘",
            Self::PortalBeacon => "繁荣 +50 · 吸引更多好友访客驻留",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedLandmark {
    pub id: String,
    pub kind: LandmarkKind,
    pub biome: MetaverseBiome,
    /// Normalized 0.08..0.92 coordinates on the interactive 2D plaza canvas.
    pub nx: f32,
    pub ny: f32,
}

// =============================================================================
// 3. Metaverse Residents & Friend Avatars (Zero-Server Passport Import)
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaversePeer {
    pub id: String,
    pub nickname: String,
    pub role_title: String,
    pub family: PetFamily,
    pub species_id: u16,
    pub stage: EvolutionStage,
    pub motto: String,
    pub home_biome: MetaverseBiome,
    pub prosperity: u32,
    pub is_friend_import: bool,
    pub friendship: u32,
    pub home_x: f32,
    pub home_y: f32,
}

/// Shareable offline P2P Metaverse Passport (`XYZMETA:...`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaversePassport {
    pub v: u8,
    pub nickname: String,
    pub role_title: String,
    pub family: PetFamily,
    pub species_id: u16,
    pub stage: EvolutionStage,
    pub motto: String,
    pub biome: MetaverseBiome,
    pub prosperity: u32,
    pub bosses_cleared: u32,
    pub relics_count: usize,
}

pub fn encode_metaverse_passport(p: &MetaversePassport) -> String {
    let raw = serde_json::to_vec(p).unwrap_or_default();
    format!("XYZMETA:{}", URL_SAFE_NO_PAD.encode(raw))
}

pub fn decode_metaverse_passport(code: &str) -> Result<MetaversePassport, String> {
    let trimmed = code.trim();
    let payload = trimmed
        .strip_prefix("XYZMETA:")
        .ok_or_else(|| "通行证格式不正确：应以 XYZMETA: 开头".to_string())?;
    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .map_err(|_| "通行证解码失败，请确认粘贴完整".to_string())?;
    serde_json::from_slice(&bytes).map_err(|_| "通行证数据已损坏或版本不兼容".to_string())
}

// =============================================================================
// 4. World Boss Raid (Real-Work Resonance -> Cooperative Boss Takedown!)
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldBossState {
    pub tier: u32,
    pub name: String,
    pub subtitle: String,
    pub max_hp: u32,
    pub current_hp: u32,
    pub total_damage_dealt: u64,
    pub defeated_count: u32,
}

impl WorldBossState {
    pub fn for_tier(tier: u32) -> Self {
        let idx = (tier.saturating_sub(1) as usize) % 4;
        let (name, sub) = match idx {
            0 => ("空指针暗影龙 · NullPtr Wyrm", "潜伏在边界分支中的远古异常巨兽"),
            1 => ("内存泄漏泰坦 · Leak Titan", "吞噬堆内存与未释放句柄的失控巨像"),
            2 => ("合并冲突九头蛇 · Merge Hydra", "每改一行就长出两个新冲突的混沌多头兽"),
            _ => ("死锁深渊领主 · Deadlock Archon", "凝固并发时间流的虚空锁链之王"),
        };
        let max_hp = 1_200 + tier.saturating_sub(1) * 450;
        Self {
            tier: tier.max(1),
            name: name.into(),
            subtitle: sub.into(),
            max_hp,
            current_hp: max_hp,
            total_damage_dealt: 0,
            defeated_count: tier.saturating_sub(1),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaverseRelic {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub lore: String,
    pub earned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaidStrikeResult {
    pub damage: u32,
    pub is_resonance_crit: bool,
    pub boss_defeated: bool,
    pub reward_stardust: u32,
    pub dropped_relic: Option<MetaverseRelic>,
    pub summary: String,
}

// =============================================================================
// 5. Complete Persisted Metaverse State
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaverseState {
    pub current_biome: MetaverseBiome,
    pub unlocked_biomes: Vec<MetaverseBiome>,
    /// Player's live avatar position on the 2D plaza (0.08..0.92).
    pub avatar_x: f32,
    pub avatar_y: f32,
    /// Real-work Resonance Energy (0..100). At 100, unleashes a 3x Ultimate Crit on the World Boss!
    pub resonance_energy: u32,
    pub landmarks: Vec<PlacedLandmark>,
    pub peers: Vec<MetaversePeer>,
    pub boss: WorldBossState,
    pub relics: Vec<MetaverseRelic>,
    pub last_daily_harvest_date: Option<String>,
    pub total_waves: u32,
    pub recent_logs: Vec<String>,
}

impl Default for MetaverseState {
    fn default() -> Self {
        Self {
            current_biome: MetaverseBiome::MeadowHub,
            unlocked_biomes: vec![
                MetaverseBiome::MeadowHub,
                MetaverseBiome::GlacierObservatory,
                MetaverseBiome::ForgeBazaar,
            ],
            avatar_x: 0.50,
            avatar_y: 0.58,
            resonance_energy: 35,
            landmarks: vec![PlacedLandmark {
                id: "lm_seed_campfire".into(),
                kind: LandmarkKind::Campfire,
                biome: MetaverseBiome::MeadowHub,
                nx: 0.24,
                ny: 0.36,
            }],
            peers: default_metaverse_residents(),
            boss: WorldBossState::for_tier(1),
            relics: Vec::new(),
            last_daily_harvest_date: None,
            total_waves: 0,
            recent_logs: vec![
                "欢迎来到 XyzCode 数码蛋元宇宙！点击广场任意空地即可带蛋蛋漫游，或组队讨伐 Bug 巨兽。".into(),
            ],
        }
    }
}

pub fn default_metaverse_residents() -> Vec<MetaversePeer> {
    vec![
        MetaversePeer {
            id: "npc_frost_arch".into(),
            nickname: "霜刃·阿凛".into(),
            role_title: "Rust 架构师".into(),
            family: PetFamily::Frost,
            species_id: 28,
            stage: EvolutionStage::Rookie,
            motto: "先用奥卡姆剃刀删掉多余抽象，代码瞬间清爽！".into(),
            home_biome: MetaverseBiome::MeadowHub,
            prosperity: 88,
            is_friend_import: false,
            friendship: 1,
            home_x: 0.28,
            home_y: 0.62,
        },
        MetaversePeer {
            id: "npc_verdant_maker".into(),
            nickname: "银蕨·小苔".into(),
            role_title: "开源创造者".into(),
            family: PetFamily::Verdant,
            species_id: 52,
            stage: EvolutionStage::Champion,
            motto: "每天删 100 行屎山，比写 500 行新代码更开心~".into(),
            home_biome: MetaverseBiome::MeadowHub,
            prosperity: 120,
            is_friend_import: false,
            friendship: 1,
            home_x: 0.72,
            home_y: 0.44,
        },
        MetaversePeer {
            id: "npc_astral_sage".into(),
            nickname: "星轨·织梦".into(),
            role_title: "独立导演".into(),
            family: PetFamily::Astral,
            species_id: 79,
            stage: EvolutionStage::Ultimate,
            motto: "先做 2 个分镜小样看感觉，方向对了再全力渲染！".into(),
            home_biome: MetaverseBiome::GlacierObservatory,
            prosperity: 165,
            is_friend_import: false,
            friendship: 1,
            home_x: 0.64,
            home_y: 0.56,
        },
        MetaversePeer {
            id: "npc_ember_smith".into(),
            nickname: "曜金·铸火".into(),
            role_title: "安全审计专家".into(),
            family: PetFamily::Ember,
            species_id: 6,
            stage: EvolutionStage::Mega,
            motto: "密钥进保险箱、测试上硬锁，上线睡得才踏实！".into(),
            home_biome: MetaverseBiome::ForgeBazaar,
            prosperity: 140,
            is_friend_import: false,
            friendship: 1,
            home_x: 0.36,
            home_y: 0.48,
        },
    ]
}

impl MetaverseState {
    pub fn prosperity_score(&self) -> u32 {
        let lm_sum: u32 = self.landmarks.iter().map(|l| l.kind.prosperity_points()).sum();
        let peer_bonus: u32 = self.peers.iter().filter(|p| p.is_friend_import).count() as u32 * 18;
        let relic_bonus: u32 = self.relics.len() as u32 * 25;
        lm_sum + peer_bonus + relic_bonus
    }

    pub fn daily_stardust_yield(&self) -> u32 {
        let base = 12 + self.prosperity_score() / 12;
        let extra: u32 = self
            .landmarks
            .iter()
            .map(|l| match l.kind {
                LandmarkKind::CoffeeCart => 4,
                LandmarkKind::CrystalCluster => 8,
                _ => 1,
            })
            .sum();
        let raw = base + extra;
        if self.current_biome == MetaverseBiome::ForgeBazaar {
            ((raw as f32) * 1.25).round() as u32
        } else {
            raw
        }
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        self.recent_logs.insert(0, msg.into());
        self.recent_logs.truncate(12);
    }

    pub fn charge_resonance(&mut self, amount: u32) {
        let mult = if self.current_biome == MetaverseBiome::GlacierObservatory {
            1.2
        } else {
            1.0
        };
        let gain = ((amount as f32) * mult).round() as u32;
        self.resonance_energy = (self.resonance_energy + gain).min(100);
    }

    pub fn travel_or_unlock_biome(
        &mut self,
        biome: MetaverseBiome,
        comp: &mut CompanionState,
    ) -> Result<String, String> {
        if !self.unlocked_biomes.contains(&biome) {
            let cost = biome.unlock_cost_stardust();
            if comp.stardust < cost {
                return Err(format!(
                    "星尘不足：解锁「{}」需要 {} 星尘（当前 {}）",
                    biome.label_zh(),
                    cost,
                    comp.stardust
                ));
            }
            comp.stardust -= cost;
            self.unlocked_biomes.push(biome);
            self.current_biome = biome;
            let msg = format!("已消耗 {} 星尘解锁并传送至「{}」！", cost, biome.label_zh());
            self.push_log(msg.clone());
            return Ok(msg);
        }
        self.current_biome = biome;
        let msg = format!("已传送至元宇宙空岛「{}」", biome.label_zh());
        self.push_log(msg.clone());
        Ok(msg)
    }

    pub fn craft_and_place_landmark(
        &mut self,
        kind: LandmarkKind,
        comp: &mut CompanionState,
    ) -> Result<String, String> {
        let cost = kind.cost_stardust();
        if comp.stardust < cost {
            return Err(format!(
                "星尘不足：建造「{}」需要 {} 星尘（当前 {}）",
                kind.label_zh(),
                cost,
                comp.stardust
            ));
        }
        comp.stardust -= cost;
        // Deterministic aesthetic placement around the plaza perimeter so landmarks never stack on top of each other
        let slots: [(f32, f32); 8] = [
            (0.18, 0.30),
            (0.82, 0.30),
            (0.16, 0.74),
            (0.84, 0.74),
            (0.36, 0.24),
            (0.64, 0.24),
            (0.34, 0.80),
            (0.66, 0.80),
        ];
        let in_biome = self
            .landmarks
            .iter()
            .filter(|l| l.biome == self.current_biome)
            .count();
        let (nx, ny) = slots[in_biome % slots.len()];
        self.landmarks.push(PlacedLandmark {
            id: format!("lm_{}", &Uuid::new_v4().to_string()[..8]),
            kind,
            biome: self.current_biome,
            nx,
            ny,
        });
        let msg = format!(
            "在「{}」建成了「{}」（家园繁荣度 → {}）！",
            self.current_biome.label_zh(),
            kind.label_zh(),
            self.prosperity_score()
        );
        self.push_log(msg.clone());
        Ok(msg)
    }

    pub fn wave_at_peer(&mut self, peer_id: &str, comp: &mut CompanionState) -> Result<String, String> {
        let peer = self
            .peers
            .iter_mut()
            .find(|p| p.id == peer_id)
            .ok_or_else(|| "未找到该元宇宙伙伴".to_string())?;
        peer.friendship = peer.friendship.saturating_add(1);
        let name = peer.nickname.clone();
        let motto = peer.motto.clone();
        let fr = peer.friendship;
        comp.stardust = comp.stardust.saturating_add(3);
        let _ = comp.award_merit(CompanionAction::Idle, 4, GeneAxis::Explore, None);
        self.total_waves = self.total_waves.saturating_add(1);
        self.charge_resonance(8);
        let msg = format!(
            "向「{}」挥手打招呼（亲密度 Lv.{} · +3 星尘 · +4 XP）：「{}」",
            name, fr, motto
        );
        self.push_log(msg.clone());
        Ok(msg)
    }

    pub fn import_friend_passport(&mut self, code: &str, comp: &mut CompanionState) -> Result<String, String> {
        let pass = decode_metaverse_passport(code)?;
        let sp = get_species_by_id(pass.species_id);
        let pid = format!("friend_{}", pass.nickname);
        if let Some(ex) = self.peers.iter_mut().find(|p| p.id == pid) {
            ex.stage = pass.stage;
            ex.species_id = sp.id;
            ex.motto = pass.motto.clone();
            ex.prosperity = pass.prosperity;
            ex.home_biome = self.current_biome;
            let msg = format!("好友「{}」的元宇宙化身已刷新到当前广场！", ex.nickname);
            self.push_log(msg.clone());
            return Ok(msg);
        }
        let friend_idx = self.peers.len();
        let fx = 0.22 + ((friend_idx * 19) % 56) as f32 / 100.0;
        let fy = 0.34 + ((friend_idx * 23) % 42) as f32 / 100.0;
        self.peers.push(MetaversePeer {
            id: pid,
            nickname: pass.nickname.clone(),
            role_title: pass.role_title,
            family: pass.family,
            species_id: sp.id,
            stage: pass.stage,
            motto: pass.motto,
            home_biome: self.current_biome,
            prosperity: pass.prosperity,
            is_friend_import: true,
            friendship: 2,
            home_x: fx,
            home_y: fy,
        });
        comp.stardust = comp.stardust.saturating_add(10);
        self.charge_resonance(15);
        let msg = format!(
            "欢迎好友「{}」（{}）传送到你的元宇宙广场！（+10 星尘 · +15 共鸣）",
            pass.nickname, sp.name
        );
        self.push_log(msg.clone());
        Ok(msg)
    }

    pub fn harvest_daily_homestead(&mut self, comp: &mut CompanionState) -> Result<String, String> {
        let today = Local::now().format("%Y-%m-%d").to_string();
        if self.last_daily_harvest_date.as_deref() == Some(today.as_str()) {
            return Err("今日家园星尘红利已领取，明天再来收获吧！".into());
        }
        let yield_sd = self.daily_stardust_yield();
        comp.stardust = comp.stardust.saturating_add(yield_sd);
        self.last_daily_harvest_date = Some(today);
        self.charge_resonance(20);
        let msg = format!(
            "已收获家园星尘红利 +{} 星尘（繁荣度 {} · 共鸣 +20）！",
            yield_sd,
            self.prosperity_score()
        );
        self.push_log(msg.clone());
        Ok(msg)
    }

    pub fn strike_world_boss(
        &mut self,
        use_resonance_ult: bool,
        comp: &mut CompanionState,
    ) -> RaidStrikeResult {
        let stage_pwr = (comp.stage().index() as u32 + 1) * 28;
        let prosperity_pwr = self.prosperity_score() / 4;
        let party_pwr = (self.peers.len() as u32).min(8) * 14;
        let arcade_lm_bonus: u32 = self
            .landmarks
            .iter()
            .filter(|l| l.kind == LandmarkKind::RetroArcade)
            .count() as u32
            * 15;
        let mut dmg = 85 + stage_pwr + prosperity_pwr + party_pwr + arcade_lm_bonus;
        if self.current_biome == MetaverseBiome::NeonArcade {
            dmg = ((dmg as f32) * 1.2).round() as u32;
        }

        let is_ult = use_resonance_ult && self.resonance_energy >= 50;
        if is_ult {
            dmg = ((dmg as f32) * 2.6).round() as u32;
            self.resonance_energy = self.resonance_energy.saturating_sub(50);
        } else {
            self.charge_resonance(12);
        }

        self.boss.current_hp = self.boss.current_hp.saturating_sub(dmg);
        self.boss.total_damage_dealt = self.boss.total_damage_dealt.saturating_add(dmg as u64);

        let mut reward_stardust = if is_ult { 12 } else { 5 };
        let mut dropped_relic = None;
        let defeated = self.boss.current_hp == 0;
        if defeated {
            let cleared_name = self.boss.name.clone();
            let prev_total_damage = self.boss.total_damage_dealt;
            let next_tier = self.boss.tier + 1;
            reward_stardust += 80 + self.boss.tier * 15;
            let relic = pick_boss_relic(self.boss.tier);
            self.relics.insert(0, relic.clone());
            self.relics.truncate(24);
            dropped_relic = Some(relic.clone());
            let mut next_boss = WorldBossState::for_tier(next_tier);
            next_boss.total_damage_dealt = prev_total_damage;
            self.boss = next_boss;
            comp.stardust = comp.stardust.saturating_add(reward_stardust);
            let _ = comp.award_merit(
                CompanionAction::Celebrating,
                25,
                GeneAxis::Command,
                Some(&format!("元宇宙击败「{}」", cleared_name)),
            );
            let msg = format!(
                "🎉 击败「{}」！获得 +{} 星尘、+25 XP 与限定遗物「{}」（{}）！",
                cleared_name, reward_stardust, relic.name, relic.rarity
            );
            self.push_log(msg.clone());
            return RaidStrikeResult {
                damage: dmg,
                is_resonance_crit: is_ult,
                boss_defeated: true,
                reward_stardust,
                dropped_relic,
                summary: msg,
            };
        }

        comp.stardust = comp.stardust.saturating_add(reward_stardust);
        let _ = comp.award_merit(CompanionAction::Exploring, 6, GeneAxis::Command, None);
        let msg = if is_ult {
            format!(
                "★ 释放终极共鸣斩！对「{}」造成 {} 暴击伤害（剩余 HP {}/{} · +{} 星尘）",
                self.boss.name, dmg, self.boss.current_hp, self.boss.max_hp, reward_stardust
            )
        } else {
            format!(
                "⚡ 协同小队出击！对「{}」造成 {} 伤害（剩余 HP {}/{} · +{} 星尘）",
                self.boss.name, dmg, self.boss.current_hp, self.boss.max_hp, reward_stardust
            )
        };
        self.push_log(msg.clone());
        RaidStrikeResult {
            damage: dmg,
            is_resonance_crit: is_ult,
            boss_defeated: false,
            reward_stardust,
            dropped_relic,
            summary: msg,
        }
    }
}

fn pick_boss_relic(tier: u32) -> MetaverseRelic {
    let pool = [
        ("零 Bug 棱镜水晶", "史诗", "折射出完美绿灯单测的星穹晶体"),
        ("奥卡姆银刃徽章", "传说", "传闻一刀可斩去三层多余抽象的工匠圣物"),
        ("时空回滚怀表", "史诗", "随时能将失控分支无损还原的精巧齿轮"),
        ("星轨复利罗盘", "传说", "指向所有跨模型通用第一性真理的星盘"),
        ("绿意生命圣杯", "稀有", "盛满晨露与专注心流能量的草原遗物"),
    ];
    let (name, rarity, lore) = pool[(tier.saturating_sub(1) as usize) % pool.len()];
    MetaverseRelic {
        id: format!("rel_{}", &Uuid::new_v4().to_string()[..8]),
        name: name.into(),
        rarity: rarity.into(),
        lore: lore.into(),
        earned_at: Utc::now().to_rfc3339(),
    }
}
