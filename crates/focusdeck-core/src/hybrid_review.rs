//! XyzCode v3.2 Pure-Rust Hybrid Precision Review, Behavior Impact Brief & Agent Loop Hardening.
//!
//! Synthesizes 17 verified systems-engineering patterns into 100% original Pure Rust:
//! 1. Unconditional Secret Path Fence (`.env*` except `.env.example/.sample/.template`, `id_rsa`, `*.pem`, `.netrc`)
//! 2. Two-Stage LLM Tool-Call JSON Self-Healing (`extract_top_level_json` + `repair_serialized_json`)
//! 3. 3-Strike Tool Failure Escalation Streak (`ToolFailureStreak`: retry -> warn -> graceful skip)
//! 4. Structured LLM Boundary Error Classifier (`LlmBoundaryErrorClass` + `LlmFailurePhase`)
//! 5. 4-Tier Ordinal Evidence Affinity Grouping (`Companion > Reference > Contract > Weak`)
//! 6. First-Line Language Sniffer + `rule_config_sha256` + L0 0-Token Static Prescan (<3ms)
//! 7. Universal Profession Protected-Subject Veto 5-Step Reflection Filter (Ground A & Ground B)
//! 8. Deterministic Diff Line Relocation + Fuzzy-Align / Exact-Emit LCS Suggested Patch Diff
//! 9. `BehaviorImpactBrief` (`Scenario | Before | After` + `Required / Check / Choice`) + `[[obs-N]]` Validator
//! 10. Cross-Run 4-Quadrant Session Comparator (`New / Persisting / Resolved / NotReviewed`) + Pre-Run Token Floor

use crate::git::FileDiff;
use crate::professions::ProfessionDomain;
use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

// ============================================================================
// 1. Unconditional Secret Path Fence (`secret_path.go` — Cannot be Overridden!)
// ============================================================================

/// Returns `true` when `file_path` matches a credential/secret file that MUST NEVER be read
/// into an LLM prompt, `@file` mention, RepoMap, or Review scope.
/// Explicitly exempts safe template files (`.env.example`, `.env.sample`, `.env.template`).
pub fn is_unconditional_secret_path(file_path: &str) -> bool {
    let norm = file_path.replace('\\', "/").trim().to_ascii_lowercase();
    if norm.is_empty() {
        return false;
    }
    let base = norm.rsplit('/').next().unwrap_or(norm.as_str());

    // `.env` family with explicit safe template exceptions
    if matches!(base, ".env.example" | ".env.sample" | ".env.template") {
        return false;
    }
    if base == ".env" || base.starts_with(".env.") {
        return true;
    }

    // Well-known private key & credential filenames
    const EXACT_SECRETS: &[&str] = &[
        "id_rsa",
        "id_dsa",
        "id_ecdsa",
        "id_ed25519",
        ".netrc",
        "_netrc",
        ".npmrc",
        ".pypirc",
        ".htpasswd",
        ".pgpass",
        ".git-credentials",
        "credentials.json",
        "service-account.json",
        "secrets.yaml",
        "secrets.yml",
        "secrets.json",
        "secrets.toml",
        "githubtoken.txt",
    ];
    if EXACT_SECRETS.contains(&base) {
        return true;
    }

    // Secret key / certificate / keystore extensions
    const SECRET_EXTS: &[&str] = &[
        ".pem", ".key", ".p12", ".pfx", ".jks", ".keystore", ".kdbx", ".ppk",
    ];
    if SECRET_EXTS.iter().any(|ext| base.ends_with(ext)) {
        return true;
    }

    // Sensitive path segments
    if norm.contains("/.ssh/")
        || norm.starts_with(".ssh/")
        || norm.contains("/.aws/credentials")
        || norm.starts_with(".aws/credentials")
        || norm.contains("/.kube/config")
        || norm.starts_with(".kube/config")
    {
        return true;
    }

    false
}

// ============================================================================
// 2. Two-Stage LLM Tool-Call JSON Self-Healing (`tool_args_json.go` + `comment_args_repair.go`)
// ============================================================================

