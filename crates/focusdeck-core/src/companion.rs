//! Digital Egg Companion Engine (100% Pure Rust, Zero Extra LLM Tokens):
//! - 4 Starter Digital Eggs: EmberDragon, ZenCat, StarFox, IronGolem
//! - 8 Evolution Stages: Egg -> Hatchling -> Rookie -> Champion -> Ultimate -> Mega -> Ultra -> Ascended
//! - Real Engineering Merit XP + 4 Engineering Genes (Coding / Guard / Command / Explore)
//! - 9 Live 60fps Activity States wired directly to orchestrator events
//! - Bunny L0/L1/L2 Attention-Aware Gentle Nudges (never interrupts deep typing flow!)

use crate::pet_dex::{get_species_by_id, resolve_species, PetFamily, PetSpecies};
use crate::pet_ecosystem::{PetSkill, SnackItem, VisitorRecord};
use crate::pet_retention::{
    advance_adventure, evaluate_secret_recipes, HabitatDecor, PetAccessory, PetNature,
};
use chrono::{Local, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EggArchetype {
    /// 炽核蛋 · 极客龙 — 热血执行派
    EmberDragon,
    /// 静谧蛋 · 禅意灵猫 — 冷静护航派
    ZenCat,
    /// 星尘蛋 · 探索狐 — 机灵调研派
    StarFox,
    /// 玄铁蛋 · 守望傀儡 — 安全审计派
    IronGolem,
}

impl EggArchetype {
    pub fn all() -> [EggArchetype; 4] {
        [
            EggArchetype::EmberDragon,
            EggArchetype::ZenCat,
            EggArchetype::StarFox,
            EggArchetype::IronGolem,
        ]
    }

    pub fn egg_name(self) -> &'static str {
        match self {
            EggArchetype::EmberDragon => "炽核蛋",
            EggArchetype::ZenCat => "静谧蛋",
            EggArchetype::StarFox => "星尘蛋",
            EggArchetype::IronGolem => "玄铁蛋",
        }
    }

    pub fn creature_name(self) -> &'static str {
        match self {
            EggArchetype::EmberDragon => "极客龙",
            EggArchetype::ZenCat => "禅意灵猫",
            EggArchetype::StarFox => "探索狐",
            EggArchetype::IronGolem => "守望傀儡",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            EggArchetype::EmberDragon => "热血执行派 · 越写代码越兴奋",
            EggArchetype::ZenCat => "冷静护航派 · 守护心流与测试锁",
            EggArchetype::StarFox => "机灵调研派 · 专精识图与网页冲浪",
            EggArchetype::IronGolem => "安全审计派 · 誓死格挡高危红线",
        }
    }

    pub fn sample_quote(self) -> &'static str {
        match self {
            EggArchetype::EmberDragon => "「测试全绿！这波提交太丝滑了！」",
            EggArchetype::ZenCat => "「稳住心流，既有测试锁我帮你守着。」",
            EggArchetype::StarFox => "「刚从网页和截图挖出关键线索啦！」",
            EggArchetype::IronGolem => "「高危 rm -rf 已格挡，工作区零损伤。」",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvolutionStage {
    Egg,        // 0: 0..100
    Hatchling,  // 1: 100..400
    Rookie,     // 2: 400..1200
    Champion,   // 3: 1200..3000
    Ultimate,   // 4: 3000..7000
    Mega,       // 5: 7000..15000
    Ultra,      // 6: 15000..30000
    Ascended,   // 7: 30000+
}

impl EvolutionStage {
    pub fn all() -> [EvolutionStage; 8] {
        [
            EvolutionStage::Egg,
            EvolutionStage::Hatchling,
            EvolutionStage::Rookie,
            EvolutionStage::Champion,
            EvolutionStage::Ultimate,
            EvolutionStage::Mega,
            EvolutionStage::Ultra,
            EvolutionStage::Ascended,
        ]
    }

    pub fn index(self) -> usize {
        match self {
            EvolutionStage::Egg => 0,
            EvolutionStage::Hatchling => 1,
            EvolutionStage::Rookie => 2,
            EvolutionStage::Champion => 3,
            EvolutionStage::Ultimate => 4,
            EvolutionStage::Mega => 5,
            EvolutionStage::Ultra => 6,
            EvolutionStage::Ascended => 7,
        }
    }

    pub fn from_xp(xp: u64) -> Self {
        match xp {
            0..=99 => EvolutionStage::Egg,
            100..=399 => EvolutionStage::Hatchling,
            400..=1199 => EvolutionStage::Rookie,
            1200..=2999 => EvolutionStage::Champion,
            3000..=6999 => EvolutionStage::Ultimate,
            7000..=14999 => EvolutionStage::Mega,
            15000..=29999 => EvolutionStage::Ultra,
            _ => EvolutionStage::Ascended,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            EvolutionStage::Egg => "数码蛋期",
            EvolutionStage::Hatchling => "幼年期",
            EvolutionStage::Rookie => "成长期",
            EvolutionStage::Champion => "成熟期",
            EvolutionStage::Ultimate => "稳定期",
            EvolutionStage::Mega => "究极体",
            EvolutionStage::Ultra => "超极体",
            EvolutionStage::Ascended => "飞升体",
        }
    }

    pub fn threshold_range(self) -> (u64, u64) {
        match self {
            EvolutionStage::Egg => (0, 100),
            EvolutionStage::Hatchling => (100, 400),
            EvolutionStage::Rookie => (400, 1200),
            EvolutionStage::Champion => (1200, 3000),
            EvolutionStage::Ultimate => (3000, 7000),
            EvolutionStage::Mega => (7000, 15000),
            EvolutionStage::Ultra => (15000, 30000),
            EvolutionStage::Ascended => (30000, 30000),
        }
    }

    pub fn unlock_perk(self) -> &'static str {
        match self {
            EvolutionStage::Egg => "蛋壳发光呼吸，积累真实工程 XP 即可破壳",
            EvolutionStage::Hatchling => "破壳萌动，对你的指令和轻抚眨眼回应",
            EvolutionStage::Rookie => "解锁专属小道具与 9 种实时工具动作",
            EvolutionStage::Champion => "解锁并发伴星：后台每跑 1 个 Worker 浮现 1 颗伴星",
            EvolutionStage::Ultimate => "解锁数据星环与专注心流光晕",
            EvolutionStage::Mega => "究极完全形态 + 粒子拖尾与进化里程碑",
            EvolutionStage::Ultra => "双能量翼 + 4 维工程基因专属分支形态",
            EvolutionStage::Ascended => "金色飞升星云 + 解锁「传代新蛋」荣誉殿堂",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FloatingPetMode {
    /// 桌面右下角悬浮电子宠物（置顶无边框透明小窗，切到任何软件都在桌面右下角陪伴）
    #[default]
    DesktopCorner,
    /// 仅在 XyzCode 窗口右下角悬浮
    WindowCorner,
    /// 关闭悬浮电子宠物
    Off,
}

impl FloatingPetMode {
    pub fn all() -> [FloatingPetMode; 3] {
        [
            FloatingPetMode::DesktopCorner,
            FloatingPetMode::WindowCorner,
            FloatingPetMode::Off,
        ]
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            FloatingPetMode::DesktopCorner => "桌面右下角悬浮",
            FloatingPetMode::WindowCorner => "窗内右下角",
            FloatingPetMode::Off => "关闭悬浮",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            FloatingPetMode::DesktopCorner => "桌面悬浮",
            FloatingPetMode::WindowCorner => "窗内悬浮",
            FloatingPetMode::Off => "已关闭",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PetMotionTier {
    /// 安静：低频慢呼吸，零大幅跳跃（极简防打扰）
    Quiet,
    /// 正常：默认清晰物理动作语义（18px 也一眼能认状态）
    #[default]
    Normal,
    /// 活泼：更明快的节奏、弹跳与特效幅度
    Lively,
}

impl PetMotionTier {
    pub fn all() -> [PetMotionTier; 3] {
        [PetMotionTier::Quiet, PetMotionTier::Normal, PetMotionTier::Lively]
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            PetMotionTier::Quiet => "安静",
            PetMotionTier::Normal => "正常",
            PetMotionTier::Lively => "活泼",
        }
    }

    pub fn amplitude(self) -> f32 {
        match self {
            PetMotionTier::Quiet => 0.35,
            PetMotionTier::Normal => 1.0,
            PetMotionTier::Lively => 1.45,
        }
    }

    pub fn speed_scale(self) -> f32 {
        match self {
            PetMotionTier::Quiet => 0.55,
            PetMotionTier::Normal => 1.0,
            PetMotionTier::Lively => 1.30,
        }
    }
}

/// 13-State Physical Living Pet Motion Language (distinct rhythm & direction even at 18px without text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CompanionAction {
    #[default]
    Idle,
    Thinking,
    Searching,
    Coding,
    RunningShell,
    Delegating,
    WaitingSubtask,
    NeedsApproval,
    Exploring,
    Guarding,
    Compacting,
    Celebrating,
    Comforting,
    Sleeping,
}

impl CompanionAction {
    pub fn status_text(self) -> &'static str {
        match self {
            CompanionAction::Idle => "0-Token 轻呼吸陪伴中",
            CompanionAction::Thinking => "慢歪头深度思索中...",
            CompanionAction::Searching => "快速左右扫视检索线索...",
            CompanionAction::Coding => "高频点头敲代码改文件中...",
            CompanionAction::RunningShell => "沙盒执行命令推进中...",
            CompanionAction::Delegating => "正在向后台小队派发任务...",
            CompanionAction::WaitingSubtask => "轻点小脚等待后台子任务回传...",
            CompanionAction::NeedsApproval => "连跳两下提醒：有 L2 卡片等你拍板！",
            CompanionAction::Exploring => "举镜识图与网页巡检中...",
            CompanionAction::Guarding => "展开护盾格挡高危操作！",
            CompanionAction::Compacting => "后台无感整理与换段记忆中...",
            CompanionAction::Celebrating => "验真通过！旋转撒花庆祝！",
            CompanionAction::Comforting => "遇到卡点别急，陪你摇头换路破局",
            CompanionAction::Sleeping => "深睡慢呼吸中（偶尔偷偷睁一只眼）",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneAxis {
    Coding,
    Guard,
    Command,
    Explore,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngineeringGenes {
    pub coding: u64,
    pub guard: u64,
    pub command: u64,
    pub explore: u64,
}

impl EngineeringGenes {
    pub fn dominant_branch(&self) -> &'static str {
        let max_v = self.coding.max(self.guard).max(self.command).max(self.explore);
        if max_v == 0 {
            return "均衡初生";
        }
        if self.guard == max_v {
            "圣盾架构分支"
        } else if self.command == max_v {
            "群星统御分支"
        } else if self.explore == max_v {
            "全视先知分支"
        } else {
            "极速匠心分支"
        }
    }

    pub fn add(&mut self, axis: GeneAxis, amount: u64) {
        match axis {
            GeneAxis::Coding => self.coding += amount,
            GeneAxis::Guard => self.guard += amount,
            GeneAxis::Command => self.command += amount,
            GeneAxis::Explore => self.explore += amount,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanionState {
    pub adopted: bool,
    pub dismissed_onboarding: bool,
    pub archetype: EggArchetype,
    #[serde(default = "default_family")]
    pub family: PetFamily,
    #[serde(default)]
    pub hatched: bool,
    #[serde(default = "default_species_id")]
    pub species_id: u16,
    #[serde(default)]
    pub unlocked_species: Vec<u16>,
    pub nickname: String,
    pub xp: u64,
    pub interactions: u64,
    pub tasks_accepted: u64,
    pub guardrails_blocked: u64,
    pub compactions_done: u64,
    pub genes: EngineeringGenes,
    pub visible: bool,
    pub minimized: bool,
    pub muted: bool,
    pub generation: u32,
    pub hall_of_fame: Vec<String>,
    pub diary: Vec<String>,
    #[serde(default)]
    pub nature: PetNature,
    #[serde(default)]
    pub stardust: u32,
    #[serde(default)]
    pub pending_chests: u32,
    #[serde(default)]
    pub unlocked_decors: Vec<HabitatDecor>,
    #[serde(default)]
    pub equipped_decors: Vec<HabitatDecor>,
    #[serde(default)]
    pub unlocked_accessories: Vec<PetAccessory>,
    #[serde(default)]
    pub equipped_accessory: Option<PetAccessory>,
    #[serde(default)]
    pub shiny_species: Vec<u16>,
    #[serde(default)]
    pub unlocked_recipes: Vec<String>,
    #[serde(default)]
    pub adventure_progress: u8,
    #[serde(default)]
    pub adventures_completed: u32,
    #[serde(default)]
    pub souvenirs: Vec<String>,
    #[serde(default)]
    pub postcards: Vec<String>,
    #[serde(default)]
    pub focus_sessions_done: u32,
    #[serde(default)]
    pub jogress_count: u32,
    #[serde(default)]
    pub bank_uses_count: u32,
    #[serde(default)]
    pub oracle_combos_count: u32,
    #[serde(default)]
    pub warm_reunions: u32,
    // --- Ecosystem v2 (Visitors, 3-Pet Pasture, Chroma Breeding, Git Feast, Skills, Dailies) ---
    #[serde(default)]
    pub active_snack: Option<SnackItem>,
    #[serde(default)]
    pub snack_uses_left: u8,
    #[serde(default)]
    pub visitors: Vec<VisitorRecord>,
    #[serde(default)]
    pub current_visitor_id: Option<u16>,
    #[serde(default)]
    pub pasture_roster: Vec<u16>,
    #[serde(default)]
    pub chroma_species: Vec<u16>,
    #[serde(default)]
    pub chroma_xp_boost: bool,
    #[serde(default)]
    pub last_fed_commit_hash: Option<String>,
    #[serde(default)]
    pub git_commits_fed: u32,
    #[serde(default)]
    pub unlocked_skills: Vec<PetSkill>,
    #[serde(default)]
    pub daily_date: String,
    #[serde(default)]
    pub daily_commit: bool,
    #[serde(default)]
    pub daily_bank: bool,
    #[serde(default)]
    pub daily_focus: bool,
    #[serde(default)]
    pub daily_reward_claimed: bool,
    #[serde(default)]
    pub milestones_claimed: Vec<String>,
    #[serde(default)]
    pub ball_best_bounces: u32,
    #[serde(default)]
    pub motion_tier: PetMotionTier,
    #[serde(default)]
    pub floating_mode: FloatingPetMode,
    /// v2.3: Zero-guilt positive mood (40..=100; >= 90 triggers "+20% 心流共鸣" XP/stardust bonus!).
    #[serde(default = "default_mood")]
    pub mood: u8,
    /// v2.3: User-customized pet catchphrase / focus motto shown in tooltips & desktop bubbles.
    #[serde(default)]
    pub catchphrase: String,
    /// v2.3: Unlocked engineering milestone achievement badge IDs.
    #[serde(default)]
    pub achievements: Vec<String>,
    /// v2.3: Total daily geek riddles solved with companion.
    #[serde(default)]
    pub quiz_solved: u32,
    pub created_at: String,
    pub updated_at: String,
}

fn default_mood() -> u8 {
    85
}

fn default_family() -> PetFamily {
    PetFamily::Ember
}

fn default_species_id() -> u16 {
    1
}

impl Default for CompanionState {
    fn default() -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            adopted: false,
            dismissed_onboarding: false,
            archetype: EggArchetype::EmberDragon,
            family: PetFamily::Ember,
            hatched: false,
            species_id: 1,
            unlocked_species: vec![1],
            nickname: "炽焰龙蛋".into(),
            xp: 0,
            interactions: 0,
            tasks_accepted: 0,
            guardrails_blocked: 0,
            compactions_done: 0,
            genes: EngineeringGenes::default(),
            visible: true,
            minimized: false,
            muted: false,
            generation: 1,
            hall_of_fame: vec![],
            diary: vec!["一枚温热的数码蛋静静等待破壳孵化。".into()],
            nature: PetNature::Craftsman,
            stardust: 40,
            pending_chests: 1,
            unlocked_decors: vec![HabitatDecor::WarmLamp],
            equipped_decors: vec![HabitatDecor::WarmLamp],
            unlocked_accessories: vec![],
            equipped_accessory: None,
            shiny_species: vec![],
            unlocked_recipes: vec![],
            adventure_progress: 0,
            adventures_completed: 0,
            souvenirs: vec![],
            postcards: vec![],
            focus_sessions_done: 0,
            jogress_count: 0,
            bank_uses_count: 0,
            oracle_combos_count: 0,
            warm_reunions: 0,
            active_snack: None,
            snack_uses_left: 0,
            visitors: vec![],
            current_visitor_id: None,
            pasture_roster: vec![],
            chroma_species: vec![],
            chroma_xp_boost: false,
            last_fed_commit_hash: None,
            git_commits_fed: 0,
            unlocked_skills: vec![],
            daily_date: String::new(),
            daily_commit: false,
            daily_bank: false,
            daily_focus: false,
            daily_reward_claimed: false,
            milestones_claimed: vec![],
            ball_best_bounces: 0,
            motion_tier: PetMotionTier::Normal,
            floating_mode: FloatingPetMode::DesktopCorner,
            mood: 85,
            catchphrase: String::new(),
            achievements: vec![],
            quiz_solved: 0,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

impl CompanionState {
    pub fn stage(&self) -> EvolutionStage {
        EvolutionStage::from_xp(self.xp)
    }

    /// v2.3: Companion bond level (Lv.1..=99) derived from interactions, focus sessions, and tasks.
    pub fn bond_level(&self) -> u32 {
        let pts = self.interactions
            + (self.focus_sessions_done as u64) * 8
            + self.tasks_accepted * 4
            + (self.quiz_solved as u64) * 5;
        ((pts / 12) + 1).clamp(1, 99) as u32
    }

    pub fn mood_label(&self) -> &'static str {
        match self.mood {
            90..=100 => "神采奕奕 (+20% 心流加成)",
            70..=89 => "心情愉悦",
            55..=69 => "安静陪伴",
            _ => "略微犯困 (轻抚回满)",
        }
    }

    pub fn flow_resonance_active(&self) -> bool {
        self.mood >= 90
    }

    pub fn boost_mood(&mut self, delta: u8) {
        self.mood = self.mood.saturating_add(delta).clamp(40, 100);
    }

    pub fn current_species(&self) -> PetSpecies {
        let sp = resolve_species(self.family, self.stage(), &self.genes);
        if self.species_id >= 1 && self.species_id <= 240 {
            let saved = get_species_by_id(self.species_id);
            if saved.family == self.family && saved.stage == self.stage() {
                return saved;
            }
        }
        sp
    }

    pub fn unlock_species(&mut self, id: u16) {
        if !self.unlocked_species.contains(&id) {
            self.unlocked_species.push(id);
            self.unlocked_species.sort_unstable();
        }
    }

    pub fn ready_to_hatch(&self) -> bool {
        self.adopted && !self.hatched && self.xp >= 100
    }

    /// Hatches the egg into a Stage 1 living pet from the 240-species tree!
    pub fn hatch_into_pet(&mut self, force_incubator: bool) -> Result<PetSpecies, String> {
        if !self.adopted {
            return Err("请先选择一枚数码蛋".into());
        }
        if self.hatched && self.stage() > EvolutionStage::Egg {
            return Ok(self.current_species());
        }
        if !force_incubator && self.xp < 100 {
            return Err(format!("还差 {} XP 才能自然破壳，也可以点击「立即孵化」直接破壳！", 100 - self.xp));
        }
        if self.xp < 100 {
            self.xp = 100;
        }
        self.hatched = true;
        self.nature = PetNature::roll_for_hatch(self.family, Local::now().hour());
        let sp = resolve_species(self.family, EvolutionStage::Hatchling, &self.genes);
        self.species_id = sp.id;
        self.unlock_species(sp.id);
        self.stardust = self.stardust.saturating_add(25);
        self.pending_chests = self.pending_chests.saturating_add(1);
        if self.nickname.ends_with('蛋') || self.nickname.trim().is_empty() {
            self.nickname = sp.name.clone();
        }
        self.push_diary(format!(
            "破壳孵化成功！诞生了 #{:03}「{}」({} · {} · {})",
            sp.id, sp.name, sp.title, self.stage().label(), self.nature.label()
        ));
        let _ = evaluate_secret_recipes(self, Local::now().hour());
        self.updated_at = Utc::now().to_rfc3339();
        Ok(sp)
    }

    /// Progress `[0.0, 1.0]` within the current evolution stage.
    pub fn stage_progress(&self) -> f32 {
        let st = self.stage();
        if st == EvolutionStage::Ascended {
            return 1.0;
        }
        let (lo, hi) = st.threshold_range();
        let span = (hi - lo).max(1) as f32;
        ((self.xp.saturating_sub(lo)) as f32 / span).clamp(0.0, 1.0)
    }

    pub fn display_name(&self) -> String {
        if !self.nickname.trim().is_empty() {
            self.nickname.trim().to_string()
        } else {
            self.current_species().name
        }
    }

    pub fn push_diary(&mut self, entry: impl Into<String>) {
        let ts = Local::now().format("%m-%d %H:%M");
        self.diary.insert(0, format!("[{}] {}", ts, entry.into()));
        self.diary.truncate(12);
    }

    /// Awards real engineering XP, updates genes, and returns `(evolved, emotional_bubble_line)`.
    pub fn award_merit(
        &mut self,
        action: CompanionAction,
        delta_xp: u64,
        gene: GeneAxis,
        detail: Option<&str>,
    ) -> (bool, String) {
        let prev_stage = self.stage();
        let mut eff_xp = if self.chroma_xp_boost {
            delta_xp.saturating_add((delta_xp * 15) / 100)
        } else {
            delta_xp
        };
        // Honor "+20% 心流共鸣" bonus when mood >= 90!
        if self.flow_resonance_active() && eff_xp > 0 {
            eff_xp = eff_xp.saturating_add((eff_xp * 20).div_ceil(100));
        }
        self.xp = self.xp.saturating_add(eff_xp);
        self.interactions += 1;
        self.genes.add(gene, eff_xp.max(1));
        // Passive Stardust + Code-World Adventure progression (zero-interruption retention loop)
        let mut dust_gain = ((delta_xp / 4).max(1)).min(20) as u32;
        if self.flow_resonance_active() {
            dust_gain = dust_gain.saturating_add((dust_gain * 20).div_ceil(100));
        }
        self.stardust = self.stardust.saturating_add(dust_gain);
        let adv_step = match action {
            CompanionAction::Celebrating => 25,
            CompanionAction::Coding | CompanionAction::RunningShell => 12,
            CompanionAction::Guarding | CompanionAction::Compacting => 15,
            CompanionAction::Exploring => 18,
            _ => 4,
        };
        let _ = advance_adventure(self, adv_step);
        match action {
            CompanionAction::Celebrating => self.tasks_accepted += 1,
            CompanionAction::Guarding => self.guardrails_blocked += 1,
            CompanionAction::Compacting => self.compactions_done += 1,
            _ => {}
        }
        self.updated_at = Utc::now().to_rfc3339();

        let next_stage = self.stage();
        let evolved = next_stage > prev_stage;
        if evolved {
            let just_hatched = prev_stage == EvolutionStage::Egg && next_stage >= EvolutionStage::Hatchling;
            if next_stage >= EvolutionStage::Hatchling {
                self.hatched = true;
            }
            if just_hatched {
                self.nature = PetNature::roll_for_hatch(self.family, Local::now().hour());
            }
            let sp = resolve_species(self.family, next_stage, &self.genes);
            self.species_id = sp.id;
            self.unlock_species(sp.id);
            self.pending_chests = self.pending_chests.saturating_add(1);
            if just_hatched && (self.nickname.ends_with('蛋') || self.nickname.trim().is_empty()) {
                self.nickname = sp.name.clone();
            }
            let msg = if just_hatched {
                format!("破壳诞生！#{:03}「{}」({} · {})", sp.id, sp.name, next_stage.label(), self.nature.label())
            } else {
                format!(
                    "{} 进化为 #{:03}「{}」({} · {})",
                    self.display_name(),
                    sp.id,
                    sp.name,
                    next_stage.label(),
                    sp.title
                )
            };
            self.push_diary(msg.clone());
            let _ = evaluate_secret_recipes(self, Local::now().hour());
            return (true, msg);
        }

        let _ = evaluate_secret_recipes(self, Local::now().hour());

        if let Some(d) = detail {
            if matches!(action, CompanionAction::Guarding | CompanionAction::Celebrating) {
                self.push_diary(d.to_string());
            }
        }
        (false, self.emotional_line(action, delta_xp))
    }

    pub fn emotional_line(&self, action: CompanionAction, delta_xp: u64) -> String {
        let xp_tag = if delta_xp > 0 { format!(" +{}XP", delta_xp) } else { String::new() };
        match (self.family, action) {
            (PetFamily::Ember, CompanionAction::Coding) => format!("干脆利落，这波改动已经稳稳落盘{}", xp_tag),
            (PetFamily::Ember, CompanionAction::Celebrating) => format!("一次验真全绿，配合真顺手！{}", xp_tag),
            (PetFamily::Frost, CompanionAction::Coding) => format!("思路清晰，代码安静落位{}", xp_tag),
            (PetFamily::Frost, CompanionAction::Guarding) => format!("已替你拦截这处异常变更{}", xp_tag),
            (PetFamily::Verdant, CompanionAction::Compacting) => format!("已轻轻梳理完上下文，继续专注吧{}", xp_tag),
            (PetFamily::Astral, CompanionAction::Exploring) => format!("顺着线索把关键信息带回来了{}", xp_tag),
            (PetFamily::Iron, CompanionAction::Guarding) => format!("红线与测试锁正常，工作区安全{}", xp_tag),
            (PetFamily::Iron, CompanionAction::RunningShell) => format!("沙盒命令安全执行完毕{}", xp_tag),
            (PetFamily::Volt, CompanionAction::RunningShell) => format!("并行命令全速跑完！{}", xp_tag),
            (PetFamily::Tide, CompanionAction::Celebrating) => format!("行云流水，这轮交付很顺滑{}", xp_tag),
            (PetFamily::Terra, CompanionAction::Celebrating) => format!("稳扎稳打，零回归收尾{}", xp_tag),
            (PetFamily::Shade, CompanionAction::Exploring) => format!("暗处边界问题已查明{}", xp_tag),
            (PetFamily::Dawn, CompanionAction::Celebrating) => format!("状态很棒，又推进了一大步！{}", xp_tag),
            (_, CompanionAction::Thinking) => "正在陪你一起梳理方案...".into(),
            (_, CompanionAction::Searching) => "正在左右快扫检索关键线索...".into(),
            (_, CompanionAction::Coding) => format!("文件已更新落盘{}", xp_tag),
            (_, CompanionAction::RunningShell) => format!("命令安全执行完成{}", xp_tag),
            (_, CompanionAction::Delegating) => "已把子任务飞递给后台隔离小队！".into(),
            (_, CompanionAction::WaitingSubtask) => "轻点小脚，正等你后台子任务回传～".into(),
            (_, CompanionAction::NeedsApproval) => "有新的 L2 交付卡验真就绪，等你拍板！".into(),
            (_, CompanionAction::Exploring) => format!("检索与视觉信息已带回{}", xp_tag),
            (_, CompanionAction::Compacting) => format!("上下文已完成整理，轻装继续{}", xp_tag),
            (_, CompanionAction::Guarding) => format!("已为你拦截高风险操作{}", xp_tag),
            (_, CompanionAction::Celebrating) => format!("验收通过，这一步很漂亮！{}", xp_tag),
            (_, CompanionAction::Comforting) => "遇到卡点也没关系，换个思路再试一次".into(),
            (_, CompanionAction::Sleeping) => "呼呼小憩中，有事随时叫我醒来～".into(),
            (_, CompanionAction::Idle) => self.pet_greeting(),
        }
    }

    pub fn pet_greeting(&self) -> String {
        if !self.hatched && self.stage() == EvolutionStage::Egg {
            let need = 100u64.saturating_sub(self.xp);
            return format!("蛋壳暖呼呼的，再攒 {} XP 或点击「孵化」就能破壳见你啦", need);
        }
        let name = self.display_name();
        match self.family {
            PetFamily::Ember => format!("{}随时待命，下一块改哪儿？", name),
            PetFamily::Frost => format!("{}在旁静静守着，安心写代码吧", name),
            PetFamily::Verdant => format!("{}陪你保持节奏，不慌不忙", name),
            PetFamily::Astral => format!("{}正盯着上下文脉络，有灵感随时记下", name),
            PetFamily::Iron => format!("{}护栏在线，测试和工作区都稳妥", name),
            PetFamily::Volt => format!("{}充满电了，随时可以提速并行", name),
            PetFamily::Tide => format!("{}在这里，顺着心流往下推就好", name),
            PetFamily::Terra => format!("{}陪你把每一步改得扎扎实实", name),
            PetFamily::Shade => format!("{}已帮你留意边界和潜在坑点", name),
            PetFamily::Dawn => format!("今天也一起顺顺利利收工吧 — {}", name),
        }
    }

    /// Stage 7 Ascended Prestige: honors the Ascended partner in Hall of Fame and starts a new generation egg!
    pub fn ascend_new_generation(&mut self, next_archetype: EggArchetype, next_nickname: String) -> Result<(), String> {
        let next_family = match next_archetype {
            EggArchetype::EmberDragon => PetFamily::Ember,
            EggArchetype::ZenCat => PetFamily::Frost,
            EggArchetype::StarFox => PetFamily::Astral,
            EggArchetype::IronGolem => PetFamily::Iron,
        };
        self.ascend_new_family(next_family, next_archetype, next_nickname)
    }

    pub fn ascend_new_family(
        &mut self,
        next_family: PetFamily,
        next_archetype: EggArchetype,
        next_nickname: String,
    ) -> Result<(), String> {
        if self.stage() != EvolutionStage::Ascended {
            return Err("达到「飞升体」(30,000 XP) 后即可开启二周目传代新蛋".into());
        }
        let sp = self.current_species();
        let record = format!(
            "第{}代 · {} · #{:03} {} ({} · {} XP)",
            self.generation,
            self.display_name(),
            sp.id,
            sp.name,
            self.genes.dominant_branch(),
            self.xp
        );
        self.hall_of_fame.insert(0, record.clone());
        self.generation += 1;
        self.family = next_family;
        self.archetype = next_archetype;
        self.hatched = false;
        let egg_sp = resolve_species(next_family, EvolutionStage::Egg, &EngineeringGenes::default());
        self.species_id = egg_sp.id;
        self.unlock_species(egg_sp.id);
        self.nickname = if next_nickname.trim().is_empty() {
            egg_sp.name.clone()
        } else {
            next_nickname.trim().to_string()
        };
        self.xp = 0;
        self.genes = EngineeringGenes::default();
        self.push_diary(format!("荣登飞升殿堂：{}，开启第 {} 代新蛋！", record, self.generation));
        self.updated_at = Utc::now().to_rfc3339();
        Ok(())
    }
}

/// Real-time 60fps 2D physics bouncing ball toy for 5-second micro-breaks!
#[derive(Debug, Clone)]
pub struct BallToyState {
    pub active: bool,
    pub x: f32, // normalized 0.0..1.0 inside arena
    pub y: f32, // normalized 0.0..1.0 (1.0 = floor)
    pub vx: f32,
    pub vy: f32,
    pub pet_x: f32,
    pub bounces: u32,
    pub last_tick: Instant,
}

impl Default for BallToyState {
    fn default() -> Self {
        Self {
            active: false,
            x: 0.5,
            y: 0.25,
            vx: 0.42,
            vy: -0.15,
            pet_x: 0.5,
            bounces: 0,
            last_tick: Instant::now(),
        }
    }
}

impl BallToyState {
    pub fn toss(&mut self, from_x: f32) {
        self.active = true;
        self.x = from_x.clamp(0.12, 0.88);
        self.y = 0.20;
        self.vx = if self.x < 0.5 { 0.48 } else { -0.48 };
        self.vy = -0.35;
        self.bounces = 0;
        self.last_tick = Instant::now();
    }

    /// Advances 2D gravity, elastic walls, and pet chasing/heading the ball! Returns `Some(bounces)` on each header.
    pub fn step(&mut self) -> Option<u32> {
        if !self.active {
            return None;
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().clamp(0.001, 0.05);
        self.last_tick = now;

        self.vy += 1.45 * dt; // gentle gravity
        self.x += self.vx * dt;
        self.y += self.vy * dt;

        // Elastic side walls
        if self.x < 0.08 {
            self.x = 0.08;
            self.vx = self.vx.abs() * 0.92;
        } else if self.x > 0.92 {
            self.x = 0.92;
            self.vx = -self.vx.abs() * 0.92;
        }

        // Pet chases ball smoothly along the floor
        let dx = self.x - self.pet_x;
        self.pet_x += dx.clamp(-0.95 * dt, 0.95 * dt);

        let mut headed = None;
        // Pet heads the ball up when ball descends near pet!
        if self.y >= 0.72 && self.vy > 0.0 && (self.x - self.pet_x).abs() < 0.16 {
            self.y = 0.72;
            self.vy = -0.92 - (self.bounces.min(5) as f32) * 0.03;
            self.vx = ((self.x - self.pet_x) * 3.2 + if self.vx >= 0.0 { 0.18 } else { -0.18 }).clamp(-0.75, 0.75);
            self.bounces += 1;
            headed = Some(self.bounces);
        } else if self.y >= 0.92 {
            // Floor bounce with damping
            self.y = 0.92;
            self.vy = -self.vy.abs() * 0.68;
            self.vx *= 0.88;
            if self.vy.abs() < 0.12 {
                self.active = false;
            }
        }
        headed
    }
}

/// Live in-memory 60fps animation & Bunny attention-nudge runtime (never serialized to disk).
#[derive(Debug, Clone)]
pub struct CompanionRuntime {
    pub action: CompanionAction,
    pub action_until: Instant,
    pub bubble: Option<String>,
    pub bubble_until: Instant,
    pub last_xp_pop: Option<(u64, Instant)>,
    pub heart_pop_until: Option<Instant>,
    pub evolve_flash_until: Option<Instant>,
    pub session_started: Instant,
    pub last_nudge_at: Instant,
    /// Zero-token Focus Companion Pomodoro timer (auto-equips headphones & silences L1 nudges while active)
    pub focus_timer_end: Option<Instant>,
    pub focus_timer_mins: u32,
    pub ball: BallToyState,
}

impl Default for CompanionRuntime {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            action: CompanionAction::Idle,
            action_until: now,
            bubble: None,
            bubble_until: now,
            last_xp_pop: None,
            heart_pop_until: None,
            evolve_flash_until: None,
            session_started: now,
            last_nudge_at: now,
            focus_timer_end: None,
            focus_timer_mins: 25,
            ball: BallToyState::default(),
        }
    }
}

impl CompanionRuntime {
    pub fn focus_remaining_secs(&self) -> Option<u64> {
        let end = self.focus_timer_end?;
        let now = Instant::now();
        if now >= end {
            Some(0)
        } else {
            Some(end.duration_since(now).as_secs())
        }
    }
    pub fn trigger_action(
        &mut self,
        action: CompanionAction,
        bubble: Option<String>,
        xp_delta: u64,
        evolved: bool,
        hold_secs: u64,
    ) {
        let now = Instant::now();
        self.action = action;
        self.action_until = now + Duration::from_secs(hold_secs.max(3));
        if let Some(b) = bubble {
            self.bubble = Some(b);
            self.bubble_until = now + Duration::from_secs(if evolved { 12 } else { 7 });
        }
        if xp_delta > 0 {
            self.last_xp_pop = Some((xp_delta, now + Duration::from_secs(3)));
        }
        if evolved {
            self.evolve_flash_until = Some(now + Duration::from_secs(6));
        }
    }

    pub fn current_action(&self, is_busy: bool) -> CompanionAction {
        if Instant::now() < self.action_until {
            self.action
        } else if is_busy {
            CompanionAction::Thinking
        } else {
            CompanionAction::Idle
        }
    }

    pub fn current_bubble(&self) -> Option<&str> {
        if Instant::now() < self.bubble_until {
            self.bubble.as_deref()
        } else {
            None
        }
    }

    /// Bunny L0/L1/L2 Attention-Aware Nudge Scheduler:
    /// Never interrupts active model busy/typing; gently surfaces high-value reminders at natural pauses.
    pub fn maybe_attention_nudge(
        &mut self,
        state: &CompanionState,
        is_busy: bool,
        unread_l2_count: usize,
        waterline_ratio: f64,
    ) -> Option<String> {
        if state.muted || !state.adopted || is_busy || self.focus_timer_end.is_some() {
            return None;
        }
        let now = Instant::now();
        // Minimum 12-minute cooldown between proactive nudges so it NEVER feels nagging
        if now.duration_since(self.last_nudge_at) < Duration::from_secs(12 * 60) {
            return None;
        }
        let focus_mins = now.duration_since(self.session_started).as_secs() / 60;
        let hour = Local::now().hour();

        let msg = if unread_l2_count > 0 {
            Some(format!(
                "主线有 {} 张 L2 交付卡验真就绪，抽 30 秒拍板就能收网啦～",
                unread_l2_count
            ))
        } else if waterline_ratio >= 0.55 {
            Some("上下文快到 0.60E 软压线啦，稍后我会在后台无感换段，完全不卡你！".into())
        } else if focus_mins >= 50 {
            Some(format!(
                "已连续专注 {} 分钟啦！趁间隙喝口水、远眺 20 秒护护眼吧～",
                focus_mins
            ))
        } else if hour >= 23 || hour < 5 {
            Some("夜深啦，高危护栏我替你盯着，收尾完记得早点休息哦～".into())
        } else {
            None
        };

        if let Some(ref m) = msg {
            self.last_nudge_at = now;
            self.bubble = Some(m.clone());
            self.bubble_until = now + Duration::from_secs(9);
        }
        msg
    }
}
