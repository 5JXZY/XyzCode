//! XyzCode v3.1 Pure-Rust Epistemic Memory Kernel (0 Docker · 0 Python · <5ms SQLite WAL+FTS5).
//!
//! Synthesizes 17 verified algorithmic insights into a 100% original Pure-Rust memory substrate:
//! - 4+1 Layered Memory: World Facts, Experiences, Hard Constraints, Dead-Ends, + Procedural Skills
//! - Evidence-Backed Observations (`proof_count` + exact quotes; refined, never silently overwritten)
//! - Memory Defense 45-Pattern Secret/PII Scanner with Luhn bank-card verification (`Allow`/`Redact`/`Block`)
//! - 4-Way Parallel Recall (IDF-selective FTS5 BM25 + CJK 2-gram local semantic + 2-hop graph + CN/EN temporal)
//! - Rank-Space RRF Boosting (`1/(k + rank/divisor)` — immune to score-space cap collapse)
//! - Dual Fusion: RRF for normal recall vs `interleave_fusion` (round-robin) for dedup/consolidation
//! - `SearchTrace` X-Ray with transparent 4-arm ranks and `WeightComponents`
//! - 0-Token Triage with `stated_after` temporal immutability guard
//! - `RetractedGrounding` & deterministic `drop_inline_citations` for zero stale-citation hallucination
//! - Halving-Width Poison-Pill Folding (`base >> retry_count`) for resilient background batching
//! - Namespace-Aware Trigram Fuzzy Tag Resolution with empty-expansion security guard
//! - Undoable `CausalLinkDescriptor` archive & `generation_id` bank-life epoch guard

use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

// ============================================================================
// 1. Core Epistemic Data Models (4+1 Layers, Observations, Entities, Edges)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryFactType {
    /// Objective world / repository / case facts.
    World,
    /// Agent's own execution episodes and work-piece outcomes.
    Experience,
    /// Non-negotiable hard constraints & user decisions.
    Constraint,
    /// Verified dead-ends / pitfalls to avoid repeating.
    DeadEnd,
    /// XyzCode-exclusive 5th layer: machine/UI/shell/browser procedural skill muscle memory.
    Procedural,
}

impl MemoryFactType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Experience => "experience",
            Self::Constraint => "constraint",
            Self::DeadEnd => "dead_end",
            Self::Procedural => "procedural",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "experience" => Self::Experience,
            "constraint" => Self::Constraint,
            "dead_end" | "deadend" => Self::DeadEnd,
            "procedural" | "skill" => Self::Procedural,
            _ => Self::World,
        }
    }

    pub fn zh_label(self) -> &'static str {
        match self {
            Self::World => "客观事实",
            Self::Experience => "亲历经验",
            Self::Constraint => "硬约束",
            Self::DeadEnd => "踩坑墓碑",
            Self::Procedural => "肌肉操作",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Live,
    Invalidated,
    Archived,
}

impl MemoryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Invalidated => "invalidated",
            Self::Archived => "archived",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "invalidated" => Self::Invalidated,
            "archived" => Self::Archived,
            _ => Self::Live,
        }
    }
}

/// Three-axis epistemic personality controlling how Reflect & Red-Blue Roundtable reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpistemicDisposition {
    /// 1 (trusting) ..= 5 (highly skeptical, demands evidence)
    pub skepticism: u8,
    /// 1 (interpretive/creative) ..= 5 (strictly literal, verbatim wording)
    pub literalism: u8,
    /// 1 (purely analytical) ..= 5 (deeply empathetic / emotional nuance)
    pub empathy: u8,
}

impl Default for EpistemicDisposition {
    fn default() -> Self {
        Self {
            skepticism: 3,
            literalism: 3,
            empathy: 3,
        }
    }
}

impl EpistemicDisposition {
    pub fn clamped(skepticism: u8, literalism: u8, empathy: u8) -> Self {
        Self {
            skepticism: skepticism.clamp(1, 5),
            literalism: literalism.clamp(1, 5),
            empathy: empathy.clamp(1, 5),
        }
    }