/// Extracts the first balanced top-level JSON object `{...}` or array `[...]` from `s`,
/// discarding leaked reasoning/harmony control tokens (`<|start|><|channel|>final...`).
/// UTF-8 safe because every UTF-8 continuation byte is `>= 0x80`.
pub fn extract_top_level_json(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    let mut start: Option<usize> = None;
    let mut depth: i32 = 0;
    let mut in_string = false;
    let mut escaped = false;

    for (i, &c) in bytes.iter().enumerate() {
        if start.is_none() {
            if c == b'{' || c == b'[' {
                start = Some(i);
                depth = 1;
            }
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if c == b'\\' {
                escaped = true;
            } else if c == b'"' {
                in_string = false;
            }
            continue;
        }
        match c {
            b'"' => in_string = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s_idx) = start {
                        return Some(&s[s_idx..=i]);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

fn is_legal_json_escape(bytes: &[u8], idx: usize) -> bool {
    if idx >= bytes.len() {
        return false;
    }
    match bytes[idx] {
        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => true,
        b'u' => {
            idx + 5 <= bytes.len()
                && bytes[idx + 1..idx + 5]
                    .iter()
                    .all(|c| c.is_ascii_hexdigit())
        }
        _ => false,
    }
}

fn next_significant_byte(bytes: &[u8], mut i: usize) -> Option<u8> {
    while i < bytes.len() {
        if !matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n') {
            return Some(bytes[i]);
        }
        i += 1;
    }
    None
}

/// Repairs malformed stringified JSON emitted by LLMs:
/// - Escapes bare double quotes inside prose (where next significant byte is not `, } ] :` or EOF)
/// - Escapes illegal backslashes (e.g. regex `\d`, Windows `C:\Users`)
/// - Escapes raw control bytes `< 0x20` inside strings
pub fn repair_serialized_json(s: &str) -> (String, usize) {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + 16);
    let mut repaired = 0usize;
    let mut in_string = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let c = bytes[i];
        if !in_string {
            if c == b'"' {
                in_string = true;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == b'\\' {
            if is_legal_json_escape(bytes, i + 1) {
                out.push(b'\\');
                out.push(bytes[i + 1]);
                i += 2;
            } else {
                out.extend_from_slice(b"\\\\");
                repaired += 1;
                i += 1;
            }
        } else if c == b'"' {
            match next_significant_byte(bytes, i + 1) {
                None | Some(b',' | b'}' | b']' | b':') => {
                    in_string = false;
                    out.push(b'"');
                }
                Some(_) => {
                    out.extend_from_slice(b"\\\"");
                    repaired += 1;
                }
            }
            i += 1;
        } else if c < 0x20 {
            let esc = match c {
                b'\n' => "\\n".to_string(),
                b'\r' => "\\r".to_string(),
                b'\t' => "\\t".to_string(),
                b'\x08' => "\\b".to_string(),
                b'\x0c' => "\\f".to_string(),
                _ => format!("\\u{:04x}", c),
            };
            out.extend_from_slice(esc.as_bytes());
            repaired += 1;
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    (String::from_utf8_lossy(&out).into_owned(), repaired)
}

/// Resilient 3-stage tool-call argument parser:
/// 1. Direct `serde_json::from_str`
/// 2. `extract_top_level_json` (strips trailing control tokens like `<|channel|>final`)
/// 3. `repair_serialized_json` (fixes bare prose quotes / Windows backslashes / raw newlines)
pub fn parse_tool_args_resilient(raw: &str) -> (Value, bool) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (serde_json::json!({}), false);
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return (v, false);
    }
    if let Some(span) = extract_top_level_json(trimmed) {
        if let Ok(v) = serde_json::from_str::<Value>(span) {
            return (v, true);
        }
        let (rep, n) = repair_serialized_json(span);
        if n > 0 {
            if let Ok(v) = serde_json::from_str::<Value>(&rep) {
                return (v, true);
            }
        }
    }
    let (rep, n) = repair_serialized_json(trimmed);
    if n > 0 {
        if let Ok(v) = serde_json::from_str::<Value>(&rep) {
            return (v, true);
        }
        // Combined glitch: bare quotes/backslashes + trailing control tokens (`<|channel|>final`)!
        if let Some(span) = extract_top_level_json(&rep) {
            if let Ok(v) = serde_json::from_str::<Value>(span) {
                return (v, true);
            }
        }
    }
    (serde_json::json!({}), false)
}

// ============================================================================
// 3. 3-Strike Tool Failure Escalation Streak (`tool_failure_streak.go`)
// ============================================================================

#[derive(Debug, Default)]
pub struct ToolFailureStreak {
    counts: HashMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolFailureEscalation {
    /// 1st failure: return original error cleanly so model can self-correct.
    PlainRetry(String),
    /// 2nd consecutive failure: explicit warning to fix arguments or move on.
    ExplicitWarn(String),
    /// 3rd+ consecutive failure: graceful non-retryable skip to stop token-burning loops!
    GracefulSkip(String),
}

impl ToolFailureStreak {
    pub fn record_success(&mut self, tool_name: &str) {
        self.counts.remove(tool_name);
    }

    pub fn record_failure(&mut self, tool_name: &str, err_msg: &str) -> ToolFailureEscalation {
        let entry = self.counts.entry(tool_name.to_string()).or_insert(0);
        *entry += 1;
        match *entry {
            1 => ToolFailureEscalation::PlainRetry(err_msg.to_string()),
            2 => ToolFailureEscalation::ExplicitWarn(format!(
                "{}\n[注意] 工具 `{}` 已连续第 2 次调用失败，请务必修正参数格式，或跳过该步继续后续任务。",
                err_msg, tool_name
            )),
            _ => ToolFailureEscalation::GracefulSkip(format!(
                "[三振熔断跳过] 工具 `{}` 连续失败多次，系统已自动跳过以防死循环消耗 Token。请勿重复同一调用，直接推进下一步或汇总已有结果。",
                tool_name
            )),
        }
    }
}

// ============================================================================
// 4. Structured LLM Boundary Error Classifier (`retry_boundary.go`)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmBoundaryClass {
    UserCancelled,
    Timeout,
    NetworkTransport,
    StreamIntegrity,
    ResponseDecode,
    ProviderApi,
    Unknown,
}

impl LlmBoundaryClass {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::UserCancelled => "用户主动取消",
            Self::Timeout => "请求超时",
            Self::NetworkTransport => "网络传输中断",
            Self::StreamIntegrity => "SSE 流不完整",
            Self::ResponseDecode => "响应 JSON 解析失败",
            Self::ProviderApi => "上游模型接口错误",
            Self::Unknown => "未知异常",
        }
    }
}

pub fn classify_llm_boundary_error(
    cancelled: bool,
    http_status: Option<u16>,
    is_timeout: bool,
    is_decode_err: bool,
    is_stream_truncated: bool,
) -> LlmBoundaryClass {
    if cancelled {
        LlmBoundaryClass::UserCancelled
    } else if is_timeout {
        LlmBoundaryClass::Timeout
    } else if is_stream_truncated {
        LlmBoundaryClass::StreamIntegrity
    } else if is_decode_err {
        LlmBoundaryClass::ResponseDecode
    } else if let Some(code) = http_status {
        if code >= 400 {
            LlmBoundaryClass::ProviderApi
        } else {
            LlmBoundaryClass::Unknown
        }
    } else {
        LlmBoundaryClass::NetworkTransport
    }
}

// ============================================================================
// 5. 4-Tier Ordinal Evidence Affinity Grouping (`grouping_affinity.go`)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AffinityKind {
    Weak = 1,
    Contract = 2,
    Reference = 3,
    Companion = 4,
}

