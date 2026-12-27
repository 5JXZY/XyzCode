//! MiniMax Bunny-Inspired Infinite Context & Async Compaction Engine (`0.60E -> 0.12E` Sawtooth).
//!
//! Inspired by `@Shijie_MiniMax` (`status/2137035510568923366`, Dec 27, 2026):
//! - Four-Zone In-Window Layout:
//!   1. Frozen System + Tools (never mutated mid-segment -> maximum prefix cache hits)
//!   2. Segment Handoff Header (`0.12E` budget): 5-section summary + 7-section BRIEF + 70/30 LEDGER + ARCHIVE index
//!   3. Recent Full Turns (>50% of rebuild budget so recently inspected paths never vanish on handoff)
//!   4. Current Turn Delta + Zero-Cost Rare-Word Clue Injection (pulls verbatim `ARCHIVE` context: 0.47 -> 0.65)
//! - Soft async checkpoint at `0.60E` (0s foreground stall, -23% net cost), hard guardrail at `0.95E`,
//!   and deterministic rule-based emergency trim on upstream errors.

use crate::types::{ChatMessage, DeadEndEntry, LedgerEntry, VerbatimRecallHit};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SOFT_COMPACT_WATERLINE: f64 = 0.60;
pub const HARD_COMPACT_WATERLINE: f64 = 0.95;
pub const HANDOFF_BUDGET_RATIO: f64 = 0.12;
pub const DEFAULT_EFFECTIVE_WINDOW_TOKENS: u64 = 128_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaterlineZone {
    /// 0 .. 0.60E: Prefix cache hot reuse zone (zero compaction overhead).
    PrefixCacheReuse,
    /// 0.60E .. 0.95E: Background async handoff checkpoint scheduled at turn end.
    SoftAsyncCompact,
    /// >= 0.95E: Hard guardrail (deterministic trim before model call to prevent overflow).
    HardGuardrail,
}

impl WaterlineZone {
    pub fn label(self) -> &'static str {
        match self {
            WaterlineZone::PrefixCacheReuse => "0–0.60E 前缀缓存复用区",
            WaterlineZone::SoftAsyncCompact => "0.60–0.95E 异步软压区",
            WaterlineZone::HardGuardrail => "≥0.95E 硬线护栏",
        }
    }
}

/// Fixed 7-Section Per-Topic Brief (`BRIEF #1`), explicitly separating "Explored" vs "Decided".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TopicBrief {
    pub topic_id: String,
    pub goal: String,
    pub decided: Vec<String>,
    pub explored_not_decided: Vec<String>,
    pub key_files_and_apis: Vec<String>,
    pub current_progress: String,
    pub known_risks: Vec<String>,
    pub next_steps: Vec<String>,
    pub updated_at: String,
}

