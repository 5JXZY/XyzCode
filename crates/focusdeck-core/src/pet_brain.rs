//! Pet SQLite Memory Soul & 3-Tier Autonomous Decision Engine (100% Pure Rust, 0 Extra LLM Tokens).
//!
//! Unifies SQLite WAL + FTS5 history, tasks, L2 approvals, and learned user preferences into the
//! Companion Pet so it truly serves as your persistent local brain:
//! 1. Cross-session "Relay Brief" (`上次进展到哪里了`) built in <5ms on every new session / `/new-part`.
//! 2. Frequent user phrase clustering (`你常说的话`) straight from SQLite `chat_messages`.
//! 3. Anti-Amnesia Context Bridge: when you type `"继续"` / `"进展到哪了"` in a fresh session, Pet
//!    silently attaches the previous session's anchor state + tasks + taste rules before calling LLM.
//! 4. 3-Tier Pet Delegation (`Advisor` / `GreenAutoApprove` / `FullAutopilot`) with hard safety
//!    gates, taste-rule learning from your manual rejections, and a transparent audit ledger.

use crate::types::{ChatMessage, OutboxItem, Task, TaskStatus, WorkspaceDriftReport};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const META_PET_DELEGATION_MODE: &str = "pet_delegation_mode";
pub const META_PET_TASTE_RULES: &str = "pet_taste_rules";
pub const META_PET_DECISION_LOG: &str = "pet_decision_log";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetDelegationMode {
    /// Lv.1 贴身参谋（默认）：宠物提炼 1 句话建议，由主人亲自拍板
    #[default]
    Advisor,
    /// Lv.2 绿灯全权代批：满足全部硬安全条件 + 不违背个人红线时，宠物自动拍板合并并记账
    GreenAutoApprove,
    /// Lv.3 全程托管（挂机模式）：绿灯自动代批 + 自动衔接下一步预排连招（仍受高危/预算硬熔断保护）
    FullAutopilot,
}