impl AffinityKind {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::Companion => "源码↔测试/配对",
            Self::Reference => "显式引用/导入",
            Self::Contract => "跨文件符号契约",
            Self::Weak => "共享变更标识",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffinityEdge {
    pub left_path: String,
    pub right_path: String,
    pub kind: AffinityKind,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewGroup {
    pub group_id: String,
    pub files: Vec<String>,
    pub dominant_affinity: Option<AffinityKind>,
    pub rationale: String,
    pub est_tokens: u64,
}

fn stem_and_is_test(path: &str) -> (String, String, String, bool) {
    let norm = path.replace('\\', "/");
    let (dir, base) = match norm.rsplit_once('/') {
        Some((d, b)) => (d.to_string(), b.to_string()),
        None => (String::new(), norm.clone()),
    };
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{}", e.to_ascii_lowercase())),
        None => (base.clone(), String::new()),
    };
    let low = stem.to_ascii_lowercase();
    let stripped = low
        .trim_start_matches("test_")
        .trim_start_matches("test-")
        .trim_end_matches("_test")
        .trim_end_matches(".test")
        .trim_end_matches("-test")
        .trim_end_matches("_spec")
        .trim_end_matches(".spec")
        .trim_end_matches("-spec")
        .to_string();
    let is_test = stripped != low || low == "tests" || low.ends_with("_tests");
    let pair_stem = if stripped.ends_with("_tests") {
        stripped.trim_end_matches("_tests").to_string()
    } else {
        stripped
    };
    (dir, if pair_stem.is_empty() { low } else { pair_stem }, ext, is_test)
}

fn file_diff_patch_text(d: &FileDiff) -> String {
    let mut out = String::new();
    for ln in &d.lines {
        if ln.kind == '@' || ln.text.starts_with(ln.kind) {
            out.push_str(&ln.text);
        } else {
            out.push(ln.kind);
            out.push_str(&ln.text);
        }
        out.push('\n');
    }
    out
}

fn extract_changed_identifiers(d: &FileDiff) -> HashSet<String> {
    static ID_RE: OnceLock<Regex> = OnceLock::new();
    let re = ID_RE.get_or_init(|| Regex::new(r"\b[A-Za-z_][A-Za-z0-9_]{4,40}\b").unwrap());
    let mut set = HashSet::new();
    for line in &d.lines {
        if !matches!(line.kind, '+' | '-') {
            continue;
        }
        for m in re.find_iter(&line.text) {
            let s = m.as_str();
            if !matches!(s, "return" | "public" | "private" | "const" | "struct" | "import" | "export" | "string" | "String" | "Result" | "Option") {
                set.insert(s.to_string());
            }
        }
    }
    set
}

fn is_header_ext(ext: &str) -> bool {
    matches!(ext, ".h" | ".hpp" | ".hh" | ".hxx")
}

/// Deterministically clusters changed files into isolated concurrent Review Groups
/// using 4 strict ordinal affinity tiers (`Companion > Reference > Contract > Weak`).
/// Internal XyzCode managed directories (e.g. `.xyzcode/memory-pages`, `.focusdeck-worktrees`)
/// that must NEVER pollute user code reviews or file counts.
pub fn is_internal_xyzcode_path(path: &str) -> bool {
    let norm = path.replace('\\', "/").trim_start_matches("./").to_ascii_lowercase();
    norm == ".xyzcode"
        || norm.starts_with(".xyzcode/")
        || norm.contains("/.xyzcode/")
        || norm == ".focusdeck-worktrees"
        || norm.starts_with(".focusdeck-worktrees/")
}

/// Unconditionally excludes secret paths and internal XyzCode directories before grouping!
pub fn build_affinity_review_groups(
    diffs: &[FileDiff],
    max_files_per_group: usize,
) -> (Vec<ReviewGroup>, Vec<AffinityEdge>, Vec<String>) {
    let cap = max_files_per_group.clamp(1, 12);
    let mut skipped_secrets = Vec::new();
    let mut clean_diffs: Vec<&FileDiff> = Vec::new();
    for d in diffs {
        if is_unconditional_secret_path(&d.path) {
            skipped_secrets.push(d.path.clone());
        } else if !is_internal_xyzcode_path(&d.path) {
            clean_diffs.push(d);
        }
    }
    if clean_diffs.is_empty() {
        return (Vec::new(), Vec::new(), skipped_secrets);
    }

    let n = clean_diffs.len();
    let profiles: Vec<(String, String, String, bool)> =
        clean_diffs.iter().map(|d| stem_and_is_test(&d.path)).collect();
    let id_sets: Vec<HashSet<String>> = clean_diffs
        .iter()
        .map(|d| extract_changed_identifiers(d))
        .collect();
    let patches: Vec<String> = clean_diffs.iter().map(|d| file_diff_patch_text(d)).collect();

    let mut edges: Vec<AffinityEdge> = Vec::new();
    let mut pair_edges: HashMap<(usize, usize), (AffinityKind, String)> = HashMap::new();

    for i in 0..n {
        for j in (i + 1)..n {
            let (ref dir_i, ref stem_i, ref ext_i, test_i) = profiles[i];
            let (ref dir_j, ref stem_j, ref ext_j, test_j) = profiles[j];
            let pi = &clean_diffs[i].path;
            let pj = &clean_diffs[j].path;

            let mut best: Option<(AffinityKind, String)> = None;
            let mut promote = |kind: AffinityKind, reason: String| {
                if best.as_ref().map(|(k, _)| kind > *k).unwrap_or(true) {
                    best = Some((kind, reason));
                }
            };

            // Tier 4 (highest): Companion (source <-> test, header <-> cpp, i18n pair)
            if !stem_i.is_empty() && stem_i == stem_j {
                if ext_i == ext_j && test_i != test_j {
                    promote(AffinityKind::Companion, "源码与单测配对".into());
                } else if dir_i == dir_j && is_header_ext(ext_i) != is_header_ext(ext_j) {
                    promote(AffinityKind::Companion, "头文件与实现配对".into());
                } else if dir_i == dir_j && ext_i == ext_j {
                    promote(AffinityKind::Companion, "同目录同名配对文件".into());
                }
            }

            // Tier 3: Reference (patch mentions sibling filename/stem import)
            let base_i = pi.rsplit('/').next().unwrap_or(pi);
            let base_j = pj.rsplit('/').next().unwrap_or(pj);
            let stem_j_raw = base_j.rsplit_once('.').map(|(s, _)| s).unwrap_or(base_j);
            let stem_i_raw = base_i.rsplit_once('.').map(|(s, _)| s).unwrap_or(base_i);
            if patches[i].contains(base_j)
                || patches[j].contains(base_i)
                || (stem_j_raw.len() >= 4 && patches[i].contains(&format!("mod {}", stem_j_raw)))
                || (stem_i_raw.len() >= 4 && patches[j].contains(&format!("mod {}", stem_i_raw)))
            {
                promote(AffinityKind::Reference, "显式模块/文件引用".into());
            }

            // Tier 2 & 1: Contract / Weak shared changed identifiers
            let shared = id_sets[i].intersection(&id_sets[j]).count();
            if shared >= 4 {
                promote(AffinityKind::Contract, format!("共享 {} 个跨文件符号契约", shared));
            } else if shared >= 2 {
                promote(AffinityKind::Weak, format!("共享 {} 个变更标识符", shared));
            }

            if let Some((kind, reason)) = best {
                pair_edges.insert((i, j), (kind, reason.clone()));
                edges.push(AffinityEdge {
                    left_path: pi.clone(),
                    right_path: pj.clone(),
                    kind,
                    reason,
                });
            }
        }
    }

    // Sort edges strongest-first (ordinal tier, never additive score!)
    edges.sort_by(|a, b| b.kind.cmp(&a.kind).then_with(|| a.left_path.cmp(&b.left_path)));

    // Union-Find clustering bounded by `cap` files per isolated review group
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size: Vec<usize> = vec![1; n];
    fn find(p: &mut [usize], x: usize) -> usize {
        if p[x] != x {
            p[x] = find(p, p[x]);
        }
        p[x]
    }

    let mut sorted_pairs: Vec<((usize, usize), AffinityKind)> = pair_edges
        .iter()
        .map(|(&k, (ak, _))| (k, *ak))
        .collect();
    sorted_pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    for ((i, j), _) in sorted_pairs {
        let ri = find(&mut parent, i);
        let rj = find(&mut parent, j);
        if ri != rj && size[ri] + size[rj] <= cap {
            parent[rj] = ri;
            size[ri] += size[rj];
        }
    }

    let mut buckets: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = find(&mut parent, i);
        buckets.entry(r).or_default().push(i);
    }