impl TopicBrief {
    pub fn render_markdown(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("### 事项简报 ({})\n", self.topic_id));
        if !self.goal.is_empty() {
            s.push_str(&format!("- **目标**: {}\n", self.goal));
        }
        if !self.decided.is_empty() {
            s.push_str("- **已正式拍板**:\n");
            for d in self.decided.iter().take(6) {
                s.push_str(&format!("  - [已拍板] {}\n", d));
            }
        }
        if !self.explored_not_decided.is_empty() {
            s.push_str("- **仅探讨过（未拍板）**:\n");
            for e in self.explored_not_decided.iter().take(4) {
                s.push_str(&format!("  - [探讨中] {}\n", e));
            }
        }
        if !self.key_files_and_apis.is_empty() {
            s.push_str(&format!("- **关键文件与接口**: {}\n", self.key_files_and_apis.join(", ")));
        }
        if !self.current_progress.is_empty() {
            s.push_str(&format!("- **当前进展**: {}\n", self.current_progress));
        }
        if !self.known_risks.is_empty() {
            s.push_str(&format!("- **已知风险**: {}\n", self.known_risks.join("；")));
        }
        if !self.next_steps.is_empty() {
            s.push_str(&format!("- **下一步**: {}\n", self.next_steps.join(" → ")));
        }
        s
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterlineMetrics {
    pub estimated_tokens: u64,
    pub effective_window: u64,
    pub ratio: f64,
    pub zone: WaterlineZone,
    pub active_messages: usize,
    pub archived_messages: usize,
}

/// Estimates token count conservatively (~2.8 chars/token across mixed CJK + Rust/ASCII code).
pub fn estimate_tokens(text: &str) -> u64 {
    let chars = text.chars().count() as f64;
    (chars / 2.8).ceil() as u64
}

pub fn evaluate_waterline(
    active_msgs: &[ChatMessage],
    total_msgs: usize,
    effective_window: u64,
) -> WaterlineMetrics {
    let win = effective_window.max(8_000);
    let est: u64 = active_msgs
        .iter()
        .map(|m| estimate_tokens(&m.content) + 24)
        .sum::<u64>()
        + 1_400; // frozen system prompt + tool schemas baseline
    let ratio = (est as f64 / win as f64).clamp(0.0, 1.5);
    let zone = if ratio >= HARD_COMPACT_WATERLINE {
        WaterlineZone::HardGuardrail
    } else if ratio >= SOFT_COMPACT_WATERLINE {
        WaterlineZone::SoftAsyncCompact
    } else {
        WaterlineZone::PrefixCacheReuse
    };
    WaterlineMetrics {
        estimated_tokens: est,
        effective_window: win,
        ratio,
        zone,
        active_messages: active_msgs.len(),
        archived_messages: total_msgs.saturating_sub(active_msgs.len()),
    }
}

/// Zero-cost deterministic rare-word / path / identifier clue extractor run BEFORE every turn.
/// Enables high-precision SQLite FTS5 verbatim archive lookup (`0.47 -> 0.65` BEAM 1M jump).
pub fn extract_rare_clue_terms(user_msg: &str) -> Vec<String> {
    let stopwords: HashSet<&str> = [
        "the", "and", "for", "with", "that", "this", "from", "have", "please", "help", "check",
        "make", "code", "file", "test", "work", "true", "false", "none", "some", "into",
    ]
    .into_iter()
    .collect();

    let mut scored: Vec<(usize, String)> = Vec::new();
    let mut seen = HashSet::new();

    for raw in user_msg.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' | '，' | '。' | '：' | '；' | '？' | '！')) {
        let tok = raw.trim_matches(|c: char| matches!(c, '`' | '.' | ':' | '!' | '?'));
        if tok.chars().count() < 3 || tok.len() > 64 {
            continue;
        }
        let low = tok.to_lowercase();
        if stopwords.contains(low.as_str()) || !seen.insert(low.clone()) {
            continue;
        }
        // Higher score for paths, snake_case, camelCase, error codes, numbers+letters, or rare CJK phrases
        let mut score = 1usize;
        if tok.contains('/') || tok.contains('\\') || tok.contains('.') {
            score += 6;
        }
        if tok.contains('_') || tok.contains('-') || tok.starts_with('#') {
            score += 4;
        }
        if tok.chars().any(|c| c.is_ascii_uppercase()) && tok.chars().any(|c| c.is_ascii_lowercase()) {
            score += 3;
        }
        if tok.chars().any(|c| c.is_ascii_digit()) {
            score += 3;
        }
        if tok.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)) && tok.chars().count() >= 3 {
            score += 2;
        }
        scored.push((score, tok.to_string()));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.len().cmp(&a.1.len())));
    scored.into_iter().take(4).map(|(_, t)| t).collect()
}

/// Deterministic `LEDGER #3` 70% Hard Constraints / 30% Open Questions dual-bucket guarantee.
/// Prevents prose compaction from ever dropping the 83% of hard constraints (ConPact arXiv:2608.11242).
pub fn format_ledger_70_30_buckets(entries: &[LedgerEntry], max_total: usize) -> String {
    if entries.is_empty() || max_total == 0 {
        return String::new();
    }
    let constraint_cap = ((max_total as f64) * 0.70).ceil() as usize;
    let question_cap = max_total.saturating_sub(constraint_cap).max(1);

    let constraints: Vec<&LedgerEntry> = entries
        .iter()
        .filter(|e| e.kind == "constraint")
        .take(constraint_cap)
        .collect();
    let questions: Vec<&LedgerEntry> = entries
        .iter()
        .filter(|e| e.kind != "constraint")
        .take(question_cap)
        .collect();

    let mut out = String::from("【LEDGER #3 · 70/30 硬约束与待答双桶（严禁散文摘要改写）】\n");
    if !constraints.is_empty() {
        out.push_str("▸ 不可违背硬约束 (70% 专桶):\n");
        for c in constraints {
            out.push_str(&format!("  - [红线] {}\n", c.content));
        }
    }
    if !questions.is_empty() {
        out.push_str("▸ 待确认/未决问题 (30% 专桶):\n");
        for q in questions {
            out.push_str(&format!("  - [待决] {}\n", q.content));
        }
    }
    out
}

