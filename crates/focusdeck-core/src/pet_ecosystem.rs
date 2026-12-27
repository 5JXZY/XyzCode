//! Advanced Pet Ecosystem & Long-Term Retention Engine (100% Pure Rust, Zero External Assets):
//! 1. Neko Atsume Snack Bowl & Rare Visiting Pets (Inversion of Absence + 3-Visit Memento Unlock)
//! 2. Tiny Pasture 3-Pet Roster & Chao Garden Chroma Cross-Breeding (10% Gene Inheritance + Dual-Tone)
//! 3. Real Git Commit Feeding & "Delete-Spaghetti Feast" (Net-Negative LOC Double Reward!)
//! 4. Zero-Token Socratic Rubber Duck Debugger (Tailored to Pet Nature + 1-Click Bank/Chat Export)
//! 5. 4 Practical Passive Workshop Skills (MemorySniffer, AutoForager, PitfallSentinel, OracleTuner)
//! 6. Circadian Habitat Lighting, Daily 3 Guilt-Free Cozies & Hatch Anniversary/Holiday Eggs

use crate::companion::{CompanionAction, CompanionState, EvolutionStage, GeneAxis};
use crate::pet_dex::{get_species_by_id, resolve_species, PetFamily};
use crate::pet_retention::{evaluate_secret_recipes, PetNature};
use chrono::{Datelike, Local, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

// ============================================================================
// 1. Neko Atsume Snack Bowl & Visiting Pets from Other Families
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnackItem {
    CaramelBiscuit, // 焦糖饼干 -> Ember / Dawn
    ColdBrewBeans,  // 冰滴咖啡豆 -> Frost / Tide
    YarnBall,       // 星尘毛线球 -> Astral / Shade
    ClockworkMouse, // 发条小鼠标 -> Iron / Volt
    MintNiboshi,    // 薄荷小鱼干 -> Verdant / Tide
    MechKeycap,     // 机械轴钥匙扣 -> Terra / Iron
}

impl SnackItem {
    pub const ALL: [SnackItem; 6] = [
        SnackItem::CaramelBiscuit,
        SnackItem::ColdBrewBeans,
        SnackItem::YarnBall,
        SnackItem::ClockworkMouse,
        SnackItem::MintNiboshi,
        SnackItem::MechKeycap,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SnackItem::CaramelBiscuit => "焦糖饼干",
            SnackItem::ColdBrewBeans => "冰滴咖啡豆",
            SnackItem::YarnBall => "星尘毛线球",
            SnackItem::ClockworkMouse => "发条小鼠标",
            SnackItem::MintNiboshi => "薄荷小鱼干",
            SnackItem::MechKeycap => "机械轴钥匙扣",
        }
    }

    pub fn cost(self) -> u32 {
        match self {
            SnackItem::CaramelBiscuit => 15,
            SnackItem::MintNiboshi => 15,
            SnackItem::ColdBrewBeans => 20,
            SnackItem::YarnBall => 20,
            SnackItem::ClockworkMouse => 25,
            SnackItem::MechKeycap => 25,
        }
    }

    pub fn attracts(self) -> [PetFamily; 2] {
        match self {
            SnackItem::CaramelBiscuit => [PetFamily::Ember, PetFamily::Dawn],
            SnackItem::ColdBrewBeans => [PetFamily::Frost, PetFamily::Tide],
            SnackItem::YarnBall => [PetFamily::Astral, PetFamily::Shade],
            SnackItem::ClockworkMouse => [PetFamily::Iron, PetFamily::Volt],
            SnackItem::MintNiboshi => [PetFamily::Verdant, PetFamily::Tide],
            SnackItem::MechKeycap => [PetFamily::Terra, PetFamily::Iron],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisitorRecord {
    pub species_id: u16,
    pub name: String,
    pub family: PetFamily,
    pub visits: u32,
    pub memento_given: bool,
    pub last_visit_at: String,
}

pub fn place_snack_in_bowl(st: &mut CompanionState, snack: SnackItem) -> Result<String, String> {
    let cost = snack.cost();
    if st.stardust < cost {
        return Err(format!("星尘不足：摆放「{}」需要 {} 星尘（当前 {}）", snack.label(), cost, st.stardust));
    }
    st.stardust -= cost;
    st.active_snack = Some(snack);
    st.snack_uses_left = 3;
    let fams = snack.attracts();
    let msg = format!(
        "已在栖息窝摆上「{}」（可招待 3 位访客，偏爱吸引 {} / {} 系伙伴来串门）",
        snack.label(),
        fams[0].label(),
        fams[1].label()
    );
    st.push_diary(msg.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

/// Checks or invites a visiting pet to the snack bowl (Inversion of Absence / Neko Atsume loop).
pub fn check_or_invite_visitor(st: &mut CompanionState) -> Result<String, String> {
    let Some(snack) = st.active_snack else {
        return Err("食盆里还没有零食，先用星尘摆一样小零食吸引访客来串门吧".into());
    };
    if st.snack_uses_left == 0 {
        st.active_snack = None;
        return Err("零食已经被吃完啦，再摆一份新的小零食吧".into());
    }
    let fams = snack.attracts();
    let seed = (st.interactions as usize)
        .wrapping_add(st.visitors.len() * 5)
        .wrapping_add(st.stardust as usize)
        .wrapping_add(st.snack_uses_left as usize * 3);
    // Prefer a family different from user's own when possible
    let chosen_fam = if fams[0] != st.family && (seed % 2 == 0 || fams[1] == st.family) {
        fams[0]
    } else {
        fams[1]
    };
    let stage = match seed % 3 {
        0 => EvolutionStage::Hatchling,
        1 => EvolutionStage::Rookie,
        _ => EvolutionStage::Champion,
    };
    let sp = resolve_species(chosen_fam, stage, &st.genes);
    st.snack_uses_left = st.snack_uses_left.saturating_sub(1);
    if st.snack_uses_left == 0 {
        st.active_snack = None;
    }
    st.current_visitor_id = Some(sp.id);
    let tip = 18 + (seed % 10) as u32;
    st.stardust = st.stardust.saturating_add(tip);

    let now_str = Local::now().format("%m-%d %H:%M").to_string();
    let mut memento_unlocked = false;
    if let Some(rec) = st.visitors.iter_mut().find(|v| v.species_id == sp.id) {
        rec.visits += 1;
        rec.last_visit_at = now_str;
        if rec.visits >= 3 && !rec.memento_given {
            rec.memento_given = true;
            memento_unlocked = true;
        }
    } else {
        st.visitors.insert(
            0,
            VisitorRecord {
                species_id: sp.id,
                name: sp.name.clone(),
                family: sp.family,
                visits: 1,
                memento_given: false,
                last_visit_at: now_str,
            },
        );
    }

    let msg = if memento_unlocked {
        st.unlock_species(sp.id);
        let mem = format!("{}的串门信物", sp.name);
        if !st.souvenirs.contains(&mem) {
            st.souvenirs.push(mem.clone());
        }
        st.pending_chests = st.pending_chests.saturating_add(1);
        format!(
            "熟客惊喜！#{}「{}」第 3 次来吃「{}」，赠送「{}」并永久点亮其图鉴（+{} 星尘 +1 礼盒）！",
            sp.id, sp.name, snack.label(), mem, tip
        )
    } else {
        format!(
            "#{}「{}」({}系) 悄悄来窝里享用了「{}」，留下 +{} 星尘小费！",
            sp.id, sp.name, sp.family.label(), snack.label(), tip
        )
    };
    st.push_diary(msg.clone());
    let _ = evaluate_secret_recipes(st, Local::now().hour());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

// ============================================================================
// 2. Tiny Pasture 3-Pet Roster & Chao Garden Chroma Cross-Breeding
// ============================================================================

pub fn toggle_pasture_member(st: &mut CompanionState, species_id: u16) -> Result<String, String> {
    if !st.unlocked_species.contains(&species_id) {
        return Err("请先在图鉴中收录该物种后再编入牧场".into());
    }
    let sp = get_species_by_id(species_id);
    if let Some(pos) = st.pasture_roster.iter().position(|&id| id == species_id) {
        st.pasture_roster.remove(pos);
        st.updated_at = Utc::now().to_rfc3339();
        return Ok(format!("已将 #{}「{}」移出常驻小牧场", sp.id, sp.name));
    }
    if st.pasture_roster.len() >= 3 {
        st.pasture_roster.remove(0);
    }
    st.pasture_roster.push(species_id);
    st.updated_at = Utc::now().to_rfc3339();
    Ok(format!("已将 #{}「{}」编入 3 宠常驻小牧场", sp.id, sp.name))
}

/// Cross-breeds 2 distinct unlocked species -> creates a Chroma Egg inheriting 10% genes + 15% XP boost!
pub fn breed_chroma_egg(st: &mut CompanionState, parent_a: u16, parent_b: u16) -> Result<String, String> {
    const COST: u32 = 60;
    if parent_a == parent_b {
        return Err("请选择两只不同的已收录物种进行跨血统培育".into());
    }
    if !st.unlocked_species.contains(&parent_a) || !st.unlocked_species.contains(&parent_b) {
        return Err("参与培育的两只亲代都必须已收录于图鉴中".into());
    }
    if st.stardust < COST {
        return Err(format!("星尘不足：双宠混血培育需要 {} 星尘（当前 {}）", COST, st.stardust));
    }
    let sp_a = get_species_by_id(parent_a);
    let sp_b = get_species_by_id(parent_b);
    st.stardust -= COST;

    // Inherit 10% of current 4 engineering genes (Chao Garden reincarnation inheritance!)
    let mut next_genes = crate::companion::EngineeringGenes {
        coding: (st.genes.coding / 10).max(5),
        guard: (st.genes.guard / 10).max(5),
        command: (st.genes.command / 10).max(5),
        explore: (st.genes.explore / 10).max(5),
    };
    let child_fam = if sp_a.family != sp_b.family {
        sp_b.family
    } else {
        PetFamily::ALL[(sp_a.family.index() + 1) % PetFamily::ALL.len()]
    };
    next_genes.coding += 4;
    let egg_sp = resolve_species(child_fam, EvolutionStage::Egg, &next_genes);
    let hatch_sp = resolve_species(child_fam, EvolutionStage::Hatchling, &next_genes);

    st.adopted = true;
    st.family = child_fam;
    st.hatched = false;
    st.xp = 20; // Starts warm at 20/100 XP!
    st.genes = next_genes;
    st.species_id = egg_sp.id;
    st.generation = st.generation.saturating_add(1);
    st.chroma_xp_boost = true;
    st.unlock_species(egg_sp.id);
    if !st.chroma_species.contains(&egg_sp.id) {
        st.chroma_species.push(egg_sp.id);
    }
    if !st.chroma_species.contains(&hatch_sp.id) {
        st.chroma_species.push(hatch_sp.id);
    }
    st.nickname = format!("虹彩{}", egg_sp.name);
    let msg = format!(
        "混血培育成功！「{}」×「{}」诞下第 {} 代双色虹彩蛋「{}」（继承 10% 基因 + XP 成长 +15%）！",
        sp_a.name, sp_b.name, st.generation, st.nickname
    );
    st.push_diary(msg.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

// ============================================================================
// 3. Real Git Commit Feeding & "Delete-Spaghetti Feast" (Net-Negative LOC!)
// ============================================================================

#[derive(Debug, Clone)]
pub struct CommitFeastReport {
    pub hash: String,
    pub subject: String,
    pub insertions: usize,
    pub deletions: usize,
    pub is_spaghetti_feast: bool,
    pub message: String,
}

fn parse_git_shortstat(stat: &str) -> (usize, usize) {
    let mut ins = 0usize;
    let mut del = 0usize;
    for part in stat.split(',') {
        let p = part.trim();
        let num = p
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        if p.contains("insertion") {
            ins = num;
        } else if p.contains("deletion") {
            del = num;
        }
    }
    (ins, del)
}

/// Inspects the real latest git commit in `workspace_dir` and feeds it to the pet (deduped by commit hash!).
pub fn feed_pet_from_git_commit(st: &mut CompanionState, workspace_dir: &Path) -> Result<Option<CommitFeastReport>, String> {
    let out = Command::new("git")
        .args(["log", "-n", "1", "--format=%H|%s", "--shortstat"])
        .current_dir(workspace_dir)
        .output()
        .map_err(|e| format!("无法读取 git log: {}", e))?;
    if !out.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(header) = lines.next() else {
        return Ok(None);
    };
    let Some((hash, subject)) = header.split_once('|') else {
        return Ok(None);
    };
    if st.last_fed_commit_hash.as_deref() == Some(hash) {
        return Ok(None);
    }
    let stat_line = lines.next().unwrap_or("");
    let (insertions, deletions) = parse_git_shortstat(stat_line);

    st.last_fed_commit_hash = Some(hash.to_string());
    st.git_commits_fed = st.git_commits_fed.saturating_add(1);
    mark_daily_delight(st, DailyTaskKind::Commit);

    let sub_low = subject.to_lowercase();
    let (gene, action) = if sub_low.starts_with("fix") {
        (GeneAxis::Guard, CompanionAction::Guarding)
    } else if sub_low.starts_with("refactor") || sub_low.starts_with("chore") {
        (GeneAxis::Command, CompanionAction::Compacting)
    } else {
        (GeneAxis::Coding, CompanionAction::Coding)
    };

    let is_spaghetti_feast = deletions > insertions && deletions >= 5;
    let xp = if is_spaghetti_feast { 28 } else { 14 };
    let extra_dust = if is_spaghetti_feast { 24 } else { 10 };
    st.stardust = st.stardust.saturating_add(extra_dust);
    let _ = st.award_merit(action, xp, gene, Some(subject));

    // Commit milestones (10 / 50 / 100 / 500)
    if matches!(st.git_commits_fed, 10 | 50 | 100 | 500) {
        let badge = format!("仓库 {} 提交铜徽", st.git_commits_fed);
        if !st.souvenirs.contains(&badge) {
            st.souvenirs.push(badge);
        }
        st.pending_chests = st.pending_chests.saturating_add(1);
    }

    let message = if is_spaghetti_feast {
        format!(
            "删屎山盛宴！吃掉 Commit `{}`（净瘦身 {} 行）：获 +{} XP 与双倍星尘 +{}！",
            &hash[..7.min(hash.len())],
            deletions.saturating_sub(insertions),
            xp,
            extra_dust
        )
    } else {
        format!(
            "代码投喂！吃掉 Commit `{}`（+{} -{}）：获 +{} XP、+{} 星尘",
            &hash[..7.min(hash.len())],
            insertions,
            deletions,
            xp,
            extra_dust
        )
    };
    st.push_diary(message.clone());
    Ok(Some(CommitFeastReport {
        hash: hash.to_string(),
        subject: subject.to_string(),
        insertions,
        deletions,
        is_spaghetti_feast,
        message,
    }))
}

// ============================================================================
// 4. Zero-Token Socratic Rubber Duck Pet Debugger
// ============================================================================

#[derive(Debug, Clone)]
pub struct RubberDuckReply {
    pub opening: String,
    pub questions: [String; 3],
    pub repro_draft: String,
}

pub fn rubber_duck_analyze(st: &CompanionState, issue: &str) -> RubberDuckReply {
    let clean = issue.trim();
    let low = clean.to_lowercase();
    let opening = match st.nature {
        PetNature::Craftsman => format!("{} 歪头听完，把问题拆成 3 个最小验证点：", st.display_name()),
        PetNature::NightOwl => format!("{} 点亮桌灯陪你一起看，先别急，答完这 3 问就明了：", st.display_name()),
        PetNature::SparkBolt => format!("{} 立刻锁定关键路径，用 3 步快速排除：", st.display_name()),
        PetNature::Perfectionist => format!("{} 拿出放大镜，先核对这 3 个最容易藏雷的边界：", st.display_name()),
        PetNature::ZenMonk => format!("{} 轻轻拍拍你，深呼吸，咱们按顺序确认这 3 件事：", st.display_name()),
        PetNature::Pathfinder => format!("{} 顺着报错线索翻找，先回答这 3 个定位问题：", st.display_name()),
    };

    let questions = if low.contains("async") || low.contains("timeout") || low.contains("卡") || low.contains("阻塞") {
        [
            "1. 阻塞发生在哪个确切 await / I/O 调用，超时上限设了多少？".into(),
            "2. 同一时刻是否有共享锁（Mutex / 文件锁 / 端口）被前一个任务占着没释放？".into(),
            "3. 能否用 10 行最小隔离测试在本地复现这个超时？".into(),
        ]
    } else if low.contains("ui") || low.contains("排版") || low.contains("样式") || low.contains("遮挡") || low.contains("渲染") {
        [
            "1. 出错控件的父容器实际可用宽/高是多少，有没有被外层 ScrollArea 截断？".into(),
            "2. 深色/浅色两套主题下对比度和背景色是否一致？".into(),
            "3. 触发异常前后的状态字段（bool/enum）有没有漏重置？".into(),
        ]
    } else if low.contains("sql") || low.contains("数据") || low.contains("保存") || low.contains("丢") {
        [
            "1. 写入前后的结构体序列化字段是否加了 `#[serde(default)]` 兼容旧库？".into(),
            "2. 事务/保存调用是在修改状态前还是修改后执行的？".into(),
            "3. 读出时的过滤条件或主键有没有和写入时的格式不一致？".into(),
        ]
    } else {
        [
            "1. 触发这个现象的「最小输入」和「实际输出 vs 预期输出」分别是什么？".into(),
            "2. 最近一次还能正常跑通的 Commit 之后，只改动了哪几个文件或边界条件？".into(),
            "3. 如果把这条链路一分为二打日志，数据是在前半段还是后半段开始偏离预期的？".into(),
        ]
    };

    let repro_draft = format!(
        "问题现象：{}\n排查清单：\n{}\n{}\n{}",
        clean, questions[0], questions[1], questions[2]
    );
    RubberDuckReply {
        opening,
        questions,
        repro_draft,
    }
}

// ============================================================================
// 5. 4 Practical Passive Workshop Pet Skills (Chao Classroom / Palworld Buffs)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetSkill {
    MemorySniffer,   // Lv.2: Context Bank `#` autocomplete 5 -> 8 hits
    AutoForager,     // Lv.3: One-click / auto collect all chests & adventure sparks
    PitfallSentinel, // Lv.4: Warns if work touches Dead-End tombstones
    OracleTuner,     // Lv.5: +10% Stardust on Oracle combos & sharper ETA guidance
}

impl PetSkill {
    pub const ALL: [PetSkill; 4] = [
        PetSkill::MemorySniffer,
        PetSkill::AutoForager,
        PetSkill::PitfallSentinel,
        PetSkill::OracleTuner,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PetSkill::MemorySniffer => "记忆嗅探",
            PetSkill::AutoForager => "静默拾荒",
            PetSkill::PitfallSentinel => "防踩坑哨兵",
            PetSkill::OracleTuner => "预言微调师",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            PetSkill::MemorySniffer => "上下文银行 `#` 快捷补全从 5 条扩充到 8 条",
            PetSkill::AutoForager => "一键自动拾取并连开全部积攒礼盒，省去逐个点击",
            PetSkill::PitfallSentinel => "派单/排错前自动对照避坑墓碑，碰雷提前举盾提醒",
            PetSkill::OracleTuner => "预言机连招与专注钟额外获 +15% 工坊星尘",
        }
    }

    pub fn required_stage(self) -> EvolutionStage {
        match self {
            PetSkill::MemorySniffer => EvolutionStage::Hatchling,
            PetSkill::AutoForager => EvolutionStage::Rookie,
            PetSkill::PitfallSentinel => EvolutionStage::Champion,
            PetSkill::OracleTuner => EvolutionStage::Ultimate,
        }
    }

    pub fn cost(self) -> u32 {
        match self {
            PetSkill::MemorySniffer => 35,
            PetSkill::AutoForager => 50,
            PetSkill::PitfallSentinel => 65,
            PetSkill::OracleTuner => 80,
        }
    }
}

pub fn unlock_pet_skill(st: &mut CompanionState, skill: PetSkill) -> Result<String, String> {
    if st.unlocked_skills.contains(&skill) {
        return Ok(format!("「{}」已学会并持续生效中", skill.label()));
    }
    let req = skill.required_stage();
    if st.stage() < req {
        return Err(format!("学习「{}」需先成长到「{}」", skill.label(), req.label()));
    }
    let cost = skill.cost();
    if st.stardust < cost {
        return Err(format!("星尘不足：学习「{}」需要 {} 星尘（当前 {}）", skill.label(), cost, st.stardust));
    }
    st.stardust -= cost;
    st.unlocked_skills.push(skill);
    let msg = format!("学会实用工位技能「{}」：{}", skill.label(), skill.desc());
    st.push_diary(msg.clone());
    st.updated_at = Utc::now().to_rfc3339();
    Ok(msg)
}

// ============================================================================
// 6. Circadian Lighting, Daily 3 Guilt-Free Delights & Anniversary/Holiday Eggs
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircadianPhase {
    Dawn,  // 05..09
    Day,   // 09..17
    Dusk,  // 17..21
    Night, // 21..05
}

impl CircadianPhase {
    pub fn from_hour(hour: u32) -> Self {
        match hour {
            5..=8 => CircadianPhase::Dawn,
            9..=16 => CircadianPhase::Day,
            17..=20 => CircadianPhase::Dusk,
            _ => CircadianPhase::Night,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CircadianPhase::Dawn => "清晨柔光",
            CircadianPhase::Day => "日间晴朗",
            CircadianPhase::Dusk => "傍晚暖霞",
            CircadianPhase::Night => "深夜台灯",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailyTaskKind {
    Commit,
    Bank,
    Focus,
}

pub fn ensure_daily_today(st: &mut CompanionState) {
    let today = Local::now().format("%Y-%m-%d").to_string();
    if st.daily_date != today {
        st.daily_date = today;
        st.daily_commit = false;
        st.daily_bank = false;
        st.daily_focus = false;
        st.daily_reward_claimed = false;
    }
}

pub fn mark_daily_delight(st: &mut CompanionState, kind: DailyTaskKind) -> Option<String> {
    ensure_daily_today(st);
    match kind {
        DailyTaskKind::Commit => st.daily_commit = true,
        DailyTaskKind::Bank => st.daily_bank = true,
        DailyTaskKind::Focus => st.daily_focus = true,
    }
    if st.daily_commit && st.daily_bank && st.daily_focus && !st.daily_reward_claimed {
        st.daily_reward_claimed = true;
        st.stardust = st.stardust.saturating_add(35);
        st.pending_chests = st.pending_chests.saturating_add(1);
        let msg = "今日 3 件小确幸全部达成！获 +35 星尘与 1 个工坊礼盒".to_string();
        st.push_diary(msg.clone());
        return Some(msg);
    }
    None
}

/// Checks real-world holidays (Programmer's Day 10-24, New Year 01-01, Year-End 12-27..31) & 7d/30d/100d hatch anniversaries.
pub fn check_anniversary_and_holiday(st: &mut CompanionState) -> Option<String> {
    if !st.adopted {
        return None;
    }
    let now_local = Local::now();
    let mmdd = (now_local.month(), now_local.day());
    let year = now_local.year();

    let holiday: Option<(String, &str)> = match mmdd {
        (1, 1) => Some((format!("hol_ny_{}", year), "新年快乐！愿今年少一点 Bug，多一点一次全绿")),
        (10, 24) => Some((format!("hol_1024_{}", year), "1024 程序员节快乐！你的伙伴戴上了小礼帽送上限定礼盒")),
        (12, 24..=31) => Some((format!("hol_yearend_{}", year), "岁末暖冬快乐！感谢这一年的并肩编码，送上岁末纪念礼盒")),
        _ => None,
    };
    if let Some((tag, greeting)) = holiday {
        if !st.milestones_claimed.contains(&tag) {
            st.milestones_claimed.push(tag);
            st.pending_chests = st.pending_chests.saturating_add(1);
            st.stardust = st.stardust.saturating_add(30);
            let card = format!("[{}] 节日明信片：{}", now_local.format("%m-%d"), greeting);
            st.postcards.insert(0, card.clone());
            st.push_diary(card.clone());
            return Some(card);
        }
    }

    if let Ok(created) = chrono::DateTime::parse_from_rfc3339(&st.created_at) {
        let days = (Utc::now() - created.with_timezone(&Utc)).num_days();
        for milestone in [7i64, 30, 100, 365] {
            let tag = format!("anniv_{}d", milestone);
            if days >= milestone && !st.milestones_claimed.contains(&tag) {
                st.milestones_claimed.push(tag);
                st.pending_chests = st.pending_chests.saturating_add(1);
                st.stardust = st.stardust.saturating_add(50);
                let card = format!(
                    "相伴 {} 天纪念日！{} 备好了纪念明信片与 +50 星尘、1 个礼盒。",
                    milestone,
                    st.display_name()
                );
                st.postcards.insert(0, card.clone());
                st.push_diary(card.clone());
                return Some(card);
            }
        }
    }
    None
}