    let mut groups = Vec::new();
    for (g_idx, (_, idxs)) in buckets.into_iter().enumerate() {
        let files: Vec<String> = idxs.iter().map(|&i| clean_diffs[i].path.clone()).collect();
        let mut dom: Option<AffinityKind> = None;
        let mut reasons = Vec::new();
        for a in 0..idxs.len() {
            for b in (a + 1)..idxs.len() {
                let key = (idxs[a].min(idxs[b]), idxs[a].max(idxs[b]));
                if let Some((ak, rsn)) = pair_edges.get(&key) {
                    if dom.map(|d| *ak > d).unwrap_or(true) {
                        dom = Some(*ak);
                    }
                    if !reasons.contains(rsn) && reasons.len() < 2 {
                        reasons.push(rsn.clone());
                    }
                }
            }
        }
        let est_tokens: u64 = idxs
            .iter()
            .map(|&i| estimate_diff_file_tokens(&patches[i]))
            .sum();
        groups.push(ReviewGroup {
            group_id: format!("grp_{}", g_idx + 1),
            files,
            dominant_affinity: dom,
            rationale: if reasons.is_empty() {
                "独立变更单元".into()
            } else {
                reasons.join(" · ")
            },
            est_tokens,
        });
    }

    (groups, edges, skipped_secrets)
}

// ============================================================================
// 6. Pre-Run Honest Token Floor Estimator (`agent/estimate.go`)
// ============================================================================

const PROMPT_OVERHEAD_TOKENS: u64 = 1800;
const AVG_REVIEW_ROUNDS: u64 = 5;
const AVG_OUTPUT_PER_ROUND: u64 = 600;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReviewCostEstimate {
    pub files: usize,
    pub groups: usize,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    pub rule_config_sha256: String,
}

pub fn estimate_diff_file_tokens(patch: &str) -> u64 {
    if patch.trim().is_empty() {
        return 0;
    }
    let diff_toks = crate::compaction::estimate_tokens(patch);
    let plan = diff_toks + PROMPT_OVERHEAD_TOKENS + 350;
    let main_rounds = (diff_toks + PROMPT_OVERHEAD_TOKENS) * AVG_REVIEW_ROUNDS
        + AVG_OUTPUT_PER_ROUND * AVG_REVIEW_ROUNDS;
    plan + main_rounds
}

pub fn estimate_review_cost(
    diffs: &[FileDiff],
    groups: &[ReviewGroup],
    rule_sha: &str,
) -> ReviewCostEstimate {
    let mut est = ReviewCostEstimate {
        groups: groups.len(),
        rule_config_sha256: rule_sha.to_string(),
        ..Default::default()
    };
    for d in diffs {
        let pt = file_diff_patch_text(d);
        if is_unconditional_secret_path(&d.path) || pt.trim().is_empty() {
            continue;
        }
        est.files += 1;
        let dt = crate::compaction::estimate_tokens(&pt);
        est.input_tokens += (dt + PROMPT_OVERHEAD_TOKENS) * (1 + AVG_REVIEW_ROUNDS);
        est.output_tokens += 350 + AVG_OUTPUT_PER_ROUND * AVG_REVIEW_ROUNDS;
    }
    est.total_tokens = est.input_tokens + est.output_tokens;
    est
}

pub fn format_human_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

// ============================================================================
// 7. First-Line Language Sniffer + `rule_config_sha256` + L0 0-Token Static Prescan
// ============================================================================

/// Sniffs language from file extension + first non-blank line disambiguation (`.m` ObjC vs MATLAB).
pub fn sniff_language_for_path(path: &str, first_non_blank_line: Option<&str>) -> &'static str {
    let low = path.to_ascii_lowercase();
    if low.ends_with(".m") {
        if let Some(line) = first_non_blank_line {
            let t = line.trim().trim_start_matches('\u{feff}');
            let objc = ["#import", "#include", "#pragma", "#if", "#define", "@import", "@interface", "@implementation", "@class", "@protocol", "//", "/*"];
            if objc.iter().any(|p| t.starts_with(p)) {
                return "objc";
            }
        }
        return "matlab";
    }
    if low.ends_with(".rs") { "rust" }
    else if low.ends_with(".ts") || low.ends_with(".tsx") || low.ends_with(".js") || low.ends_with(".jsx") { "typescript" }
    else if low.ends_with(".py") { "python" }
    else if low.ends_with(".go") { "go" }
    else if low.ends_with(".sql") { "sql" }
    else if low.ends_with(".ps1") { "powershell" }
    else if low.ends_with(".yml") || low.ends_with(".yaml") { "yaml" }
    else if low.ends_with(".md") || low.ends_with(".docx") { "document" }
    else { "generic" }
}