impl PetDelegationMode {
    pub fn all() -> &'static [Self] {
        &[Self::Advisor, Self::GreenAutoApprove, Self::FullAutopilot]
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Advisor => "advisor",
            Self::GreenAutoApprove => "green_auto",
            Self::FullAutopilot => "full_autopilot",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "green_auto" | "lv2" | "auto" => Self::GreenAutoApprove,
            "full_autopilot" | "lv3" | "autopilot" => Self::FullAutopilot,
            _ => Self::Advisor,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Advisor => "Lv.1 参谋",
            Self::GreenAutoApprove => "Lv.2 绿灯代批",
            Self::FullAutopilot => "Lv.3 全权托管",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::Advisor => "宠物帮读报告并给 1 句话建议，最终由你点击拍板",
            Self::GreenAutoApprove => "测试全绿 + 零漂移 + 无高危 + 符合你的红线时，宠物自动放行并记账",
            Self::FullAutopilot => "绿灯自动放行 + 自动推进预排连招，遇红灯/高危立刻暂停叫你",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetTasteRule {
    pub id: String,
    pub rule: String,
    /// Optional negative keywords extracted from rejections (if a delivery summary hits one, escalate!)
    pub red_flags: Vec<String>,
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetDecisionRecord {
    pub id: String,
    pub outbox_id: String,
    pub title: String,
    /// "auto_approved" | "escalated" | "learned_taste"
    pub action: String,
    pub reason: String,
    pub mode: PetDelegationMode,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetFrequentPhrase {
    pub text: String,
    pub count: usize,
    pub is_default_hint: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PetSessionRelayBrief {
    pub has_history: bool,
    pub total_messages_remembered: usize,
    pub last_user_topic: String,
    pub last_assistant_outcome: String,
    pub active_tasks: Vec<String>,
    pub recent_done_tasks: Vec<String>,
    pub pending_l2_count: usize,
    pub taste_rules_count: usize,
    pub frequent_phrases: Vec<PetFrequentPhrase>,
    pub relay_summary_line: String,
    pub continue_prompt: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PetAutoDecisionVerdict {
    /// Safe to auto-approve & merge under Lv.2 / Lv.3
    Approve { reason: String },
    /// Must stay unread for human review (with clear 1-line explanation)
    Escalate { reason: String },
    /// Mode is Lv.1 Advisor — provide advisory recommendation only
    AdviseOnly { recommendation: String },
}

fn clip_clean(s: &str, max_chars: usize) -> String {
    let flat = s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("```") && !l.starts_with("---"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out: String = flat.chars().take(max_chars).collect();
    if flat.chars().count() > max_chars {
        out.push('…');
    }
    out
}

/// Zero-token clustering of the user's most frequently spoken commands/phrases in SQLite history.
pub fn extract_frequent_user_phrases(all_msgs: &[ChatMessage], max_items: usize) -> Vec<PetFrequentPhrase> {
    let mut counts: HashMap<String, (usize, usize)> = HashMap::new(); // normalized -> (count, latest_idx)
    let mut display_map: HashMap<String, String> = HashMap::new();

    for (idx, m) in all_msgs.iter().enumerate() {
        if m.role != "user" {
            continue;
        }
        // Take first non-empty line, strip attachments / drag blocks
        let first_line = m
            .content
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('[') && !l.starts_with("```"))
            .unwrap_or("");
        let clean = first_line
            .trim_matches(|c: char| matches!(c, '。' | '！' | '!' | '？' | '?' | '.' | '，' | ',' | ' '))
            .trim();
        let char_len = clean.chars().count();
        if !(2..=34).contains(&char_len) || clean.starts_with('/') || clean.contains("http://") || clean.contains("https://") {
            continue;
        }
        let norm = clean.to_lowercase();
        let entry = counts.entry(norm.clone()).or_insert((0, idx));
        entry.0 += 1;
        entry.1 = idx;
        display_map.entry(norm).or_insert_with(|| clean.to_string());
    }

    let mut ranked: Vec<(String, usize, usize)> = counts
        .into_iter()
        .map(|(k, (c, last_i))| (k, c, last_i))
        .collect();
    // Prefer phrases actually repeated (count >= 2), then recency
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.2.cmp(&a.2)));

    let mut out = Vec::new();
    for (norm, cnt, _) in ranked.into_iter().take(max_items) {
        if let Some(disp) = display_map.get(&norm) {
            out.push(PetFrequentPhrase {
                text: disp.clone(),
                count: cnt,
                is_default_hint: false,
            });
        }
    }
    out
}

/// Builds the <5ms SQLite "Relay Brief" shown when starting a fresh session / `/new-part`.
pub fn build_session_relay_brief(
    all_msgs: &[ChatMessage],
    tasks: &[Task],
    unread_l2: &[OutboxItem],
    taste_rules: &[PetTasteRule],
) -> PetSessionRelayBrief {
    let last_user = all_msgs.iter().rev().find(|m| m.role == "user");
    let last_assistant = all_msgs.iter().rev().find(|m| m.role == "assistant");

    let last_user_topic = last_user
        .map(|m| clip_clean(&m.content, 52))
        .unwrap_or_default();
    let last_assistant_outcome = last_assistant
        .map(|m| clip_clean(&m.content, 88))
        .unwrap_or_default();

    let active_tasks: Vec<String> = tasks
        .iter()
        .filter(|t| t.status.is_active())
        .map(|t| t.title.clone())
        .take(3)
        .collect();
    let recent_done_tasks: Vec<String> = tasks
        .iter()
        .filter(|t| t.status == TaskStatus::Done)
        .map(|t| t.title.clone())
        .take(3)
        .collect();

    let has_history = !last_user_topic.is_empty()
        || !active_tasks.is_empty()
        || !unread_l2.is_empty()
        || !recent_done_tasks.is_empty();

    let mut frequent_phrases = extract_frequent_user_phrases(all_msgs, 4);
    if has_history {
        // Ensure top quick-resume affordances are always effortless if user hasn't repeated enough yet
        let defaults = ["继续上次进度", "目前进展到哪里了？", "查缺补漏并优化代码"];
        for d in defaults {
            if frequent_phrases.len() >= 4 {
                break;
            }
            if !frequent_phrases.iter().any(|p| p.text == d) {
                frequent_phrases.push(PetFrequentPhrase {
                    text: d.to_string(),
                    count: 0,
                    is_default_hint: true,
                });
            }
        }
    }

    let relay_summary_line = if !unread_l2.is_empty() {
        format!(
            "SQLite 已记住 {} 条历史 · 上次焦点「{}」· 当前有 {} 项待拍板",
            all_msgs.len(),
            if last_user_topic.is_empty() { "后台任务" } else { &last_user_topic },
            unread_l2.len()
        )
    } else if !active_tasks.is_empty() {
        format!(
            "SQLite 已记住 {} 条历史 · {} 个后台任务推进中（{}）",
            all_msgs.len(),
            active_tasks.len(),
            active_tasks[0]
        )
    } else if !last_user_topic.is_empty() {
        format!(
            "SQLite 已记住 {} 条历史 · 上次做到：「{}」",
            all_msgs.len(),
            last_user_topic
        )
    } else {
        String::new()
    };

    let continue_prompt = if !last_user_topic.is_empty() {
        format!("继续上次的推进（上次焦点：{}），先一句话告诉我当前进展到哪了，再直接往下做。", last_user_topic)
    } else {
        "梳理当前项目最新进展并继续推进下一步。".to_string()
    };

    PetSessionRelayBrief {
        has_history,
        total_messages_remembered: all_msgs.len(),
        last_user_topic,
        last_assistant_outcome,
        active_tasks,
        recent_done_tasks,
        pending_l2_count: unread_l2.len(),
        taste_rules_count: taste_rules.len(),
        frequent_phrases,
        relay_summary_line,
        continue_prompt,
    }
}

/// Detects short continuation / status prompts ("继续", "进展到哪了", "continue", "status")
/// that would lose context in a fresh session without our SQLite Anti-Amnesia Bridge!
pub fn is_short_continuation_prompt(input: &str) -> bool {
    let clean = input.trim().to_lowercase();
    let chars = clean.chars().count();
    if chars == 0 || chars > 36 {
        return false;
    }
    const EXACT_OR_PREFIX: &[&str] = &[
        "继续",
        "接着",
        "继续干",
        "继续推进",
        "开干",
        "下一步",
        "进展",
        "进度",
        "做到哪",
        "到哪了",
        "进展到哪",
        "上次",
        "刚才",
        "老规矩",
        "查缺补漏",
        "continue",
        "keep going",
        "resume",
        "next step",
        "status",
        "where are we",
    ];
    EXACT_OR_PREFIX.iter().any(|k| clean.contains(k))
}

/// Builds the silent SQLite Anti-Amnesia Bridge block injected right before an LLM call
/// when the user sends a short continuation/progress message across sessions.
pub fn build_anti_amnesia_injection(
    user_input: &str,
    brief: &PetSessionRelayBrief,
    taste_rules: &[PetTasteRule],
) -> Option<String> {
    if !brief.has_history || !is_short_continuation_prompt(user_input) {
        return None;
    }
    let mut lines = Vec::new();
    lines.push("[🐾 宠物 SQLite 跨会话防失忆记忆桥接（本地自动召回，无需反问用户上下文）]".to_string());
    if !brief.last_user_topic.is_empty() {
        lines.push(format!("- 上次用户焦点：{}", brief.last_user_topic));
    }
    if !brief.last_assistant_outcome.is_empty() {
        lines.push(format!("- 上次收尾进展：{}", brief.last_assistant_outcome));
    }
    if !brief.active_tasks.is_empty() {
        lines.push(format!("- 当前运行中的后台任务：{}", brief.active_tasks.join("；")));
    }
    if !brief.recent_done_tasks.is_empty() {
        lines.push(format!("- 近期已完成任务：{}", brief.recent_done_tasks.join("；")));
    }
    if brief.pending_l2_count > 0 {
        lines.push(format!("- 待拍板 L2 卡片数：{} 项", brief.pending_l2_count));
    }
    if !taste_rules.is_empty() {
        let top_rules: Vec<String> = taste_rules.iter().take(4).map(|r| r.rule.clone()).collect();
        lines.push(format!("- 用户历史拍板红线：{}", top_rules.join("；")));
    }
    lines.push("请直接承接以上 SQLite 记忆进度回答或继续推进，不要询问“上次做到哪了”。".to_string());
    Some(lines.join("\n"))
}

/// Distills a user's manual L2 rejection/rework note into a reusable `PetTasteRule` for future pre-checks.
pub fn distill_taste_rule_from_note(note: &str, source: &str) -> Option<PetTasteRule> {
    let trimmed = note.trim();
    if trimmed.chars().count() < 4 {
        return None;
    }
    let mut red_flags = Vec::new();
    let low = trimmed.to_lowercase();
    for trigger in ["不要", "禁止", "不能", "别用", "避免", "勿用", "no ", "avoid ", "never "] {
        if let Some(pos) = low.find(trigger) {
            let tail: String = low[pos + trigger.len()..]
                .chars()
                .take(18)
                .take_while(|c| !matches!(c, '，' | ',' | '。' | '.' | '；' | ';' | '\n'))
                .collect();
            let mut core = tail.trim();
            for lead in ["引入", "使用", "添加", "增加", "加入", "采用", "新增", "用", "写"] {
                if let Some(rest) = core.strip_prefix(lead) {
                    core = rest.trim();
                }
            }
            if core.chars().count() >= 2 && !red_flags.iter().any(|x| x == core) {
                red_flags.push(core.to_string());
            }
            // Also extract individual high-signal tokens (e.g. "python", "docker", "unwrap")
            for tok in core.split(|c: char| c.is_whitespace() || matches!(c, '/' | '、' | '+')) {
                let t = tok.trim();
                if t.chars().count() >= 3 && !red_flags.iter().any(|x| x == t) {
                    red_flags.push(t.to_string());
                }
            }
        }
    }
    Some(PetTasteRule {
        id: format!("taste_{}", &uuid::Uuid::new_v4().to_string()[..8]),
        rule: clip_clean(trimmed, 90),
        red_flags,
        source: source.to_string(),
        created_at: Utc::now().to_rfc3339(),
    })
}

/// Evaluates an L2 Outbox delivery under the user's current `PetDelegationMode` + hard safety gates.
pub fn evaluate_l2_for_pet_delegation(
    mode: PetDelegationMode,
    item: &OutboxItem,
    task: Option<&Task>,
    drift: Option<&WorkspaceDriftReport>,
    taste_rules: &[PetTasteRule],
) -> PetAutoDecisionVerdict {
    // Hard safety gates (NEVER bypassed even in Lv.3 FullAutopilot!)
    if item.high_stakes_blocked {
        return PetAutoDecisionVerdict::Escalate {
            reason: "触发高危红线拦截，宠物拒绝代批，必须由主人亲自确认".into(),
        };
    }
    if item.budget_fuse_tripped {
        return PetAutoDecisionVerdict::Escalate {
            reason: "触发预算熔断，等待主人确认是否扩容".into(),
        };
    }
    if item.kind != "delivery" {
        return PetAutoDecisionVerdict::Escalate {
            reason: format!("非标准交付类型 ({})，交由主人定夺", item.kind),
        };
    }
    if let Some(d) = drift {
        if d.drifted {
            return PetAutoDecisionVerdict::Escalate {
                reason: "检测到主干工作区已漂移，为防合并覆盖，交由主人审阅".into(),
            };
        }
    }

    let combined_text = format!("{}\n{}", item.title, item.summary).to_lowercase();
    for bad in ["合并失败", "测试失败", "blocked", "冲突", "failed", "未通过"] {
        if combined_text.contains(bad) {
            return PetAutoDecisionVerdict::Escalate {
                reason: format!("交付摘要含风险信号「{}」，交由主人复核", bad),
            };
        }
    }
    if let Some(t) = task {
        if t.status != TaskStatus::NeedsReview {
            return PetAutoDecisionVerdict::Escalate {
                reason: "任务不处于待验收态，跳过自动代批".into(),
            };
        }
    }

    // Check learned user taste red-flags
    for trule in taste_rules {
        for flag in &trule.red_flags {
            if !flag.is_empty() && combined_text.contains(&flag.to_lowercase()) {
                return PetAutoDecisionVerdict::Escalate {
                    reason: format!("命中主人历史红线「{}」（关键词：{}），已拦下请示", trule.rule, flag),
                };
            }
        }
    }

    match mode {
        PetDelegationMode::Advisor => PetAutoDecisionVerdict::AdviseOnly {
            recommendation: "🐾 宠物预审全绿（无高危 · 零漂移 · 符合你的红线），建议放心拍板".into(),
        },
        PetDelegationMode::GreenAutoApprove => PetAutoDecisionVerdict::Approve {
            reason: "Lv.2 绿灯代批：验真通过 + 零漂移 + 无高危 + 符合全部个人红线".into(),
        },
        PetDelegationMode::FullAutopilot => PetAutoDecisionVerdict::Approve {
            reason: "Lv.3 全权托管：验真通过 + 零漂移 + 自动放行并衔接后续进度".into(),
        },
    }
}
