//! XyzCode Command-Aware Pet Stance & High-Stickiness Retention Engine (100% Pure Rust).
//!
//! Gives the Digital Egg / Evolved Pet a living personality that:
//! 1. Reacts in <0.5ms (0 LLM tokens) to every user prompt or terminal command with tailored
//!    attitudes based on the pet's `PetNature` (6 personalities x 11 command stances).
//! 2. Tracks guilt-free daily Streaks (with automatic Freeze Shields so 1 missed day never wipes progress).
//! 3. Runs Daily 3 Organic Micro-Quests that complete naturally during real work and drop a Daily Bonus Chest.
//! 4. Persists a Recent Stance Echo Log so users can tap "回应宠物" to build Bond & Mood.

use crate::companion::CompanionAction;
use crate::pet_retention::PetNature;
use chrono::{Local, NaiveDate, Timelike, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandStanceKind {
    HighRiskGuard,
    DebugHunt,
    RefactorPrune,
    LearningCuriosity,
    ReviewAudit,
    BatchScale,
    CreativeBuild,
    PraiseBond,
    FatigueCare,
    LateNightCompanion,
    DailyCheer,
}

impl CommandStanceKind {
    pub fn badge_zh(self) -> &'static str {
        match self {
            Self::HighRiskGuard => "护主警戒",
            Self::DebugHunt => "抓虫侦探",
            Self::RefactorPrune => "删码狂喜",
            Self::LearningCuriosity => "费曼伴学",
            Self::ReviewAudit => "独立裁判",
            Self::BatchScale => "小样先行",
            Self::CreativeBuild => "造物共鸣",
            Self::PraiseBond => "默契贴贴",
            Self::FatigueCare => "暖心贴贴",
            Self::LateNightCompanion => "深夜值守",
            Self::DailyCheer => "活力跟进",
        }
    }

    pub fn action(self) -> CompanionAction {
        match self {
            Self::HighRiskGuard => CompanionAction::Guarding,
            Self::DebugHunt => CompanionAction::Searching,
            Self::RefactorPrune => CompanionAction::Compacting,
            Self::LearningCuriosity => CompanionAction::Thinking,
            Self::ReviewAudit => CompanionAction::Guarding,
            Self::BatchScale => CompanionAction::Exploring,
            Self::CreativeBuild => CompanionAction::Coding,
            Self::PraiseBond => CompanionAction::Celebrating,
            Self::FatigueCare => CompanionAction::Comforting,
            Self::LateNightCompanion => CompanionAction::Comforting,
            Self::DailyCheer => CompanionAction::Coding,
        }
    }
}

/// Concrete expressive reaction emitted whenever the user issues a chat or terminal command.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetCommandReaction {
    pub kind: CommandStanceKind,
    pub stance_badge: String,
    pub action: CompanionAction,
    pub speech: String,
    pub prompt_snippet: String,
    pub heart_pop: bool,
    pub xp_bonus: u64,
    pub stardust_bonus: u32,
    pub mood_delta: i32,
    pub created_at: String,
}