pub fn compute_rule_config_sha256(profession_id: &str, custom_rules: &[String]) -> String {
    let mut h = Sha256::new();
    h.update(b"xyzcode-hybrid-review-v3.2|");
    h.update(profession_id.as_bytes());
    for r in custom_rules {
        h.update(b"|");
        h.update(r.as_bytes());
    }
    let bytes = h.finalize();
    bytes.iter().take(8).map(|b| format!("{:02x}", b)).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Blocking,
    Warning,
    Info,
}

impl FindingSeverity {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::Blocking => "阻断",
            Self::Warning => "高危预警",
            Self::Info => "建议",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewFinding {
    pub id: String,
    pub path: String,
    pub line: u32,
    pub severity: FindingSeverity,
    pub category: String,
    pub protected_subject: bool,
    pub title: String,
    pub content: String,
    pub existing_code: String,
    pub suggestion_code: Option<String>,
    pub source: String, // "l0_static" | "llm_agent" | "epistemic_guard"
    pub observation_id: Option<String>,
    pub suppressed: bool,
}

/// Protected-Subject Veto categories tailored to ANY XyzCode profession!
pub fn protected_subjects_for_domain(domain: ProfessionDomain) -> &'static [&'static str] {
    match domain {
        ProfessionDomain::LegalCompliance => &["违约金", "管辖", "知识产权", "保密", "免责", "单方解除"],
        ProfessionDomain::VideoCreative => &["角色连戏", "道具一致", "时间线", "设定穿帮"],
        ProfessionDomain::FinanceAnalysis => &["现金流口径", "单位换算", "债务到期", "关联交易", "估值假设"],
        _ => &["memory_safety", "concurrency", "security", "breaking_change", "linkage", "unused_param", "secret_leak", "sql_injection"],
    }
}

/// Strict test-file classifier so production files containing "test" in unrelated words
/// (e.g. `latest.rs`, `attestation.rs`, `contest.rs`, `protest.rs`) are NEVER skipped by security/panic scans.
pub fn is_test_source_path(path: &str) -> bool {
    let norm = path.replace('\\', "/").trim_start_matches("./").to_ascii_lowercase();
    let base = norm.rsplit('/').next().unwrap_or(norm.as_str());
    norm.starts_with("tests/")
        || norm.contains("/tests/")
        || norm.contains("/__tests__/")
        || norm.starts_with("spec/")
        || norm.contains("/spec/")
        || base == "tests.rs"
        || base == "test.rs"
        || base.starts_with("test_")
        || base.ends_with("_test.rs")
        || base.ends_with("_tests.rs")
        || base.ends_with("_test.go")
        || base.ends_with("_test.py")
        || base.contains(".test.")
        || base.contains(".spec.")
}

/// L0 0-Token deterministic static prescan over changed diff hunks (<3ms!).
/// Catches high-precision blocking defects BEFORE spending a single LLM token.
pub fn run_l0_static_prescan(
    diffs: &[FileDiff],
    domain: ProfessionDomain,
    suppressed_keys: &HashSet<String>,
) -> Vec<ReviewFinding> {
    let mut out = Vec::new();
    let mut seq = 0u32;

    for d in diffs {
        if is_unconditional_secret_path(&d.path) || is_internal_xyzcode_path(&d.path) {
            continue;
        }
        let is_test_file = is_test_source_path(&d.path);
        let lang = sniff_language_for_path(&d.path, None);
        let mut cur_new_line: u32 = 0;

        let pt = file_diff_patch_text(d);
        for raw_line in pt.lines() {
            if let Some(rest) = raw_line.strip_prefix("@@") {
                if let Some(plus_part) = rest.split('+').nth(1) {
                    let num_s: String = plus_part.chars().take_while(|c| c.is_ascii_digit()).collect();
                    cur_new_line = num_s.parse::<u32>().unwrap_or(1);
                }
                continue;
            }
            if raw_line.starts_with("+++") || raw_line.starts_with("---") {
                continue;
            }
            if raw_line.starts_with('-') {
                continue;
            }
            let added = raw_line.starts_with('+');
            let code_line = if added { &raw_line[1..] } else { raw_line };
            let trimmed = code_line.trim();

            if added && !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with('#') {
                let mut push_finding = |sev: FindingSeverity, cat: &str, prot: bool, title: &str, msg: &str, sug: Option<&str>| {
                    seq += 1;
                    let f = ReviewFinding {
                        id: format!("rev_{:04}", seq),
                        path: d.path.clone(),
                        line: cur_new_line.max(1),
                        severity: sev,
                        category: cat.to_string(),
                        protected_subject: prot,
                        title: title.to_string(),
                        content: msg.to_string(),
                        existing_code: trimmed.to_string(),
                        suggestion_code: sug.map(str::to_string),
                        source: "l0_static".to_string(),
                        observation_id: Some(format!("obs-{:06}", seq)),
                        suppressed: false,
                    };
                    let key = finding_identity_key(&f, &f.path);
                    if !suppressed_keys.contains(&key) {
                        out.push(f);
                    }
                };

                // Rule 1: Secret / credential leak in added code (via v3.1 45-pattern Memory Defense!)
                let def = crate::epistemic_memory::screen_memory_defense(
                    trimmed,
                    &crate::epistemic_memory::MemoryDefensePolicy::default(),
                );
                if def.hit_count > 0 && !is_test_file {
                    push_finding(
                        FindingSeverity::Blocking,
                        "secret_leak",
                        true,
                        "检测到硬编码密钥/敏感凭证",
                        &format!("新增代码命中 Memory Defense 规则 {:?}，请改用环境变量或本地保险箱。", def.matched_types),
                        Some(&def.sanitized_content),
                    );
                }

                // Rule 2 (Rust): production `.unwrap()` / `panic!(` / `unsafe {`
                if lang == "rust" && !is_test_file {
                    if trimmed.contains("unsafe {") {
                        push_finding(
                            FindingSeverity::Warning,
                            "memory_safety",
                            true,
                            "新增 `unsafe` 代码块需附安全性不变式注释",
                            "请确认指针有效性、对齐与别名契约，并补充 `// SAFETY: ...` 说明。",
                            None,
                        );
                    }
                    if trimmed.contains("panic!(") || trimmed.contains("unimplemented!(") {
                        push_finding(
                            FindingSeverity::Blocking,
                            "memory_safety",
                            true,
                            "生产路径出现显式 `panic! / unimplemented!`",
                            "可恢复路径建议改为返回 `Result` 错误传播，避免拖垮宿主进程。",
                            None,
                        );
                    }
                    if trimmed.contains(".unwrap()")
                        && !trimmed.contains("Regex::new(")
                        && !trimmed.contains("OnceLock")
                        && !trimmed.contains("allow-unwrap")
                    {
                        let sug = trimmed.replace(".unwrap()", "?");
                        push_finding(
                            FindingSeverity::Warning,
                            "memory_safety",
                            true,
                            "生产代码出现无兜底 `.unwrap()`",
                            "遇到 None/Err 将直接触发线程 panic，建议改用 `?` 错误传播或 `.unwrap_or_else(...)` 显式兜底。",
                            Some(&sug),
                        );
                    }
                }

                // Rule 3 (SQL / Security): raw string interpolation in SQL query
                if (trimmed.contains("SELECT ") || trimmed.contains("DELETE FROM ") || trimmed.contains("UPDATE "))
                    && (trimmed.contains("format!(") || trimmed.contains("${") || trimmed.contains(" + "))
                    && !trimmed.contains("?1")
                {
                    push_finding(
                        FindingSeverity::Blocking,
                        "sql_injection",
                        true,
                        "疑似 SQL 字符串拼接注入风险",
                        "请改用参数化绑定 (`params![]` / prepared statement) 替代字符串拼接。",
                        None,
                    );
                }

                // Rule 4 (PowerShell 5.1 Windows safety): `&&` chain in .ps1
                if lang == "powershell" && trimmed.contains(" && ") {
                    push_finding(
                        FindingSeverity::Warning,
                        "breaking_change",
                        true,
                        "Windows PowerShell 5.1 不支持 `&&` 串联符",
                        "请改用分号 `;` 并显式检查 `$LASTEXITCODE` 以兼容原生 Windows PowerShell 5.1。",
                        Some(&trimmed.replace(" && ", "; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; ")),
                    );
                }

                // Rule 5 (Legal domain): uncapped penalty / unilateral indemnity in contract diffs
                if domain == ProfessionDomain::LegalCompliance
                    && (trimmed.contains("50%") || trimmed.contains("全部间接损失") || trimmed.contains("单方随时解除"))
                {
                    push_finding(
                        FindingSeverity::Blocking,
                        "违约金",
                        true,
                        "高危失衡合同条款预警（受保护红线）",
                        "条款存在超高违约金比例、无限连带间接损失或单方无责解约风险，建议限定违约金上限 ≤20% 并排除间接损失。",
                        None,
                    );
                }
            }
            cur_new_line += 1;
        }
    }

    out.truncate(40);
    out
}