    pub fn prompt_hint(self) -> String {
        format!(
            "认识论视角参数：怀疑度 {}/5（{}）｜字面严谨度 {}/5（{}）｜共情度 {}/5（{}）",
            self.skepticism,
            if self.skepticism >= 4 {
                "严格查证每条论断，无证据不轻信"
            } else if self.skepticism <= 2 {
                "鼓励发散探索与合理假设"
            } else {
                "平衡查证与推进效率"
            },
            self.literalism,
            if self.literalism >= 4 {
                "忠实原文措辞与精确条款/符号"
            } else if self.literalism <= 2 {
                "注重言外之意与潜台词"
            } else {
                "兼顾精确与意会"
            },
            self.empathy,
            if self.empathy >= 4 {
                "高度关注受众情绪、动机与体验"
            } else if self.empathy <= 2 {
                "客观冷静、以事实与逻辑优先"
            } else {
                "兼顾理性与人性化表达"
            },
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryBankMeta {
    pub bank_id: String,
    pub name: String,
    pub profession_id: String,
    /// Read-only Knowledge Bank: agents may recall/read, NEVER mutate or pollute.
    pub read_only: bool,
    /// Minted on creation; prevents stale async jobs from writing ghost rows into a recreated bank.
    pub generation_id: String,
    pub disposition: EpistemicDisposition,
    /// Controlled entity taxonomy for this profession/bank.
    pub entity_labels: Vec<String>,
    /// Instructions delivered to external MCP clients on `initialize`.
    pub mcp_instructions: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryUnit {
    pub id: String,
    pub bank_id: String,
    pub fact_type: MemoryFactType,
    pub content: String,
    pub context: String,
    pub tags: Vec<String>,
    pub occurred_start: Option<String>,
    pub occurred_end: Option<String>,
    /// Per-message exact RFC3339 timestamp (never collapsed to session start!).
    pub mentioned_at: String,
    pub source_session_id: Option<String>,
    pub source_turn: Option<u32>,
    pub confidence: f64,
    pub proof_count: u32,
    pub generation_id: String,
    pub status: MemoryStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceQuote {
    pub unit_id: String,
    pub quote: String,
    pub mentioned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryObservation {
    pub id: String,
    pub bank_id: String,
    pub claim: String,
    pub proof_count: u32,
    pub confidence: f64,
    pub evidence: Vec<EvidenceQuote>,
    pub tags: Vec<String>,
    pub last_mentioned_at: String,
    pub retracted_at: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntity {
    pub id: String,
    pub bank_id: String,
    /// Native script preserved (`张伟` stays `张伟`).
    pub canonical_name: String,
    pub label: String,
    pub aliases: Vec<String>,
    pub mention_count: u32,
}

/// Undoable causal edge descriptor snapshotted when a memory unit is invalidated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CausalLinkDescriptor {
    pub from_unit_id: String,
    pub to_unit_id: String,
    pub link_type: String,
    pub weight: f64,
}

pub const ALLOWED_EDGE_TYPES: &[&str] = &[
    "caused_by",
    "mitigates",
    "supersedes",
    "relates_to",
    "temporal_next",
];

impl CausalLinkDescriptor {
    pub fn validated(from: &str, to: &str, link_type: &str, weight: f64) -> Option<Self> {
        if from.trim().is_empty() || to.trim().is_empty() || from == to {
            return None; // Self-loops forbidden by design!
        }
        let lt = if ALLOWED_EDGE_TYPES.contains(&link_type) {
            link_type
        } else {
            "caused_by"
        };
        Some(Self {
            from_unit_id: from.to_string(),
            to_unit_id: to.to_string(),
            link_type: lt.to_string(),
            weight: weight.clamp(0.05, 10.0),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankDirective {
    pub id: String,
    pub bank_id: String,
    pub title: String,
    pub rule: String,
    pub priority: u8,
    pub enabled: bool,
    pub created_at: String,
}

// ============================================================================
// 2. Memory Defense: 45-Pattern Secret & PII Scanner (with Luhn Card Check)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryDefenseAction {
    Allow,
    Redact,
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDefensePolicy {
    pub enabled: bool,
    pub action: MemoryDefenseAction,
    pub excluded_types: Vec<String>,
}

impl Default for MemoryDefensePolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            action: MemoryDefenseAction::Redact,
            excluded_types: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDefenseResult {
    pub action: MemoryDefenseAction,
    pub sanitized_content: String,
    pub matched_types: Vec<String>,
    pub hit_count: usize,
}

/// Luhn checksum for 13-19 digit bank/credit card numbers (prevents order-ID false positives).
pub fn luhn_valid(digits_str: &str) -> bool {
    let digits: Vec<u32> = digits_str
        .chars()
        .filter(|c| c.is_ascii_digit())
        .filter_map(|c| c.to_digit(10))
        .collect();
    if digits.len() < 13 || digits.len() > 19 {
        return false;
    }
    // Reject trivial repeated digits like 0000000000000000
    if digits.iter().all(|&d| d == digits[0]) {
        return false;
    }
    let mut sum = 0u32;
    let mut double = false;
    for &d in digits.iter().rev() {
        let mut v = d;
        if double {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
        double = !double;
    }
    sum % 10 == 0
}

fn memory_defense_patterns() -> &'static Vec<(&'static str, Regex)> {
    static PATS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATS.get_or_init(|| {
        let raw: &[(&str, &str)] = &[
            // --- VCS & Cloud Tokens (1-18) ---
            ("github_pat_classic", r"\bgh[pousr]_[A-Za-z0-9_]{30,}\b"),
            ("github_pat_fine", r"\bgithub_pat_[A-Za-z0-9_]{22,}\b"),
            ("gitlab_pat", r"\bglpat-[A-Za-z0-9\-_]{20,}\b"),
            ("openai_key", r"\bsk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9\-_]{20,}\b"),
            ("anthropic_key", r"\bsk-ant-[A-Za-z0-9\-_]{20,}\b"),
            ("google_api_key", r"\bAIza[0-9A-Za-z\-_]{35}\b"),
            ("aws_access_key", r"\b(?:AKIA|ASIA|AGPA|AIDA)[0-9A-Z]{16}\b"),
            ("aws_secret_assign", r#"(?i)aws_secret_access_key\s*[:=]\s*['"]?[A-Za-z0-9/+=]{40}['"]?"#),
            ("azure_sas_sig", r"(?i)sig=[A-Za-z0-9%+/]{32,}"),
            ("gcp_service_account", r#""private_key_id"\s*:\s*"[0-9a-f]{40}""#),
            ("stripe_secret_key", r"\b(?:sk|rk)_(?:live|test)_[0-9A-Za-z]{20,}\b"),
            ("stripe_webhook_secret", r"\bwhsec_[0-9A-Za-z]{24,}\b"),
            ("slack_token", r"\bxox[baprs]-[0-9A-Za-z\-]{10,}\b"),
            ("slack_webhook", r"https://hooks\.slack\.com/services/T[A-Z0-9]+/B[A-Z0-9]+/[A-Za-z0-9]+"),
            ("discord_webhook", r"https://discord(?:app)?\.com/api/webhooks/\d+/[A-Za-z0-9_\-]+"),
            ("telegram_bot_token", r"\b\d{8,10}:AA[A-Za-z0-9_\-]{33}\b"),
            ("huggingface_token", r"\bhf_[A-Za-z0-9]{25,}\b"),
            ("npm_token", r"\bnpm_[A-Za-z0-9]{30,}\b"),
            // --- Package / SaaS / Comms Keys (19-32) ---
            ("pypi_token", r"\bpypi-[A-Za-z0-9\-_]{40,}\b"),
            ("docker_pat", r"\bdckr_pat_[A-Za-z0-9\-_]{20,}\b"),
            ("sendgrid_key", r"\bSG\.[A-Za-z0-9\-_]{20,}\.[A-Za-z0-9\-_]{20,}\b"),
            ("twilio_api_key", r"\bSK[0-9a-fA-F]{32}\b"),
            ("mailgun_key", r"\bkey-[0-9a-f]{32}\b"),
            ("datadog_key", r#"(?i)(?:dd_api_key|datadog_api_key)\s*[:=]\s*['"]?[0-9a-f]{32}['"]?"#),
            ("cloudflare_token", r#"(?i)cloudflare_api_token\s*[:=]\s*['"]?[A-Za-z0-9_\-]{35,}['"]?"#),
            ("vercel_token", r#"(?i)vercel_token\s*[:=]\s*['"]?[A-Za-z0-9]{20,}['"]?"#),
            ("supabase_service_key", r#"(?i)supabase_service_role_key\s*[:=]\s*['"]?[A-Za-z0-9._\-]{30,}['"]?"#),
            ("linear_api_key", r"\blin_api_[A-Za-z0-9]{32,}\b"),
            ("notion_secret", r"\b(?:secret|ntn)_[A-Za-z0-9]{35,}\b"),
            ("deepseek_key", r#"(?i)deepseek_api_key\s*[:=]\s*['"]?sk-[A-Za-z0-9]{20,}['"]?"#),
            ("feishu_webhook", r"https://open\.feishu\.cn/open-apis/bot/v2/hook/[0-9a-f\-]{30,}"),
            ("dingtalk_webhook", r"https://oapi\.dingtalk\.com/robot/send\?access_token=[0-9a-f]{40,}"),
            // --- Cryptographic Material & Auth Headers (33-40) ---
            ("pem_private_key", r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----[\s\S]*?-----END (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----"),
            ("jwt_token", r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\b"),
            ("db_uri_password", r"\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis|amqp)://[^:\s/@]+:[^@\s/]+@[^\s]+"),
            ("bearer_header", r"(?i)Authorization\s*:\s*Bearer\s+[A-Za-z0-9._\-]{20,}"),
            ("basic_auth_header", r"(?i)Authorization\s*:\s*Basic\s+[A-Za-z0-9+/=]{16,}"),
            ("generic_secret_env", r#"(?i)\b(?:API_SECRET|CLIENT_SECRET|DB_PASSWORD|PRIVATE_KEY|SIGNING_SECRET|ACCESS_TOKEN)\s*[:=]\s*['"]?[A-Za-z0-9._\-/+=]{14,}['"]?"#),
            ("eth_private_key", r#"(?i)(?:private_key|eth_key|wallet_key)\s*[:=]\s*['"]?0x[0-9a-f]{64}['"]?"#),
            ("ssh_private_key_header", r"-----BEGIN OPENSSH PRIVATE KEY-----"),
            // --- High-Precision PII (41-45; bank card uses dedicated Luhn check below) ---
            ("cn_id_card", r"\b[1-9]\d{5}(?:19|20)\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\d|3[01])\d{3}[\dXx]\b"),
            ("cn_mobile", r"\b1[3-9]\d{9}\b"),
            ("us_ssn", r"\b\d{3}-\d{2}-\d{4}\b"),
            ("iban", r"\b[A-Z]{2}\d{2}[A-Z0-9]{11,30}\b"),
            ("email_address", r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b"),
        ];
        raw.iter()
            .filter_map(|(name, pat)| Regex::new(pat).ok().map(|re| (*name, re)))
            .collect()
    })
}

/// Screens text before persisting into long-term Epistemic Memory.
/// Runs 45 regex rules + Luhn-verified card check in microseconds with 0 LLM calls.
pub fn screen_memory_defense(content: &str, policy: &MemoryDefensePolicy) -> MemoryDefenseResult {
    if !policy.enabled || policy.action == MemoryDefenseAction::Allow || content.is_empty() {
        return MemoryDefenseResult {
            action: MemoryDefenseAction::Allow,
            sanitized_content: content.to_string(),
            matched_types: Vec::new(),
            hit_count: 0,
        };
    }

    let excluded: HashSet<&str> = policy.excluded_types.iter().map(|s| s.as_str()).collect();
    let mut sanitized = content.to_string();
    let mut matched = Vec::new();
    let mut matched_set = HashSet::new();
    let mut hits = 0usize;

    for (rule_name, re) in memory_defense_patterns() {
        if excluded.contains(*rule_name) {
            continue;
        }
        let count = re.find_iter(&sanitized).count();
        if count > 0 {
            hits += count;
            if matched_set.insert((*rule_name).to_string()) {
                matched.push((*rule_name).to_string());
            }
            if policy.action == MemoryDefenseAction::Redact {
                let tag = format!("[REDACTED:{}]", rule_name);
                sanitized = re.replace_all(&sanitized, tag.as_str()).into_owned();
            }
        }
    }

    // Rule #46: Luhn-validated payment/bank card numbers (13-19 digits, optional spaces/dashes)
    if !excluded.contains("bank_card") {
        static CARD_RE: OnceLock<Regex> = OnceLock::new();
        let card_re = CARD_RE.get_or_init(|| {
            Regex::new(r"\b(?:\d[ -]?){13,19}\b").unwrap()
        });
        let candidates: Vec<String> = card_re
            .find_iter(&sanitized)
            .map(|m| m.as_str().to_string())
            .filter(|s| luhn_valid(s))
            .collect();
        for c in candidates {
            hits += 1;
            if matched_set.insert("bank_card".to_string()) {
                matched.push("bank_card".to_string());
            }
            if policy.action == MemoryDefenseAction::Redact {
                sanitized = sanitized.replacen(&c, "[REDACTED:bank_card]", 1);
            }
        }
    }

    if hits == 0 {
        MemoryDefenseResult {
            action: MemoryDefenseAction::Allow,
            sanitized_content: content.to_string(),
            matched_types: Vec::new(),
            hit_count: 0,
        }
    } else {
        MemoryDefenseResult {
            action: policy.action,
            sanitized_content: if policy.action == MemoryDefenseAction::Block {
                String::new()
            } else {
                sanitized
            },
            matched_types: matched,
            hit_count: hits,
        }
    }
}

// ============================================================================
// 3. Multilingual Tokenization, CJK 2-Gram & Trigram Similarity, IDF Pruning
// ============================================================================

/// Extracts normalized search tokens (ASCII words + CJK 2-grams/3-grams).
pub fn extract_multilingual_terms(text: &str) -> Vec<String> {
    let mut terms = Vec::new();
    let mut seen = HashSet::new();

    // ASCII/alphanumeric words
    let mut buf = String::new();
    let mut cjk_run: Vec<char> = Vec::new();

    let flush_ascii = |buf: &mut String, terms: &mut Vec<String>, seen: &mut HashSet<String>| {
        if buf.len() >= 2 {
            let low = buf.to_ascii_lowercase();
            if seen.insert(low.clone()) {
                terms.push(low);
            }
        }
        buf.clear();
    };
    let flush_cjk = |run: &mut Vec<char>, terms: &mut Vec<String>, seen: &mut HashSet<String>| {
        if run.len() == 1 {
            let s: String = run.iter().collect();
            if seen.insert(s.clone()) {
                terms.push(s);
            }
        } else if run.len() >= 2 {
            for w in run.windows(2) {
                let s: String = w.iter().collect();
                if seen.insert(s.clone()) {
                    terms.push(s);
                }
            }
        }
        run.clear();
    };

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            if !cjk_run.is_empty() {
                flush_cjk(&mut cjk_run, &mut terms, &mut seen);
            }
            buf.push(ch);
        } else if ('\u{4E00}'..='\u{9FFF}').contains(&ch) {
            if !buf.is_empty() {
                flush_ascii(&mut buf, &mut terms, &mut seen);
            }
            cjk_run.push(ch);
        } else {
            if !buf.is_empty() {
                flush_ascii(&mut buf, &mut terms, &mut seen);
            }
            if !cjk_run.is_empty() {
                flush_cjk(&mut cjk_run, &mut terms, &mut seen);
            }
        }
    }
    if !buf.is_empty() {
        flush_ascii(&mut buf, &mut terms, &mut seen);
    }
    if !cjk_run.is_empty() {
        flush_cjk(&mut cjk_run, &mut terms, &mut seen);
    }
    terms
}

/// Pure-Rust zero-model local semantic similarity combining word & CJK 2-gram Jaccard + Dice.
pub fn local_semantic_similarity(a: &str, b: &str) -> f64 {
    let ta: HashSet<String> = extract_multilingual_terms(a).into_iter().collect();
    let tb: HashSet<String> = extract_multilingual_terms(b).into_iter().collect();
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let inter = ta.intersection(&tb).count() as f64;
    if inter == 0.0 {
        return 0.0;
    }
    let dice = (2.0 * inter) / (ta.len() as f64 + tb.len() as f64);
    let jaccard = inter / (ta.len() as f64 + tb.len() as f64 - inter);
    (0.6 * dice + 0.4 * jaccard).clamp(0.0, 1.0)
}

/// Postgres `pg_trgm`-compatible character trigram similarity (for fuzzy tag & entity matching).
pub fn trigram_similarity(a: &str, b: &str) -> f64 {
    fn trigrams(s: &str) -> HashSet<String> {
        let norm = format!("  {} ", s.trim().to_lowercase());
        let chars: Vec<char> = norm.chars().collect();
        if chars.len() < 3 {
            return HashSet::new();
        }
        chars.windows(3).map(|w| w.iter().collect()).collect()
    }
    let ga = trigrams(a);
    let gb = trigrams(b);
    if ga.is_empty() || gb.is_empty() {
        return 0.0;
    }
    let inter = ga.intersection(&gb).count() as f64;
    let union = ga.union(&gb).count() as f64;
    if union <= 0.0 {
        0.0
    } else {
        inter / union
    }
}

/// IDF-aware selective BM25 query term pruning (`bm25_term_selection.py` pattern):
/// Keeps the lowest document-frequency (highest-signal) terms while preserving relative order,
/// and ALWAYS keeps at least the rarest term so a common-word query never empties out.
pub fn select_idf_selective_terms(
    tokens: &[String],
    doc_freqs: &HashMap<String, f64>,
    max_terms: usize,
    max_doc_freq: f64,
) -> Vec<String> {
    if tokens.is_empty() {
        return Vec::new();
    }
    let stopwords: HashSet<&str> = [
        "the", "and", "for", "with", "that", "this", "from", "have", "what", "when", "where",
        "how", "are", "was", "were", "can", "will", "please", "我们", "你们", "这个", "那个",
        "什么", "怎么", "可以", "一下", "帮我", "请问", "就是",
    ]
    .into_iter()
    .collect();

    let mut scored: Vec<(f64, usize)> = tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| !stopwords.contains(t.as_str()))
        .map(|(idx, t)| {
            let df = *doc_freqs.get(t).unwrap_or(&0.0);
            (df, idx)
        })
        .collect();

    if scored.is_empty() {
        return tokens.iter().take(max_terms.max(1)).cloned().collect();
    }

    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut kept: Vec<(f64, usize)> = scored
        .iter()
        .copied()
        .filter(|(df, _)| *df <= max_doc_freq)
        .collect();
    if kept.is_empty() {
        kept.push(scored[0]); // Always preserve at least the single rarest term!
    }
    if max_terms > 0 && kept.len() > max_terms {
        kept.truncate(max_terms);
    }
    kept.sort_by_key(|(_, idx)| *idx); // Restore original order for readable traces
    kept.into_iter().map(|(_, idx)| tokens[idx].clone()).collect()
}

// ============================================================================
// 4. Chinese + English Temporal Window Parser (0-Token Pure Rust)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemporalWindow {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub matched_phrase: String,
}

/// Parses Chinese & English temporal cues into an explicit UTC `[start, end]` range.
pub fn parse_temporal_window(query: &str, now: DateTime<Utc>) -> Option<TemporalWindow> {
    let q = query.trim();
    let ql = q.to_ascii_lowercase();
    let today_start = Utc
        .with_ymd_and_hms(now.year(), now.month(), now.day(), 0, 0, 0)
        .single()?;
    let today_end = today_start + Duration::days(1) - Duration::seconds(1);

    // 1. Explicit ISO date YYYY-MM-DD
    static ISO_DATE_RE: OnceLock<Regex> = OnceLock::new();
    let iso_re = ISO_DATE_RE.get_or_init(|| Regex::new(r"\b(20\d{2})-(\d{1,2})-(\d{1,2})\b").unwrap());
    if let Some(cap) = iso_re.captures(q) {
        if let (Ok(y), Ok(m), Ok(d)) = (
            cap[1].parse::<i32>(),
            cap[2].parse::<u32>(),
            cap[3].parse::<u32>(),
        ) {
            if let Some(nd) = NaiveDate::from_ymd_opt(y, m, d) {
                let s = nd.and_hms_opt(0, 0, 0)?.and_utc();
                let e = nd.and_hms_opt(23, 59, 59)?.and_utc();
                return Some(TemporalWindow {
                    start: s,
                    end: e,
                    matched_phrase: cap[0].to_string(),
                });
            }
        }
    }

    // 2. Explicit Chinese year-month: 2026年11月
    static CN_YM_RE: OnceLock<Regex> = OnceLock::new();
    let cn_ym = CN_YM_RE.get_or_init(|| Regex::new(r"(20\d{2})年(\d{1,2})月").unwrap());
    if let Some(cap) = cn_ym.captures(q) {
        if let (Ok(y), Ok(m)) = (cap[1].parse::<i32>(), cap[2].parse::<u32>()) {
            if let Some(s_d) = NaiveDate::from_ymd_opt(y, m, 1) {
                let next_m = if m == 12 {
                    NaiveDate::from_ymd_opt(y + 1, 1, 1)
                } else {
                    NaiveDate::from_ymd_opt(y, m + 1, 1)
                };
                if let Some(nd_end) = next_m {
                    return Some(TemporalWindow {
                        start: s_d.and_hms_opt(0, 0, 0)?.and_utc(),
                        end: nd_end.and_hms_opt(0, 0, 0)?.and_utc() - Duration::seconds(1),
                        matched_phrase: cap[0].to_string(),
                    });
                }
            }
        }
    }

    // 3. Relative N days: 最近3天 / 过去7天 / last 5 days / past 14 days
    static CN_NDAYS_RE: OnceLock<Regex> = OnceLock::new();
    let cn_nd = CN_NDAYS_RE.get_or_init(|| Regex::new(r"(?:最近|过去|近)(\d{1,3})\s*天").unwrap());
    if let Some(cap) = cn_nd.captures(q) {
        if let Ok(days) = cap[1].parse::<i64>() {
            let d = days.clamp(1, 365);
            return Some(TemporalWindow {
                start: today_start - Duration::days(d),
                end: today_end,
                matched_phrase: cap[0].to_string(),
            });
        }
    }
    static EN_NDAYS_RE: OnceLock<Regex> = OnceLock::new();
    let en_nd = EN_NDAYS_RE.get_or_init(|| Regex::new(r"(?:last|past)\s+(\d{1,3})\s+days?").unwrap());
    if let Some(cap) = en_nd.captures(&ql) {
        if let Ok(days) = cap[1].parse::<i64>() {
            let d = days.clamp(1, 365);
            return Some(TemporalWindow {
                start: today_start - Duration::days(d),
                end: today_end,
                matched_phrase: cap[0].to_string(),
            });
        }
    }

    // 4. Common CN/EN relative anchors
    if q.contains("今天") || q.contains("今日") || ql.contains("today") {
        return Some(TemporalWindow {
            start: today_start,
            end: today_end,
            matched_phrase: "今天/today".to_string(),
        });
    }
    if q.contains("昨天") || q.contains("昨日") || ql.contains("yesterday") {
        let s = today_start - Duration::days(1);
        return Some(TemporalWindow {
            start: s,
            end: today_start - Duration::seconds(1),
            matched_phrase: "昨天/yesterday".to_string(),
        });
    }
    if q.contains("前天") {
        let s = today_start - Duration::days(2);
        return Some(TemporalWindow {
            start: s,
            end: today_start - Duration::days(1) - Duration::seconds(1),
            matched_phrase: "前天".to_string(),
        });
    }
    if q.contains("本周") || q.contains("这周") || ql.contains("this week") {
        let wd = now.weekday().num_days_from_monday() as i64;
        return Some(TemporalWindow {
            start: today_start - Duration::days(wd),
            end: today_end,
            matched_phrase: "本周/this week".to_string(),
        });
    }
    if q.contains("上周") || q.contains("上星期") || ql.contains("last week") {
        let wd = now.weekday().num_days_from_monday() as i64;
        let this_mon = today_start - Duration::days(wd);
        return Some(TemporalWindow {
            start: this_mon - Duration::days(7),
            end: this_mon - Duration::seconds(1),
            matched_phrase: "上周/last week".to_string(),
        });
    }
    if q.contains("上个月") || q.contains("上月") || ql.contains("last month") {
        let (py, pm) = if now.month() == 1 {
            (now.year() - 1, 12)
        } else {
            (now.year(), now.month() - 1)
        };
        let s = NaiveDate::from_ymd_opt(py, pm, 1)?.and_hms_opt(0, 0, 0)?.and_utc();
        let e = NaiveDate::from_ymd_opt(now.year(), now.month(), 1)?
            .and_hms_opt(0, 0, 0)?
            .and_utc()
            - Duration::seconds(1);
        return Some(TemporalWindow {
            start: s,
            end: e,
            matched_phrase: "上个月/last month".to_string(),
        });
    }
    if q.contains("上季度") || ql.contains("last quarter") {
        return Some(TemporalWindow {
            start: today_start - Duration::days(90),
            end: today_end,
            matched_phrase: "上季度/last quarter".to_string(),
        });
    }
    if q.contains("去年") || ql.contains("last year") {
        let py = now.year() - 1;
        let s = NaiveDate::from_ymd_opt(py, 1, 1)?.and_hms_opt(0, 0, 0)?.and_utc();
        let e = NaiveDate::from_ymd_opt(py, 12, 31)?.and_hms_opt(23, 59, 59)?.and_utc();
        return Some(TemporalWindow {
            start: s,
            end: e,
            matched_phrase: "去年/last year".to_string(),
        });
    }
    None
}

// ============================================================================
// 5. 4-Way Fusion: Rank-Space RRF Boost + Interleave Fusion + SearchTrace X-Ray
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetrievalArm {
    Semantic,
    Bm25,
    Graph,
    Temporal,
}

impl RetrievalArm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Bm25 => "bm25",
            Self::Graph => "graph",
            Self::Temporal => "temporal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostLevel {
    Low,
    Medium,
    High,
}

impl BoostLevel {
    pub fn rank_divisor(self) -> f64 {
        match self {
            Self::Low => 2.0,
            Self::Medium => 4.0,
            Self::High => 8.0,
        }
    }

    pub fn additive(self) -> f64 {
        match self {
            Self::Low => 0.05,
            Self::Medium => 0.20,
            Self::High => 0.50,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmCandidate {
    pub unit_id: String,
    pub arm: RetrievalArm,
    pub raw_score: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WeightComponents {
    pub activation: f64,
    pub semantic_similarity: f64,
    pub recency: f64,
    pub frequency: f64,
    pub final_weight: f64,
}

impl WeightComponents {
    pub fn compute(activation: f64, semantic: f64, recency: f64, frequency: f64) -> Self {
        let a = activation.clamp(0.0, 2.0);
        let s = semantic.clamp(0.0, 1.0);
        let r = recency.clamp(0.0, 1.0);
        let f = frequency.clamp(0.0, 1.0);
        let final_weight = 0.30 * a.min(1.0) + 0.30 * s + 0.25 * r + 0.15 * f;
        Self {
            activation: a,
            semantic_similarity: s,
            recency: r,
            frequency: f,
            final_weight,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergedCandidate {
    pub unit_id: String,
    pub rrf_score: f64,
    pub boosted_score: f64,
    pub rrf_rank: usize,
    pub source_ranks: BTreeMap<String, usize>,
    pub arm_scores: BTreeMap<String, f64>,
}

/// Rank-space RRF boosting (`recall_boost.py` math):
/// Replaces `1/(k + rank)` with `1/(k + rank / divisor)` so boosted rank `r` beats unboosted `s`
/// iff `r < divisor * s` — mathematically independent of `k` and candidate pool size!
pub fn boosted_rrf_score(
    candidate: &MergedCandidate,
    boosts: &HashMap<RetrievalArm, BoostLevel>,
    k: f64,
) -> f64 {
    if boosts.is_empty() {
        return candidate.rrf_score;
    }
    let mut delta = 0.0;
    for (arm, level) in boosts {
        if let Some(&rank) = candidate.source_ranks.get(arm.as_str()) {
            let r = rank as f64;
            let div = level.rank_divisor();
            delta += (1.0 / (k + r / div)) - (1.0 / (k + r));
        }
    }
    candidate.rrf_score + delta
}

/// Standard 4-way Reciprocal Rank Fusion with optional rank-space boosts and per-source cap.
/// Preserves every arm's individual raw score & rank on the merged candidate (fixes multi-arm score loss).
pub fn reciprocal_rank_fusion(
    arms: &[(RetrievalArm, Vec<ArmCandidate>)],
    boosts: &HashMap<RetrievalArm, BoostLevel>,
    per_arm_cap: usize,
    k: f64,
) -> Vec<MergedCandidate> {
    let mut rrf_scores: HashMap<String, f64> = HashMap::new();
    let mut source_ranks: HashMap<String, BTreeMap<String, usize>> = HashMap::new();
    let mut arm_scores: HashMap<String, BTreeMap<String, f64>> = HashMap::new();

    for (arm, list) in arms {
        let cap = if per_arm_cap == 0 { list.len() } else { per_arm_cap.min(list.len()) };
        for (idx, item) in list.iter().take(cap).enumerate() {
            let rank = idx + 1;
            *rrf_scores.entry(item.unit_id.clone()).or_insert(0.0) += 1.0 / (k + rank as f64);
            source_ranks
                .entry(item.unit_id.clone())
                .or_default()
                .insert(arm.as_str().to_string(), rank);
            arm_scores
                .entry(item.unit_id.clone())
                .or_default()
                .insert(arm.as_str().to_string(), item.raw_score);
        }
    }

    let mut merged: Vec<MergedCandidate> = rrf_scores
        .into_iter()
        .map(|(unit_id, rrf_score)| {
            let sr = source_ranks.remove(&unit_id).unwrap_or_default();
            let sc = arm_scores.remove(&unit_id).unwrap_or_default();
            let mut mc = MergedCandidate {
                unit_id,
                rrf_score,
                boosted_score: rrf_score,
                rrf_rank: 0,
                source_ranks: sr,
                arm_scores: sc,
            };
            mc.boosted_score = boosted_rrf_score(&mc, boosts, k);
            mc
        })
        .collect();

    merged.sort_by(|a, b| {
        b.boosted_score
            .total_cmp(&a.boosted_score)
            .then_with(|| a.unit_id.cmp(&b.unit_id))
    });
    for (i, mc) in merged.iter_mut().enumerate() {
        mc.rrf_rank = i + 1;
    }
    merged
}

/// Round-robin interleaved fusion (`fusion.py` pattern for dedup/consolidation):
/// Guarantees every arm's #1, then #2, ... gets a top slot so a semantic twin without
/// lexical/graph overlap is NEVER averaged below the cutoff!
pub fn interleave_fusion(arms: &[(RetrievalArm, Vec<ArmCandidate>)]) -> Vec<MergedCandidate> {
    let mut source_ranks: HashMap<String, BTreeMap<String, usize>> = HashMap::new();
    let mut arm_scores: HashMap<String, BTreeMap<String, f64>> = HashMap::new();

    for (arm, list) in arms {
        for (idx, item) in list.iter().enumerate() {
            source_ranks
                .entry(item.unit_id.clone())
                .or_default()
                .insert(arm.as_str().to_string(), idx + 1);
            arm_scores
                .entry(item.unit_id.clone())
                .or_default()
                .insert(arm.as_str().to_string(), item.raw_score);
        }
    }

    let max_len = arms.iter().map(|(_, l)| l.len()).max().unwrap_or(0);
    let mut ordered = Vec::new();
    let mut seen = HashSet::new();
    for pos in 0..max_len {
        for (_, list) in arms {
            if let Some(item) = list.get(pos) {
                if seen.insert(item.unit_id.clone()) {
                    ordered.push(item.unit_id.clone());
                }
            }
        }
    }

    let n = ordered.len();
    ordered
        .into_iter()
        .enumerate()
        .map(|(i, unit_id)| {
            let score = (n - i) as f64;
            MergedCandidate {
                unit_id: unit_id.clone(),
                rrf_score: score,
                boosted_score: score,
                rrf_rank: i + 1,
                source_ranks: source_ranks.remove(&unit_id).unwrap_or_default(),
                arm_scores: arm_scores.remove(&unit_id).unwrap_or_default(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceHitDetail {
    pub unit_id: String,
    pub fact_type: MemoryFactType,
    pub content: String,
    pub source_turn: Option<u32>,
    pub proof_count: u32,
    pub mentioned_at: String,
    pub rrf_rank: usize,
    pub final_rank: usize,
    pub source_ranks: BTreeMap<String, usize>,
    pub weights: WeightComponents,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchTrace {
    pub bank_id: String,
    pub query: String,
    pub temporal_window: Option<String>,
    pub elapsed_ms: f64,
    pub arm_counts: BTreeMap<String, usize>,
    pub hits: Vec<TraceHitDetail>,
    pub dead_end_intercepts: usize,
    pub directives_applied: usize,
    pub living_pages_loaded: Vec<String>,
}

// ============================================================================
// 6. 0-Token Triage & `stated_after` Temporal Immutability Guard
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriageVerdict {
    Chatter,
    Restates(String),
    Changes(String),
    New,
}

/// Returns `true` when `observation_at` was stated strictly AFTER `fact_at` —
/// older historical imports must NEVER overwrite a newer established observation.
pub fn stated_after(observation_at: &str, fact_at: &str) -> bool {
    let obs = DateTime::parse_from_rfc3339(observation_at).ok();
    let fac = DateTime::parse_from_rfc3339(fact_at).ok();
    match (obs, fac) {
        (Some(o), Some(f)) => o > f,
        _ => false,
    }
}

pub fn is_passing_chatter(text: &str) -> bool {
    let t = text.trim();
    if t.chars().count() <= 3 {
        return true;
    }
    let low = t.to_ascii_lowercase();
    let exact: &[&str] = &[
        "ok", "okay", "thanks", "thank you", "thx", "got it", "sure", "yes", "no", "hi", "hello",
        "好的", "收到", "谢谢", "感谢", "明白", "知道了", "继续", "可以", "没问题", "不错", "嗯嗯", "好的谢谢",
    ];
    exact.contains(&low.as_str())
}

fn contains_negation_shift(a: &str, b: &str) -> bool {
    let negs = ["不要", "禁止", "不能", "改成", "改为", "弃用", "移除", "不再", "取消", "instead", "replace", "deprecate", "never", "don't", "do not", "no longer"];
    let a_neg = negs.iter().any(|n| a.to_ascii_lowercase().contains(n));
    let b_neg = negs.iter().any(|n| b.to_ascii_lowercase().contains(n));
    a_neg != b_neg
}

/// Deterministic 0-token consolidation triage (skips LLM on chatter & clear restatements).
/// Under a custom bank mission, chatter is never dropped (custom mission preservation).
pub fn triage_memory_zero_token(
    new_fact_text: &str,
    new_mentioned_at: &str,
    existing_observations: &[MemoryObservation],
    has_custom_mission: bool,
) -> TriageVerdict {
    if !has_custom_mission && is_passing_chatter(new_fact_text) {
        return TriageVerdict::Chatter;
    }

    let mut best_sim = 0.0f64;
    let mut best_obs: Option<&MemoryObservation> = None;
    for obs in existing_observations {
        if obs.retracted_at.is_some() {
            continue;
        }
        let sim = local_semantic_similarity(new_fact_text, &obs.claim);
        if sim > best_sim {
            best_sim = sim;
            best_obs = Some(obs);
        }
    }

    if let Some(obs) = best_obs {
        // Temporal immutability rule: older news never overwrites a newer belief!
        if stated_after(&obs.last_mentioned_at, new_mentioned_at) {
            if best_sim >= 0.72 && !contains_negation_shift(new_fact_text, &obs.claim) {
                return TriageVerdict::Restates(obs.id.clone());
            }
            return TriageVerdict::New;
        }
        if best_sim >= 0.72 && !contains_negation_shift(new_fact_text, &obs.claim) {
            return TriageVerdict::Restates(obs.id.clone());
        }
        if best_sim >= 0.42 && contains_negation_shift(new_fact_text, &obs.claim) {
            return TriageVerdict::Changes(obs.id.clone());
        }
    }
    TriageVerdict::New
}

// ============================================================================
// 7. Retracted Grounding & Deterministic Inline Citation Cleanup
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroundedFactRef {
    pub id: String,
    pub fact_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RetractedGrounding {
    pub retracted_facts: Vec<GroundedFactRef>,
    pub total_cited: usize,
}

impl RetractedGrounding {
    pub fn is_empty(&self) -> bool {
        self.retracted_facts.is_empty()
    }

    /// True when 100% of cited facts vanished -> triggers full rebuild instead of keeping stale prose.
    pub fn unresolvable(&self) -> bool {
        self.total_cited > 0 && self.retracted_facts.len() == self.total_cited
    }

    pub fn retracted_ids(&self) -> HashSet<String> {
        self.retracted_facts.iter().map(|f| f.id.clone()).collect()
    }
}

pub fn partition_retracted(
    based_on: &[GroundedFactRef],
    live_ids: &HashSet<String>,
) -> RetractedGrounding {
    const MEMORY_BACKED: &[&str] = &["world", "experience", "constraint", "dead_end", "procedural", "observation"];
    let mut retracted = Vec::new();
    let mut cited = 0usize;
    for f in based_on {
        if !MEMORY_BACKED.contains(&f.fact_type.as_str()) || f.id.trim().is_empty() {
            continue;
        }
        cited += 1;
        if !live_ids.contains(&f.id) {
            retracted.push(f.clone());
        }
    }
    RetractedGrounding {
        retracted_facts: retracted,
        total_cited: cited,
    }
}

/// Deterministically removes dropped citation IDs (e.g. `[id]`, `(id)`, `[a, id]`, empty bullet lines)
/// from Markdown prose without touching unrelated code brackets like `foo()` or `[]`.
pub fn drop_inline_citations(markdown: &str, drop_ids: &HashSet<String>) -> String {
    if drop_ids.is_empty() || markdown.is_empty() {
        return markdown.to_string();
    }
    const GAP: &str = "\u{0000}";
    let mut ids: Vec<String> = drop_ids.iter().map(|s| regex::escape(s)).collect();
    ids.sort_by(|a, b| b.len().cmp(&a.len()));
    let alt = ids.join("|");
    let mut text = markdown.to_string();

    // 1. Markdown links referencing a dropped id keep only their label: [Label](/m/ID) -> Label
    if let Ok(link_re) = Regex::new(&format!(r"\[([^\[\]\n]*)\]\([^()\n]*(?:{})[^()\n]*\)", alt)) {
        text = link_re.replace_all(&text, "$1").into_owned();
    }
    // 2. Replace exact id occurrences with GAP sentinel.
    // Loop until fixed point so adjacent comma-separated IDs like `[id1,id2]` never miss the second ID
    // when the shared `,` delimiter is consumed by the first match!
    if let Ok(id_re) = Regex::new(&format!(r"(?i)(?:^|[^\w\-])({})(?:[^\w\-]|$)", alt)) {
        for _ in 0..8 {
            let mut rebuilt = String::with_capacity(text.len());
            let mut cursor = 0usize;
            let mut matched_any = false;
            for cap in id_re.captures_iter(&text) {
                if let Some(m) = cap.get(1) {
                    rebuilt.push_str(&text[cursor..m.start()]);
                    rebuilt.push_str(GAP);
                    cursor = m.end();
                    matched_any = true;
                }
            }
            if !matched_any {
                break;
            }
            rebuilt.push_str(&text[cursor..]);
            text = rebuilt;
        }
    }
    if !text.contains(GAP) {
        return text;
    }
    // 3. Tidy separators adjacent to GAP (cached OnceLock regexes — zero per-call recompile!)
    static SEP_BEFORE_RE: OnceLock<Regex> = OnceLock::new();
    static MULTI_GAP_RE: OnceLock<Regex> = OnceLock::new();
    static SEP_AFTER_RE: OnceLock<Regex> = OnceLock::new();
    static TICK_GAP_RE: OnceLock<Regex> = OnceLock::new();
    static EMPTY_GROUP_RE: OnceLock<Regex> = OnceLock::new();

    let sep_before = SEP_BEFORE_RE.get_or_init(|| Regex::new(r"[ \t]*[,;][ \t]*\x00").unwrap());
    text = sep_before.replace_all(&text, GAP).into_owned();
    let multi_gap = MULTI_GAP_RE.get_or_init(|| Regex::new(r"\x00+").unwrap());
    text = multi_gap.replace_all(&text, GAP).into_owned();
    let sep_after = SEP_AFTER_RE.get_or_init(|| Regex::new(r"([\[(])[ \t]*\x00[ \t]*[,;][ \t]*").unwrap());
    text = sep_after.replace_all(&text, "$1").into_owned();
    let tick_gap = TICK_GAP_RE.get_or_init(|| Regex::new(r"`\x00`").unwrap());
    text = tick_gap.replace_all(&text, GAP).into_owned();

    // 4. Remove bracket/paren groups that now hold ONLY GAP sentinels
    let empty_group = EMPTY_GROUP_RE.get_or_init(|| {
        Regex::new(r"[ \t]*[\[(](?:[ \t,;]|[\x00])*\x00(?:[ \t,;]|[\x00])*[\])]").unwrap()
    });
    loop {
        let next = empty_group.replace_all(&text, "").into_owned();
        if next == text {
            break;
        }
        text = next;
    }
    // 5. Remove lines/bullets that held nothing except dropped ids
    let mut kept_lines = Vec::new();
    for line in text.lines() {
        let cleaned = line.replace(GAP, "");
        let trimmed = cleaned.trim();
        let was_gap_only = line.contains(GAP)
            && (trimmed.is_empty()
                || matches!(trimmed, "-" | "*" | "+" | ">")
                || trimmed.ends_with('.') && trimmed[..trimmed.len() - 1].chars().all(|c| c.is_ascii_digit()));
        if !was_gap_only {
            kept_lines.push(cleaned.trim_end().to_string());
        }
    }
    kept_lines.join("\n")
}

// ============================================================================
// 8. Halving-Width Poison-Pill Folding (`fold.py` algorithm)
// ============================================================================

pub const DEFAULT_MAX_FOLD_PEERS: usize = 16;

#[derive(Debug, Clone)]
pub struct FoldItem {
    pub op_id: String,
    pub bank_id: String,
    pub is_append_only: bool,
    pub tags: Vec<String>,
    pub est_tokens: usize,
}

#[derive(Debug, Clone)]
pub struct FoldPlan {
    pub included_ids: Vec<String>,
    pub deferred_ids: Vec<String>,
}

/// Halves fold width on each retry (`16 -> 8 -> 4 -> 2 -> 1 -> 0`) so a single poisonous
/// item binary-converges into isolated dead-lettering without blocking healthy neighbours.
pub fn max_fold_peers_for_retry(retry_count: u32, base: usize) -> usize {
    if retry_count == 0 {
        base
    } else if retry_count >= 31 {
        0
    } else {
        base >> retry_count
    }
}

pub fn plan_retain_fold(
    primary: &FoldItem,
    peers: &[FoldItem],
    max_peers: usize,
    token_budget: usize,
) -> FoldPlan {
    let mut included = vec![primary.op_id.clone()];
    let mut deferred = Vec::new();
    if max_peers == 0 || !primary.is_append_only {
        deferred.extend(peers.iter().map(|p| p.op_id.clone()));
        return FoldPlan {
            included_ids: included,
            deferred_ids: deferred,
        };
    }

    let mut primary_tags = primary.tags.clone();
    primary_tags.sort();
    let mut used = primary.est_tokens;

    for (idx, peer) in peers.iter().enumerate() {
        let mut peer_tags = peer.tags.clone();
        peer_tags.sort();
        let can_join = peer.is_append_only
            && peer.bank_id == primary.bank_id
            && peer_tags == primary_tags
            && included.len() <= max_peers
            && used.saturating_add(peer.est_tokens) <= token_budget;
        if !can_join {
            // Contiguous prefix only: stop at first incompatible peer to preserve strict turn order!
            deferred.extend(peers[idx..].iter().map(|p| p.op_id.clone()));
            break;
        }
        used = used.saturating_add(peer.est_tokens);
        included.push(peer.op_id.clone());
    }

    FoldPlan {
        included_ids: included,
        deferred_ids: deferred,
    }
}

// ============================================================================
// 9. Namespace-Aware Trigram Fuzzy Tag Resolution (with Empty-Expansion Guard)
// ============================================================================

pub const TAG_FUZZY_MIN_SIMILARITY: f64 = 0.45;

fn split_tag_namespace(tag: &str) -> (&str, &str) {
    match tag.split_once(':') {
        Some((ns, val)) => (ns, val),
        None => ("", tag),
    }
}

/// Expands a user tag token against the bank's vocabulary strictly within the same `namespace:`.
/// Security invariant: if nothing matches, returns `[original_token]` — NEVER `[]`, because
/// an empty tag list would drop the filter and leak memories across branches/clients!
pub fn expand_fuzzy_tag_token(token: &str, vocabulary: &[String]) -> Vec<String> {
    let norm = token.trim().to_lowercase();
    if norm.is_empty() {
        return vec![token.to_string()];
    }
    // Exact case-insensitive hit wins outright (never widened)
    let exact: Vec<String> = vocabulary
        .iter()
        .filter(|v| v.trim().to_lowercase() == norm)
        .cloned()
        .collect();
    if !exact.is_empty() {
        return exact;
    }

    let (tok_ns, tok_val) = split_tag_namespace(&norm);
    let mut scored: Vec<(String, f64)> = vocabulary
        .iter()
        .filter_map(|cand| {
            let cand_norm = cand.trim().to_lowercase();
            let (cand_ns, cand_val) = split_tag_namespace(&cand_norm);
            if cand_ns != tok_ns {
                return None;
            }
            let sim = trigram_similarity(tok_val, cand_val);
            if sim >= TAG_FUZZY_MIN_SIMILARITY {
                Some((cand.clone(), sim))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let matches: Vec<String> = scored.into_iter().map(|(t, _)| t).collect();
    if matches.is_empty() {
        vec![token.to_string()] // Unsatisfiable leaf — NEVER drop the security filter!
    } else {
        matches
    }
}

// ============================================================================
// 10. Entity Extraction (Native Script Preserved, Controlled Taxonomy Optional)
// ============================================================================

/// Zero-token deterministic entity extractor preserving native script (CJK & ASCII symbols).
pub fn extract_entities_zero_token(text: &str, allowed_labels: &[String]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let mut seen = HashSet::new();

    // 1. File paths & crate/module symbols (e.g. `store.rs`, `focusdeck-core`, `PiiShieldSession`)
    static CODE_ENTITY_RE: OnceLock<Regex> = OnceLock::new();
    let code_re = CODE_ENTITY_RE.get_or_init(|| {
        Regex::new(r"\b(?:[A-Za-z0-9_\-]+(?:/|\\)[A-Za-z0-9_.\-/\\]+|[A-Za-z0-9_\-]+\.(?:rs|ts|tsx|py|md|toml|json|sql|docx|csv|srt)|[A-Z][a-z0-9]+[A-Z][A-Za-z0-9]+)\b").unwrap()
    });
    for m in code_re.find_iter(text) {
        let s = m.as_str().to_string();
        if seen.insert(s.to_lowercase()) {
            let label = allowed_labels
                .iter()
                .find(|l| l.contains("模块") || l.contains("文件") || l.contains("Crate"))
                .cloned()
                .unwrap_or_else(|| "artifact".to_string());
            found.push((s, label));
        }
    }

    // 2. Quoted / bracketed domain entities: 「xxx」 / 《xxx》 / 『xxx』
    static CN_ENTITY_RE: OnceLock<Regex> = OnceLock::new();
    let cn_re = CN_ENTITY_RE.get_or_init(|| {
        Regex::new(r"[「『《【]([^「」『』《》【】\n]{2,28})[」』》】]").unwrap()
    });
    for cap in cn_re.captures_iter(text) {
        let s = cap[1].trim().to_string();
        if seen.insert(s.to_lowercase()) {
            let label = if cap[0].starts_with('《') {
                allowed_labels
                    .iter()
                    .find(|l| l.contains("法条") || l.contains("规范") || l.contains("文档"))
                    .cloned()
                    .unwrap_or_else(|| "document".to_string())
            } else {
                allowed_labels
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "concept".to_string())
            };
            found.push((s, label));
        }
    }

    found.truncate(12);
    found
}