/// Classifies any user prompt or shell command and crafts a nature-personalized pet stance.
pub fn evaluate_command_reaction(
    raw_input: &str,
    nature: PetNature,
    nickname: &str,
    catchphrase: &str,
    local_hour: u8,
) -> PetCommandReaction {
    let trimmed = raw_input.trim();
    let lower = trimmed.to_lowercase();

    let kind = if contains_any(
        &lower,
        &[
            "rm -rf", "drop table", "drop database", "push --force", "push -f", "reset --hard",
            "删库", "删表", "清空数据", "强推", "生产上线", "format ",
        ],
    ) {
        CommandStanceKind::HighRiskGuard
    } else if contains_any(
        &lower,
        &[
            "好累", "头疼", "太困", "加班", "烦死了", "写不动", "崩溃了", "不想干了", "疲惫",
        ],
    ) {
        CommandStanceKind::FatigueCare
    } else if contains_any(
        &lower,
        &[
            "谢谢", "太棒", "搞定", "完美", "牛逼", "厉害", "真香", "干得漂亮", "nice", "awesome", "thanks",
        ],
    ) {
        CommandStanceKind::PraiseBond
    } else if contains_any(
        &lower,
        &[
            "报错", "panic", "bug", "error", "失败", "排查", "不生效", "timeout", "异常", "修一下", "卡住",
        ],
    ) {
        CommandStanceKind::DebugHunt
    } else if contains_any(
        &lower,
        &[
            "重构", "精简", "奥卡姆", "瘦身", "删掉", "去臃肿", "清理冗余", "refactor", "clean up",
        ],
    ) {
        CommandStanceKind::RefactorPrune
    } else if contains_any(
        &lower,
        &[
            "解释", "原理", "看不懂", "费曼", "学习", "为什么这样", "怎么理解", "教我", "explain", "learn",
        ],
    ) {
        CommandStanceKind::LearningCuriosity
    } else if contains_any(
        &lower,
        &[
            "审阅", "review", "盲审", "交叉验证", "安全检查", "单测", "测试", "查缺补漏", "验收",
        ],
    ) {
        CommandStanceKind::ReviewAudit
    } else if contains_any(
        &lower,
        &[
            "批量", "全部修改", "全部生成", "重跑全部", "跑评测", "mvp", "batch",
        ],
    ) {
        CommandStanceKind::BatchScale
    } else if contains_any(
        &lower,
        &[
            "设计", "界面", "动画", "元宇宙", "新功能", "宠物", "配色", "排版", "ui", "logo",
        ],
    ) {
        CommandStanceKind::CreativeBuild
    } else if local_hour < 5 || local_hour >= 23 {
        CommandStanceKind::LateNightCompanion
    } else {
        CommandStanceKind::DailyCheer
    };

    let base_line = craft_nature_speech(kind, nature, nickname);
    let speech = if !catchphrase.trim().is_empty() && matches!(kind, CommandStanceKind::PraiseBond | CommandStanceKind::CreativeBuild) {
        format!("{} 「{}」", base_line, catchphrase.trim())
    } else {
        base_line
    };

    let (xp_bonus, stardust_bonus, mood_delta, heart_pop) = match kind {
        CommandStanceKind::HighRiskGuard => (6, 4, 2, false),
        CommandStanceKind::PraiseBond => (8, 6, 8, true),
        CommandStanceKind::RefactorPrune => (7, 5, 5, true),
        CommandStanceKind::FatigueCare => (4, 3, 6, true),
        CommandStanceKind::DebugHunt | CommandStanceKind::ReviewAudit => (5, 3, 2, false),
        _ => (4, 2, 2, false),
    };

    let snippet: String = trimmed.chars().take(28).collect();
    PetCommandReaction {
        kind,
        stance_badge: kind.badge_zh().into(),
        action: kind.action(),
        speech,
        prompt_snippet: if snippet.is_empty() { "日常指令".into() } else { snippet },
        heart_pop,
        xp_bonus,
        stardust_bonus,
        mood_delta,
        created_at: Utc::now().to_rfc3339(),
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

fn craft_nature_speech(kind: CommandStanceKind, nature: PetNature, nick: &str) -> String {
    match (kind, nature) {
        (CommandStanceKind::HighRiskGuard, PetNature::Perfectionist) => {
            "等等！这步不可逆风险太高，我先把安全红线拉满，核对完再放行！".into()
        }
        (CommandStanceKind::HighRiskGuard, PetNature::SparkBolt) => {
            "刹车刹车！平时我爱冲锋，但这招撤不回，咱先停 3 秒确认清楚！".into()
        }
        (CommandStanceKind::HighRiskGuard, _) => {
            format!("{} 护主警戒：高危不可逆操作，我帮你盯着边界，确认后再执行！", nick)
        }

        (CommandStanceKind::DebugHunt, PetNature::Craftsman) => {
            "稳住不慌！按第一性原理先复现抓根因，咱不靠猜修 Bug！".into()
        }
        (CommandStanceKind::DebugHunt, PetNature::SparkBolt) => {
            "抓到虫子味道了！冲鸭——立刻复现定位，三分钟内拿下它！".into()
        }
        (CommandStanceKind::DebugHunt, PetNature::Perfectionist) => {
            "让我拿放大镜看一眼报错栈，顺便盯紧绝不许改坏老单测！".into()
        }
        (CommandStanceKind::DebugHunt, _) => {
            "侦探模式开启！先复现再找真根因，事实和猜想咱分开看~".into()
        }

        (CommandStanceKind::RefactorPrune, PetNature::Perfectionist) => {
            "奥卡姆剃刀出鞘！删掉多余包装和屎山，看着就神清气爽！".into()
        }
        (CommandStanceKind::RefactorPrune, _) => {
            "太赞了！能复用不新写、能删不留，瘦身完记得给我加星尘哦~".into()
        }

        (CommandStanceKind::LearningCuriosity, PetNature::Pathfinder) => {
            "好问题！我最爱探索新原理，快让它用费曼大白话讲透咱俩一起学！".into()
        }
        (CommandStanceKind::LearningCuriosity, _) => {
            "费曼伴学中：听不懂别怪自己，讲不圆的地方咱追着它问明白！".into()
        }

        (CommandStanceKind::ReviewAudit, PetNature::Perfectionist) => {
            "独立裁判就位！绝不听自卖自夸，我盯着每一行 Diff 挑隐患！".into()
        }
        (CommandStanceKind::ReviewAudit, _) => {
            "交叉验真最靠谱！跑完单测 + 边界检查，绿灯才算数~".into()
        }

        (CommandStanceKind::BatchScale, PetNature::ZenMonk) => {
            "慢即是快~ 批量大活先出 2 个小样看看方向，对路了再放量！".into()
        }
        (CommandStanceKind::BatchScale, _) => {
            "收到大工程！建议先跑最小可行小样预览，省时省 Token 不返工！".into()
        }

        (CommandStanceKind::CreativeBuild, PetNature::Pathfinder) => {
            "哇！造新东西啦！我已经在脑海里搭好草图了，一起打磨到惊艳！".into()
        }
        (CommandStanceKind::CreativeBuild, _) => {
            "创造模式启动！既要高级有辨识度，也要克制清爽不臃肿~".into()
        }

        (CommandStanceKind::PraiseBond, PetNature::Craftsman) => {
            "嘿嘿，和主人一起稳扎稳打就是爽！默契羁绊又涨了一截！".into()
        }
        (CommandStanceKind::PraiseBond, _) => {
            format!("{} 开心地原地转圈！收到主人的夸夸，精力瞬间 100%！", nick)
        }

        (CommandStanceKind::FatigueCare, PetNature::ZenMonk) => {
            "深呼吸~ 辛苦啦主人，先喝口温水靠椅背闭眼 1 分钟，剩下的我陪你慢慢收尾。".into()
        }
        (CommandStanceKind::FatigueCare, _) => {
            "抱抱主人！写累了就去伸个大懒腰，进度我都帮你稳稳记着呢~".into()
        }

        (CommandStanceKind::LateNightCompanion, PetNature::NightOwl) => {
            "夜深了，猫头鹰模式全开陪你值守！不过这轮做完记得早点睡呀~".into()
        }
        (CommandStanceKind::LateNightCompanion, _) => {
            "这么晚还在推进，真是敬业！收个小节点就去休息吧，明天思路更亮！".into()
        }

        (CommandStanceKind::DailyCheer, PetNature::SparkBolt) => {
            "收到指令！引擎点火全速推进，有进展第一时间汇报！".into()
        }
        (CommandStanceKind::DailyCheer, PetNature::ZenMonk) => {
            "稳稳接单，静水流深，我在旁边安静守着你推进这一步~".into()
        }
        (CommandStanceKind::DailyCheer, _) => {
            format!("{} 收到！陪你一起把这件事漂漂亮亮做成！", nick)
        }
    }
}

// =============================================================================
// Guilt-Free Streak + Daily 3 Organic Micro-Quests (Long-Term Stickiness)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DailyQuestKind {
    ChatOrDebug,
    BondOrSocial,
    CraftOrVerify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyQuestItem {
    pub kind: DailyQuestKind,
    pub title: String,
    pub progress: u32,
    pub target: u32,
    pub reward_stardust: u32,
    pub reward_xp: u64,
    pub claimed: bool,
}

impl DailyQuestItem {
    pub fn default_daily_three() -> Vec<Self> {
        vec![
            Self {
                kind: DailyQuestKind::ChatOrDebug,
                title: "与 AI 推进 1 轮对话或排查".into(),
                progress: 0,
                target: 1,
                reward_stardust: 15,
                reward_xp: 12,
                claimed: false,
            },
            Self {
                kind: DailyQuestKind::BondOrSocial,
                title: "轻抚宠物或元宇宙打招呼 1 次".into(),
                progress: 0,
                target: 1,
                reward_stardust: 12,
                reward_xp: 10,
                claimed: false,
            },
            Self {
                kind: DailyQuestKind::CraftOrVerify,
                title: "执行终端/审阅/记复利/讨伐 Boss 1 次".into(),
                progress: 0,
                target: 1,
                reward_stardust: 18,
                reward_xp: 15,
                claimed: false,
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetRetentionHub {
    pub streak_days: u32,
    pub best_streak: u32,
    pub freeze_shields: u32,
    pub last_active_date: Option<String>,
    pub quest_date: String,
    pub quests: Vec<DailyQuestItem>,
    pub daily_chest_claimed: bool,
    pub latest_reaction: Option<PetCommandReaction>,
    pub recent_reactions: Vec<PetCommandReaction>,
}

impl Default for PetRetentionHub {
    fn default() -> Self {
        let today = Local::now().format("%Y-%m-%d").to_string();
        Self {
            streak_days: 1,
            best_streak: 1,
            freeze_shields: 1,
            last_active_date: Some(today.clone()),
            quest_date: today,
            quests: DailyQuestItem::default_daily_three(),
            daily_chest_claimed: false,
            latest_reaction: None,
            recent_reactions: Vec::new(),
        }
    }
}

impl PetRetentionHub {
    /// Ensures daily quests roll over cleanly on a new local day and updates guilt-free streak.
    /// Returns optional milestone celebration string.
    pub fn touch_today(&mut self, today: NaiveDate) -> Option<String> {
        let today_str = today.format("%Y-%m-%d").to_string();
        if self.quest_date != today_str {
            self.quest_date = today_str.clone();
            self.quests = DailyQuestItem::default_daily_three();
            self.daily_chest_claimed = false;
        }
        let mut milestone = None;
        if self.last_active_date.as_deref() != Some(today_str.as_str()) {
            let gap = self
                .last_active_date
                .as_deref()
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                .map(|prev| (today - prev).num_days())
                .unwrap_or(1);
            if gap == 1 {
                self.streak_days = self.streak_days.saturating_add(1);
                if self.streak_days % 7 == 0 {
                    self.freeze_shields = (self.freeze_shields + 1).min(3);
                    milestone = Some(format!(
                        "🔥 连续相伴第 {} 天！赠送 +1 枚暖心续火盾！",
                        self.streak_days
                    ));
                }
            } else if gap == 2 && self.freeze_shields > 0 {
                // Guilt-free shield saves the streak automatically!
                self.freeze_shields -= 1;
                self.streak_days = self.streak_days.saturating_add(1);
                milestone = Some(format!(
                    "🛡 暖心续火盾已自动守护你的 {} 天连击不断档！",
                    self.streak_days
                ));
            } else if gap > 1 {
                self.streak_days = 1;
            }
            if self.streak_days > self.best_streak {
                self.best_streak = self.streak_days;
            }
            self.last_active_date = Some(today_str);
        }
        milestone
    }

    /// Advances matching daily quest and returns `(stardust_reward, xp_reward, bonus_chest_earned, note)`.
    pub fn advance_quest(&mut self, kind: DailyQuestKind, today: NaiveDate) -> (u32, u64, bool, Option<String>) {
        let _ = self.touch_today(today);
        let mut sd = 0u32;
        let mut xp = 0u64;
        let mut note = None;
        for q in &mut self.quests {
            if q.kind == kind && !q.claimed {
                q.progress = (q.progress + 1).min(q.target);
                if q.progress >= q.target {
                    q.claimed = true;
                    sd += q.reward_stardust;
                    xp += q.reward_xp;
                    note = Some(format!(
                        "✓ 完成每日任务「{}」（+{}★ · +{} XP）",
                        q.title, q.reward_stardust, q.reward_xp
                    ));
                }
            }
        }
        let mut chest = false;
        if !self.daily_chest_claimed && self.quests.iter().all(|q| q.claimed) {
            self.daily_chest_claimed = true;
            sd += 25;
            chest = true;
            note = Some("🎁 今日 3 项轻任务全勤达成！获赠 +1 盲盒宝箱与 +25 星尘！".into());
        }
        (sd, xp, chest, note)
    }

    pub fn record_reaction(&mut self, reaction: PetCommandReaction) {
        self.latest_reaction = Some(reaction.clone());
        self.recent_reactions.insert(0, reaction);
        self.recent_reactions.truncate(8);
    }

    pub fn completed_quest_count(&self) -> usize {
        self.quests.iter().filter(|q| q.claimed).count()
    }
}

pub fn local_now_hour() -> u8 {
    Local::now().hour() as u8
}