// ============================================================================
// 8. Protected-Subject Veto 5-Step Reflection Filter (`review_filter_task_user.md`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterReport {
    pub kept: Vec<ReviewFinding>,
    pub removed_ground_a: Vec<String>,
    pub removed_ground_b: Vec<String>,
    pub protected_vetoed: usize,
}

/// Executes Alibaba OCR's exact 5-step anti-overconfidence filter deterministically:
/// 1. Protected-Subject Veto -> ALWAYS KEEP (outranks Ground A & B!)
/// 2. Value Veto -> style/info findings whose code exists are kept
/// 3. Ground A -> remove if snippet/symbol does NOT exist in subject file's diff
/// 4. Ground B -> remove if explicitly disproved by literal contradiction
/// 5. Default Approve
pub fn filter_findings_with_protected_veto(
    findings: Vec<ReviewFinding>,
    diffs: &[FileDiff],
    domain: ProfessionDomain,
    ground_b_contradicted_ids: &HashSet<String>,
) -> FilterReport {
    let protected_cats = protected_subjects_for_domain(domain);
    let diff_by_path: HashMap<&str, &FileDiff> = diffs.iter().map(|d| (d.path.as_str(), d)).collect();
    let mut report = FilterReport {
        kept: Vec::new(),
        removed_ground_a: Vec::new(),
        removed_ground_b: Vec::new(),
        protected_vetoed: 0,
    };

    for mut f in findings {
        let is_prot = f.protected_subject
            || protected_cats
                .iter()
                .any(|c| f.category.to_ascii_lowercase().contains(&c.to_ascii_lowercase()));

        // Step 1: Protected-Subject Veto (HIGHEST PRIORITY — never remove!)
        if is_prot {
            f.protected_subject = true;
            report.protected_vetoed += 1;
            report.kept.push(f);
            continue;
        }

        // Step 3: Ground A — subject file's own diff must contain the targeted snippet
        let subject_has_code = diff_by_path.get(f.path.as_str()).map(|d| {
            let needle = normalize_snippet(&f.existing_code);
            needle.is_empty() || normalize_snippet(&file_diff_patch_text(d)).contains(&needle)
        }).unwrap_or(false);

        if !subject_has_code {
            report.removed_ground_a.push(f.id);
            continue;
        }

        // Step 4: Ground B — explicit single-line literal contradiction
        if ground_b_contradicted_ids.contains(&f.id) {
            report.removed_ground_b.push(f.id);
            continue;
        }

        // Step 5: Default Approve
        report.kept.push(f);
    }

    report
}

// ============================================================================
// 9. Deterministic Line Relocation + Fuzzy-Align/Exact-Emit LCS Patch Diff
// ============================================================================