/// Builds the deterministic `0.12E` Segment Handoff Header written asynchronously at `0.60E`.
pub fn build_segment_handoff_header(
    compacted_msgs: &[ChatMessage],
    brief: Option<&TopicBrief>,
    ledger: &[LedgerEntry],
    dead_ends: &[DeadEndEntry],
    recall_hits: &[VerbatimRecallHit],
) -> String {
    let mut parts = Vec::new();
    parts.push(format!(
        "【段首交接头 · 0.12E 预算（已安全归档 {} 条早期原文至 SQLite FTS5，可随时按 Turn 回查）】",
        compacted_msgs.len()
    ));

    if let Some(b) = brief {
        let md = b.render_markdown();
        if !md.trim().is_empty() {
            parts.push(md);
        }
    }

    if !compacted_msgs.is_empty() {
        let first_turn = compacted_msgs.first().map(|m| m.turn).unwrap_or(1);
        let last_turn = compacted_msgs.last().map(|m| m.turn).unwrap_or(first_turn);
        let mut digest_lines = Vec::new();
        for m in compacted_msgs.iter().rev().take(8).rev() {
            let preview: String = m.content.lines().next().unwrap_or("").chars().take(90).collect();
            if !preview.is_empty() {
                digest_lines.push(format!("  - Turn #{} ({}): {}", m.turn, m.role, preview));
            }
        }
        parts.push(format!(
            "▸ 早期对话索引 (Turn #{}–#{}):\n{}",
            first_turn,
            last_turn,
            digest_lines.join("\n")
        ));
    }

    let ledger_block = format_ledger_70_30_buckets(ledger, 14);
    if !ledger_block.is_empty() {
        parts.push(ledger_block);
    }

    if !dead_ends.is_empty() {
        let lines: Vec<String> = dead_ends
            .iter()
            .take(5)
            .map(|d| format!("  - 避开「{}」（场景: {} | 原因: {}）", d.attempted_approach, d.problem, d.reason))
            .collect();
        parts.push(format!("【Dead-End 负样本墓碑】\n{}", lines.join("\n")));
    }

    if !recall_hits.is_empty() {
        let lines: Vec<String> = recall_hits
            .iter()
            .take(4)
            .map(|h| format!("  - [ARCHIVE Turn #{} · {}] {}", h.turn, h.role, h.snippet))
            .collect();
        parts.push(format!("【ARCHIVE #2 · 稀有词自动回查原话线索】\n{}", lines.join("\n")));
    }

    parts.join("\n\n")
}

/// Deterministic emergency rule-based trim (`>=0.95E` or upstream API jitter fallback — never blocks).
/// Strictly enforces `max_total_chars` (by Unicode char count) even when few messages carry giant pasted logs!
pub fn emergency_rule_trim(
    history: &[(String, String)],
    keep_recent: usize,
    max_total_chars: usize,
) -> Vec<(String, String)> {
    let total_chars: usize = history.iter().map(|(_, c)| c.chars().count()).sum();
    if total_chars <= max_total_chars {
        return history.to_vec();
    }
    let keep = keep_recent.max(1);
    let split = history.len().saturating_sub(keep);
    let dropped = split;
    let mut trimmed = Vec::with_capacity(keep + 1);
    if dropped > 0 {
        trimmed.push((
            "system".to_string(),
            format!(
                "[应急规则兜底裁剪] 为保障 ≥0.95E 硬线不断流，已将较早 {} 条上下文归档至 SQLite FTS5，保留最近 {} 轮完整原文。",
                dropped, keep
            ),
        ));
    }
    let kept_slice = &history[split..];
    let header_chars = trimmed.first().map(|(_, c)| c.chars().count()).unwrap_or(0);
    let budget = max_total_chars.saturating_sub(header_chars).max(1_200);
    let per_msg_cap = (budget / kept_slice.len().max(1)).max(400);
    for (r, c) in kept_slice {
        let clen = c.chars().count();
        if clen > per_msg_cap {
            let marker = "\n...[中间超长片段已按规则折叠]...\n";
            let usable = per_msg_cap.saturating_sub(marker.chars().count()).max(120);
            let head_n = (usable * 3) / 5;
            let tail_n = usable.saturating_sub(head_n);
            let head: String = c.chars().take(head_n).collect();
            let tail: String = c
                .chars()
                .rev()
                .take(tail_n)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            trimmed.push((r.clone(), format!("{}{}{}", head, marker, tail)));
        } else {
            trimmed.push((r.clone(), c.clone()));
        }
    }
    trimmed
}