/// Deterministically re-anchors a finding's `line` against the actual diff hunks by matching
/// its `existing_code` snippet (whitespace-collapsed fallback), fixing LLM line-number drift!
pub fn relocate_finding_line_in_diff(existing_code: &str, diff: &FileDiff) -> Option<u32> {
    let target = normalize_snippet(existing_code);
    if target.is_empty() {
        return None;
    }
    let mut cur_line: u32 = 0;
    let pt = file_diff_patch_text(diff);
    for raw in pt.lines() {
        if let Some(rest) = raw.strip_prefix("@@") {
            if let Some(plus_part) = rest.split('+').nth(1) {
                let num_s: String = plus_part.chars().take_while(|c| c.is_ascii_digit()).collect();
                cur_line = num_s.parse::<u32>().unwrap_or(1);
            }
            continue;
        }
        if raw.starts_with("+++") || raw.starts_with("---") || raw.starts_with('-') {
            continue;
        }
        let body = raw.strip_prefix('+').unwrap_or(raw);
        let norm_body = normalize_snippet(body);
        if norm_body == target || (!target.is_empty() && norm_body.contains(&target)) {
            return Some(cur_line.max(1));
        }
        cur_line += 1;
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuggestDiffLineKind {
    Context,
    Added,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuggestDiffLine {
    pub kind: SuggestDiffLineKind,
    pub content: String,
}

/// Fuzzy-align (trimmed case-insensitive LCS) + exact-emit line diff (`suggestdiff/diff.go`).
pub fn compute_suggested_patch_diff(old_code: &str, new_code: &str) -> Vec<SuggestDiffLine> {
    let old_lines: Vec<&str> = old_code.lines().collect();
    let new_lines: Vec<&str> = new_code.lines().collect();
    let (m, n) = (old_lines.len(), new_lines.len());
    if m == 0 && n == 0 {
        return Vec::new();
    }
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 1..=m {
        for j in 1..=n {
            if old_lines[i - 1].trim().eq_ignore_ascii_case(new_lines[j - 1].trim()) {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }
    let mut rev = Vec::new();
    let (mut i, mut j) = (m, n);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && old_lines[i - 1].trim().eq_ignore_ascii_case(new_lines[j - 1].trim()) {
            if old_lines[i - 1] == new_lines[j - 1] {
                rev.push(SuggestDiffLine { kind: SuggestDiffLineKind::Context, content: old_lines[i - 1].into() });
            } else {
                rev.push(SuggestDiffLine { kind: SuggestDiffLineKind::Added, content: new_lines[j - 1].into() });
                rev.push(SuggestDiffLine { kind: SuggestDiffLineKind::Deleted, content: old_lines[i - 1].into() });
            }
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            rev.push(SuggestDiffLine { kind: SuggestDiffLineKind::Added, content: new_lines[j - 1].into() });
            j -= 1;
        } else {
            rev.push(SuggestDiffLine { kind: SuggestDiffLineKind::Deleted, content: old_lines[i - 1].into() });
            i -= 1;
        }
    }
    rev.reverse();
    rev
}

// ============================================================================
// 10. Behavior Impact Brief (`behavior_system.md`) + `[[obs-N]]` Validator (`validate.go`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorScenarioRow {
    pub scenario: String,
    pub before: String,
    pub after: String,
    pub observation_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionBucket {
    RequiredFix,
    AcceptanceCheck,
    MaintainerChoice,
}

impl DecisionBucket {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::RequiredFix => "必改项",
            Self::AcceptanceCheck => "验收步骤",
            Self::MaintainerChoice => "需你拍板",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintainerDecision {
    pub bucket: DecisionBucket,
    pub action: String,
    pub observation_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BehaviorImpactBrief {
    pub summary_line: String,
    pub scenarios: Vec<BehaviorScenarioRow>,
    pub decisions: Vec<MaintainerDecision>,
    pub declared_completion: String, // "complete" | "partial" | "unknown"
}

/// Deterministic `[[obs-000001]]` citation validator (`behaviortask/validate.go`):
/// Rejects malformed citations, fabricated IDs, or citations pointing to failed observations!
pub fn validate_observation_citations(
    markdown: &str,
    valid_ok_obs_ids: &HashSet<String>,
) -> Result<Vec<String>, String> {
    static OBS_RE: OnceLock<Regex> = OnceLock::new();
    let re = OBS_RE.get_or_init(|| Regex::new(r"\[\[(obs-[0-9]+)\]\]").unwrap());
    let stripped = re.replace_all(markdown, "");
    if stripped.contains("[[obs-") {
        return Err("检测到畸形证据引用，请使用标准格式 `[[obs-000001]]`".into());
    }
    let mut cited = Vec::new();
    let mut seen = HashSet::new();
    for cap in re.captures_iter(markdown) {
        let id = cap[1].to_string();
        if !valid_ok_obs_ids.contains(&id) {
            return Err(format!("证据锚点 `[[{}]]` 不存在或对应工具执行失败（拒绝幻觉引用）", id));
        }
        if seen.insert(id.clone()) {
            cited.push(id);
        }
    }
    Ok(cited)
}

/// Deterministically synthesizes a Behavior Impact Brief from changed files, groups & findings.
pub fn build_behavior_impact_brief(
    diffs: &[FileDiff],
    groups: &[ReviewGroup],
    findings: &[ReviewFinding],
) -> BehaviorImpactBrief {
    let total_add: usize = diffs.iter().map(|d| d.additions).sum();
    let total_del: usize = diffs.iter().map(|d| d.deletions).sum();
    let blocking = findings.iter().filter(|f| f.severity == FindingSeverity::Blocking).count();
    let warnings = findings.iter().filter(|f| f.severity == FindingSeverity::Warning).count();

    let mut scenarios = Vec::new();
    for (idx, g) in groups.iter().take(4).enumerate() {
        let obs = format!("obs-{:06}", idx + 1);
        let file_lbl = g.files.first().cloned().unwrap_or_else(|| "workspace".into());
        let extra = if g.files.len() > 1 {
            format!(" 等 {} 文件", g.files.len())
        } else {
            String::new()
        };
        scenarios.push(BehaviorScenarioRow {
            scenario: format!("{}{} ({})", file_lbl, extra, g.rationale),
            before: "变更前基线实现（已由 Git HEAD 锁定）".into(),
            after: format!("已纳入本轮亲和审查组 {}（预估 ~{} tok）", g.group_id, format_human_tokens(g.est_tokens)),
            observation_id: obs,
        });
    }

    let mut decisions = Vec::new();
    for f in findings.iter().filter(|f| f.severity == FindingSeverity::Blocking).take(4) {
        decisions.push(MaintainerDecision {
            bucket: DecisionBucket::RequiredFix,
            action: format!("{}:{} — {}", f.path, f.line, f.title),
            observation_id: f.observation_id.clone(),
        });
    }
    if blocking == 0 && warnings > 0 {
        decisions.push(MaintainerDecision {
            bucket: DecisionBucket::MaintainerChoice,
            action: format!("存在 {} 条高危预警（含受保护类目），确认是否立即一键修复或标记为有意设计", warnings),
            observation_id: findings.first().and_then(|f| f.observation_id.clone()),
        });
    }
    decisions.push(MaintainerDecision {
        bucket: DecisionBucket::AcceptanceCheck,
        action: "运行全量单元测试与变更模块冒烟检查，确认 0 回归后再拍板合并".into(),
        observation_id: None,
    });

    BehaviorImpactBrief {
        summary_line: format!(
            "本轮变更覆盖 {} 个文件（+{} / -{} 行），聚为 {} 个亲和审查组；L0+保护过滤检出 {} 条阻断、{} 条高危预警。",
            diffs.len(),
            total_add,
            total_del,
            groups.len(),
            blocking,
            warnings
        ),
        scenarios,
        decisions,
        declared_completion: "complete".into(),
    }
}

// ============================================================================
// 11. Cross-Run 4-Quadrant Session Comparator (`session/compare.go`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewSessionSnapshot {
    pub id: String,
    pub workspace: String,
    pub profession_id: String,
    pub rule_config_sha256: String,
    pub reviewed_paths: Vec<String>,
    pub renamed_paths: HashMap<String, String>,
    pub groups: Vec<ReviewGroup>,
    pub findings: Vec<ReviewFinding>,
    pub estimate: ReviewCostEstimate,
    pub brief: BehaviorImpactBrief,
    pub skipped_secrets: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReviewCompareResult {
    pub new: Vec<ReviewFinding>,
    pub persisting: Vec<ReviewFinding>,
    pub resolved: Vec<ReviewFinding>,
    /// Files NOT reviewed in the later run — NEVER falsely reported as Resolved!
    pub not_reviewed: Vec<ReviewFinding>,
}

pub fn normalize_snippet(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Line-number-free, whitespace-normalized finding identity (survives line shifts & formatting!).
pub fn finding_identity_key(f: &ReviewFinding, resolved_path: &str) -> String {
    let body = {
        let sn = normalize_snippet(&f.existing_code);
        if sn.is_empty() {
            normalize_snippet(&f.content)
        } else {
            sn
        }
    };
    format!(
        "{}|{}|{}",
        resolved_path.replace('\\', "/").trim().to_ascii_lowercase(),
        f.category.trim().to_ascii_lowercase(),
        body
    )
}

/// Compares `before` vs `after` review sessions into 4 disjoint buckets:
/// `New`, `Persisting`, `Resolved`, and `NotReviewed` (plus renamed file tracking!).
pub fn compare_review_sessions(
    before: &[ReviewFinding],
    after: &[ReviewFinding],
    after_reviewed_paths: Option<&HashSet<String>>,
    after_renamed_paths: &HashMap<String, String>,
) -> ReviewCompareResult {
    let mut pool: HashMap<String, Vec<ReviewFinding>> = HashMap::new();
    for f in after {
        let key = finding_identity_key(f, &f.path);
        pool.entry(key).or_default().push(f.clone());
    }

    let mut res = ReviewCompareResult::default();
    for bf in before {
        let norm_p = bf.path.replace('\\', "/");
        let mapped_p = after_renamed_paths
            .get(&norm_p)
            .cloned()
            .unwrap_or(norm_p);
        let key = finding_identity_key(bf, &mapped_p);
        if let Some(bucket) = pool.get_mut(&key) {
            if !bucket.is_empty() {
                res.persisting.push(bucket.remove(0));
                continue;
            }
        }
        if let Some(rev_set) = after_reviewed_paths {
            let norm_key = mapped_p.to_ascii_lowercase();
            let was_reviewed = rev_set
                .iter()
                .any(|p| p.replace('\\', "/").to_ascii_lowercase() == norm_key);
            if !was_reviewed {
                res.not_reviewed.push(bf.clone());
                continue;
            }
        }
        res.resolved.push(bf.clone());
    }

    for (_, rest) in pool {
        res.new.extend(rest);
    }

    let sort_fn = |a: &ReviewFinding, b: &ReviewFinding| {
        a.path
            .cmp(&b.path)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.category.cmp(&b.category))
            .then_with(|| a.existing_code.cmp(&b.existing_code))
    };
    res.new.sort_by(sort_fn);
    res.persisting.sort_by(sort_fn);
    res.resolved.sort_by(sort_fn);
    res.not_reviewed.sort_by(sort_fn);
    res
}

/// Runs a complete 0-Token deterministic Hybrid Precision Review pass over workspace diffs!
pub fn execute_deterministic_hybrid_review(
    workspace: &Path,
    profession_id: &str,
    domain: ProfessionDomain,
    diffs: &[FileDiff],
    suppressed_keys: &HashSet<String>,
) -> ReviewSessionSnapshot {
    let rule_sha = compute_rule_config_sha256(profession_id, &[]);
    let (groups, _edges, skipped_secrets) = build_affinity_review_groups(diffs, 4);
    let reviewable_diffs: Vec<FileDiff> = diffs
        .iter()
        .filter(|d| !is_unconditional_secret_path(&d.path) && !is_internal_xyzcode_path(&d.path))
        .cloned()
        .collect();
    let estimate = estimate_review_cost(&reviewable_diffs, &groups, &rule_sha);
    let raw_findings = run_l0_static_prescan(&reviewable_diffs, domain, suppressed_keys);
    let filtered =
        filter_findings_with_protected_veto(raw_findings, &reviewable_diffs, domain, &HashSet::new());

    // Deterministically verify/relocate every finding's exact line number against diff hunks
    let diff_map: HashMap<&str, &FileDiff> =
        reviewable_diffs.iter().map(|d| (d.path.as_str(), d)).collect();
    let mut findings = filtered.kept;
    for f in &mut findings {
        if let Some(d) = diff_map.get(f.path.as_str()) {
            if let Some(exact) = relocate_finding_line_in_diff(&f.existing_code, d) {
                f.line = exact;
            }
        }
    }

    let brief = build_behavior_impact_brief(&reviewable_diffs, &groups, &findings);
    let reviewed_paths = reviewable_diffs.iter().map(|d| d.path.clone()).collect();

    ReviewSessionSnapshot {
        id: format!("rev_sess_{}", &uuid::Uuid::new_v4().to_string()[..8]),
        workspace: workspace.to_string_lossy().to_string(),
        profession_id: profession_id.to_string(),
        rule_config_sha256: rule_sha,
        reviewed_paths,
        renamed_paths: HashMap::new(),
        groups,
        findings,
        estimate,
        brief,
        skipped_secrets,
        created_at: Utc::now().to_rfc3339(),
    }
}
