//! Context Bank Engine (100% Pure Rust, Zero Extra LLM Tokens):
//! - Cross-session / cross-worktree reusable context assets (Snippet / DebugContext / SessionPattern / PinnedRule)
//! - 0-Token Habit Engine: detects phrases repeated >= 3 times across sessions and proposes 1-click banking
//! - L0 Deterministic "抽丝剥茧" Surgical Distiller: strips noise, extracts files/errors/commands/constraints
//! - `#shortcut` instant autocomplete & team-shareable `context-bank.json` export/import

use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BankCategory {
    /// 高频快捷语 / 常用约束口令
    Snippet,
    /// 调试现场包（报错 + 路径 + 复现命令）
    DebugContext,
    /// 跨会话借鉴成功套路
    SessionPattern,
    /// 项目 / 团队常驻规范
    PinnedRule,
}

impl BankCategory {
    pub fn all() -> [BankCategory; 4] {
        [
            BankCategory::Snippet,
            BankCategory::DebugContext,
            BankCategory::SessionPattern,
            BankCategory::PinnedRule,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            BankCategory::Snippet => "快捷口令",
            BankCategory::DebugContext => "调试现场",
            BankCategory::SessionPattern => "跨会话借鉴",
            BankCategory::PinnedRule => "常驻规范",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankRevision {
    pub saved_at: String,
    pub content: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankEntry {
    pub id: String,
    /// Short `#trigger` slug without `#`, e.g. `min-diff`, `root-cause`
    pub shortcut: String,
    pub title: String,
    pub category: BankCategory,
    pub content: String,
    #[serde(default)]
    pub distilled_from_chars: usize,
    /// `None` = global across all workspaces; `Some(cwd)` = repo-specific
    pub scope_workspace: Option<String>,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub use_count: u32,
    pub last_used_at: Option<String>,
    /// v2.3: Rolling last-5 revision snapshots for 1-click rollback!
    #[serde(default)]
    pub revisions: Vec<BankRevision>,
    pub created_at: String,
    pub updated_at: String,
}

impl BankEntry {
    pub fn push_revision(&mut self, note: impl Into<String>) {
        if self.content.trim().is_empty() {
            return;
        }
        if self.revisions.first().map(|r| r.content == self.content).unwrap_or(false) {
            return;
        }
        self.revisions.insert(
            0,
            BankRevision {
                saved_at: Utc::now().format("%m-%d %H:%M").to_string(),
                content: self.content.clone(),
                note: note.into(),
            },
        );
        self.revisions.truncate(5);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitCandidate {
    pub phrase: String,
    pub count: u32,
    pub suggested_shortcut: String,
    pub last_seen_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistillReport {
    pub original_chars: usize,
    pub distilled_chars: usize,
    pub saved_pct: u32,
    pub estimated_tokens_saved: u64,
    pub distilled_text: String,
    pub extracted_paths: Vec<String>,
    pub extracted_commands: Vec<String>,
}

/// Normalizes a user shortcut slug (lowercase ASCII/digits/`-`/`_`, strips leading `#`).
pub fn normalize_shortcut(raw: &str, fallback_title: &str) -> String {
    let clean: String = raw
        .trim()
        .trim_start_matches('#')
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() {
                '-'
            } else {
                '\0'
            }
        })
        .filter(|&c| c != '\0')
        .take(24)
        .collect();
    if !clean.is_empty() {
        return clean;
    }
    let from_title: String = fallback_title
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .map(|c| c.to_ascii_lowercase())
        .take(16)
        .collect();
    if !from_title.is_empty() {
        from_title
    } else {
        format!("ctx-{}", &Uuid::new_v4().to_string()[..5])
    }
}

/// Out-of-the-box 6 high-frequency engineering seed entries so `#` works from Minute 1.
pub fn default_seed_entries() -> Vec<BankEntry> {
    let now = Utc::now().to_rfc3339();
    let specs = [
        (
            "seed_root_cause",
            "root-cause",
            "先定位根因再动代码",
            BankCategory::Snippet,
            "请先基于真实源码与日志定位精确根因，用 3 句话说明触发链路和影响面，确认最小修复方案后再修改代码，禁止盲猜试错。",
            vec!["debug", "根因"],
            true,
        ),
        (
            "seed_min_diff",
            "min-diff",
            "最小 Diff · 严禁改老测试",
            BankCategory::PinnedRule,
            "严格执行最小化改动原则：只修改与当前任务直接相关的文件；严禁修改或删除 Git HEAD 中已有的测试用例来凑绿灯；改完必须运行相关单元测试验证。",
            vec!["护栏", "测试锁"],
            true,
        ),
        (
            "seed_repro",
            "repro",
            "调试现场四要素复现",
            BankCategory::DebugContext,
            "请按以下四要素排查：\n1. 最小复现步骤与执行命令\n2. 实际报错堆栈/退出码\n3. 预期行为与关键文件行号\n4. 已排除的无关方向（避免重复踩坑）",
            vec!["debug", "复现"],
            false,
        ),
        (
            "seed_review",
            "review",
            "生产级代码审阅清单",
            BankCategory::SessionPattern,
            "请以资深工程师视角逐项审查当前 Diff：1) 边界条件与空值/并发竞态；2) 路径穿越/注入/密钥泄露风险；3) 性能热点与无意义分配；4) 模块职责是否清晰、杜绝巨石代码。",
            vec!["review", "安全"],
            false,
        ),
        (
            "seed_api_contract",
            "api-contract",
            "接口契约与兼容性核查",
            BankCategory::PinnedRule,
            "修改接口或持久化 Schema 时必须保证向后兼容（新增字段使用默认值，不破坏旧数据反序列化），并补充端到端往返序列化测试。",
            vec!["api", "兼容"],
            false,
        ),
        (
            "seed_perf_audit",
            "perf-audit",
            "轻量与性能瓶颈排查",
            BankCategory::SessionPattern,
            "检查是否存在阻塞 UI 线程的同步 I/O、无超时子进程等待、多余克隆或未清理的后台资源；优先用零依赖原生方案保持极速启动与低内存。",
            vec!["性能", "轻量"],
            false,
        ),
    ];

    specs
        .into_iter()
        .map(|(id, sc, title, cat, content, tags, pinned)| BankEntry {
            id: id.to_string(),
            shortcut: sc.to_string(),
            title: title.to_string(),
            category: cat,
            content: content.to_string(),
            distilled_from_chars: content.chars().count(),
            scope_workspace: None,
            tags: tags.into_iter().map(String::from).collect(),
            pinned,
            use_count: if pinned { 1 } else { 0 },
            last_used_at: None,
            revisions: vec![],
            created_at: now.clone(),
            updated_at: now.clone(),
        })
        .collect()
}

/// L0 Deterministic "抽丝剥茧" Surgical Context Distiller (0 LLM tokens, <2ms).
/// Strips filler & duplicate noise, extracts file paths, shell commands, error anchors & hard constraints.
pub fn distill_context_l0(raw: &str) -> DistillReport {
    static PATH_RE: OnceLock<Regex> = OnceLock::new();
    static CMD_RE: OnceLock<Regex> = OnceLock::new();
    static ERR_RE: OnceLock<Regex> = OnceLock::new();
    static RULE_RE: OnceLock<Regex> = OnceLock::new();

    let path_re = PATH_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:[a-z0-9_.-]+/)+[a-z0-9_.-]+\.(?:rs|ts|tsx|js|py|go|toml|json|md|sql|yml|yaml)\b").unwrap()
    });
    let cmd_re = CMD_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:cargo|git|npm|pnpm|pytest|python|rustc|go|docker|gh)\s+[a-z0-9_./:=+-]+(?:\s+[a-z0-9_./:=+-]+){0,4}").unwrap()
    });
    let err_re = ERR_RE.get_or_init(|| {
        Regex::new(r"(?i)(error\[e\d+\]|panicked at|failed|exception|http\s+[45]\d\d|timeout|报错|失败|阻塞|越界|拦截)").unwrap()
    });
    let rule_re = RULE_RE.get_or_init(|| {
        Regex::new(r"(?i)(严禁|禁止|必须|不要|务必|确保|不要改|不得|must|never|always|only)").unwrap()
    });

    let original_chars = raw.chars().count();
    let mut paths: Vec<String> = Vec::new();
    let mut seen_paths = HashSet::new();
    for m in path_re.find_iter(raw) {
        let s = m.as_str().to_string();
        if seen_paths.insert(s.clone()) && paths.len() < 8 {
            paths.push(s);
        }
    }

    let mut commands: Vec<String> = Vec::new();
    let mut seen_cmds = HashSet::new();
    for m in cmd_re.find_iter(raw) {
        let s = m.as_str().trim().to_string();
        if seen_cmds.insert(s.clone()) && commands.len() < 5 {
            commands.push(s);
        }
    }

    let mut errors: Vec<String> = Vec::new();
    let mut rules: Vec<String> = Vec::new();
    let mut key_points: Vec<String> = Vec::new();
    let mut seen_lines = HashSet::new();

    for line in raw.lines() {
        let t = line.trim().trim_start_matches(['-', '*', '•', '>', '#']).trim();
        if t.chars().count() < 6 {
            continue;
        }
        // Skip noisy boilerplate greetings & raw timestamp/progress lines
        let low = t.to_lowercase();
        if low.starts_with("compiling ")
            || low.starts_with("downloading ")
            || low.starts_with("running ")
            || low.starts_with("你好")
            || low.starts_with("谢谢")
            || low.starts_with("ok")
        {
            continue;
        }
        let dedup_key: String = t.chars().take(48).collect();
        if !seen_lines.insert(dedup_key) {
            continue;
        }
        let compact: String = t.chars().take(120).collect();
        if err_re.is_match(t) && errors.len() < 4 {
            errors.push(compact);
        } else if rule_re.is_match(t) && rules.len() < 5 {
            rules.push(compact);
        } else if key_points.len() < 4 {
            key_points.push(compact);
        }
    }

    let mut sections = Vec::new();
    if !key_points.is_empty() {
        sections.push(format!("【核心要点】\n- {}", key_points.join("\n- ")));
    }
    if !rules.is_empty() {
        sections.push(format!("【硬约束】\n- {}", rules.join("\n- ")));
    }
    if !errors.is_empty() {
        sections.push(format!("【报错/异常锚点】\n- {}", errors.join("\n- ")));
    }
    if !paths.is_empty() {
        sections.push(format!("【关键文件】{}", paths.join(", ")));
    }
    if !commands.is_empty() {
        sections.push(format!("【验证/复现命令】`{}`", commands.join("` | `")));
    }

    let distilled_text = if sections.is_empty() {
        raw.trim().chars().take(280).collect()
    } else {
        sections.join("\n")
    };
    let distilled_chars = distilled_text.chars().count();
    let saved_chars = original_chars.saturating_sub(distilled_chars);
    let saved_pct = if original_chars > 0 {
        ((saved_chars as f64 / original_chars as f64) * 100.0).round() as u32
    } else {
        0
    };
    let estimated_tokens_saved = (saved_chars as f64 / 2.8).round() as u64;

    DistillReport {
        original_chars,
        distilled_chars,
        saved_pct,
        estimated_tokens_saved,
        distilled_text,
        extracted_paths: paths,
        extracted_commands: commands,
    }
}

/// Extracts candidate repeatable user phrases (8..=140 chars) from a message for 0-Token Habit Learning.
pub fn extract_habit_phrases(user_text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for seg in user_text.split(['\n', '。', '；', ';']) {
        let s = seg.trim();
        let len = s.chars().count();
        if !(8..=140).contains(&len) {
            continue;
        }
        // Ignore slash commands or pure URLs
        if s.starts_with('/') || s.starts_with("http://") || s.starts_with("https://") {
            continue;
        }
        let key = s.to_lowercase();
        if seen.insert(key) {
            out.push(s.to_string());
        }
        if out.len() >= 4 {
            break;
        }
    }
    out
}

/// Ranks Context Bank entries for `#shortcut` autocomplete & cross-session recommendations.
pub fn rank_bank_entries(
    entries: &[BankEntry],
    query: &str,
    current_workspace: Option<&str>,
    limit: usize,
) -> Vec<BankEntry> {
    let q = query.trim().trim_start_matches('#').to_lowercase();
    let mut scored: Vec<(i64, BankEntry)> = Vec::new();

    for e in entries {
        // Respect repo-scoped entries: hide entries locked to a different repo unless explicitly searched
        let same_repo = match (&e.scope_workspace, current_workspace) {
            (None, _) => true,
            (Some(s), Some(cur)) => s.eq_ignore_ascii_case(cur),
            (Some(_), None) => false,
        };
        if !same_repo && q.is_empty() {
            continue;
        }

        let sc_low = e.shortcut.to_lowercase();
        let title_low = e.title.to_lowercase();
        let content_low = e.content.to_lowercase();
        let tags_low = e.tags.join(" ").to_lowercase();

        let mut score: i64 = (e.use_count as i64) * 4 + if e.pinned { 25 } else { 0 };
        if e.scope_workspace.is_some() && same_repo {
            score += 18;
        }

        if !q.is_empty() {
            if sc_low == q {
                score += 120;
            } else if sc_low.starts_with(&q) {
                score += 80;
            } else if title_low.contains(&q) || tags_low.contains(&q) {
                score += 45;
            } else if content_low.contains(&q) {
                score += 20;
            } else {
                // Multi-keyword partial overlap for cross-session recommendation
                let words: Vec<&str> = q.split_whitespace().filter(|w| w.chars().count() >= 2).collect();
                let hits = words
                    .iter()
                    .filter(|w| title_low.contains(**w) || content_low.contains(**w) || tags_low.contains(**w))
                    .count();
                if hits == 0 {
                    continue;
                }
                score += (hits as i64) * 15;
            }
        }
        scored.push((score, e.clone()));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.use_count.cmp(&a.1.use_count)));
    scored.into_iter().take(limit).map(|(_, e)| e).collect()
}

/// Expands inline `#shortcut` tokens in a user message against Context Bank entries.
/// Returns `(expanded_prompt, matched_entry_ids)`.
pub fn expand_hash_shortcuts(text: &str, entries: &[BankEntry]) -> (String, Vec<String>) {
    static HASH_RE: OnceLock<Regex> = OnceLock::new();
    let re = HASH_RE.get_or_init(|| Regex::new(r"(?:^|\s)#([a-zA-Z0-9_-]{2,24})\b").unwrap());

    let mut matched_blocks = Vec::new();
    let mut matched_ids = Vec::new();
    let mut seen = HashSet::new();

    for cap in re.captures_iter(text) {
        let Some(m) = cap.get(1) else { continue };
        let slug = m.as_str().to_lowercase();
        if let Some(entry) = entries.iter().find(|e| e.shortcut.eq_ignore_ascii_case(&slug)) {
            if seen.insert(entry.id.clone()) {
                matched_ids.push(entry.id.clone());
                matched_blocks.push(format!(
                    "[上下文银行 #{} · {}]\n{}",
                    entry.shortcut, entry.title, entry.content
                ));
            }
        }
    }

    if matched_blocks.is_empty() {
        (text.to_string(), vec![])
    } else {
        (
            format!("{}\n\n{}", text, matched_blocks.join("\n\n")),
            matched_ids,
        )
    }
}

/// Extracts unique `{{var_name}}` dynamic template variables from a Context Bank entry.
pub fn extract_template_vars(text: &str) -> Vec<String> {
    static VAR_RE: OnceLock<Regex> = OnceLock::new();
    let re = VAR_RE.get_or_init(|| Regex::new(r"\{\{\s*([^{}\s]{1,32})\s*\}\}").unwrap());
    let mut vars = Vec::new();
    let mut seen = HashSet::new();
    for cap in re.captures_iter(text) {
        if let Some(m) = cap.get(1) {
            let name = m.as_str().to_string();
            if seen.insert(name.clone()) {
                vars.push(name);
            }
        }
    }
    vars
}

/// Substitutes `{{var_name}}` placeholders with user-supplied values (leaving unfilled ones intact).
pub fn render_template_vars(text: &str, values: &std::collections::HashMap<String, String>) -> String {
    let mut out = text.to_string();
    for (k, v) in values {
        let trimmed = v.trim();
        if trimmed.is_empty() {
            continue;
        }
        let pat_tight = format!("{{{{{}}}}}", k);
        let pat_spaced = format!("{{{{ {} }}}}", k);
        out = out.replace(&pat_tight, trimmed).replace(&pat_spaced, trimmed);
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct BankStats {
    pub total_entries: usize,
    pub total_uses: u32,
    pub pinned_count: usize,
    pub repo_scoped_count: usize,
    pub estimated_tokens_saved: usize,
}

pub fn compute_bank_stats(entries: &[BankEntry]) -> BankStats {
    let mut st = BankStats {
        total_entries: entries.len(),
        ..Default::default()
    };
    for e in entries {
        st.total_uses = st.total_uses.saturating_add(e.use_count);
        if e.pinned {
            st.pinned_count += 1;
        }
        if e.scope_workspace.is_some() {
            st.repo_scoped_count += 1;
        }
        let content_chars = e.content.chars().count();
        let saved_per_use = e.distilled_from_chars.saturating_sub(content_chars) / 2
            + (content_chars / 3).max(8);
        st.estimated_tokens_saved = st
            .estimated_tokens_saved
            .saturating_add(saved_per_use * (e.use_count.max(1) as usize));
    }
    st
}

// ============================================================================
// Context Bank v2.3: Domain Packs, Multi-Entry Bundle Composer & 0-Token Deduplication
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct BankDomainPack {
    pub id: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub entries: &'static [(&'static str, &'static str, BankCategory, &'static str)],
}

pub fn builtin_domain_packs() -> &'static [BankDomainPack] {
    &[
        BankDomainPack {
            id: "rust_backend",
            name: "Rust / 后端排障包",
            tagline: "借用检查 · 并发竞态 · 零告警发布清单",
            entries: &[
                ("rust-zero-warn", "Rust 零警告与边界加固", BankCategory::PinnedRule, "所有修改必须通过 `cargo test --workspace` 与零编译器警告；严禁对外部输入使用未校验的 `unwrap()` 或 UTF-8 字节下标切片。"),
                ("async-deadlock", "异步锁与超时排查", BankCategory::DebugContext, "检查 `Mutex` 是否跨 `.await` 持有、子进程是否设置硬超时、SQLite 是否开启 `WAL + busy_timeout`，并给出最小复现单测。"),
                ("schema-compat", "数据持久化向后兼容", BankCategory::SessionPattern, "新增结构体字段必须加 `#[serde(default)]`，确保老用户本地 SQLite/JSON 数据零迁移无缝反序列化。"),
            ],
        },
        BankDomainPack {
            id: "frontend_craft",
            name: "前端 / UI 视觉打磨包",
            tagline: "同心圆角 · 零裁切 · 双主题对比度",
            entries: &[
                ("ui-apple-craft", "Apple/Linear 细节打磨清单", BankCategory::Snippet, "逐项检查：1) 同心圆角比例统一；2) 窄分屏零重叠/零文字裁切；3) 悬停与按压手感反馈；4) 浅色/深色双主题对比度一致。"),
                ("ui-layout-audit", "响应式与滚动溢出自检", BankCategory::DebugContext, "检查长列表是否包裹在有界 `ScrollArea` 中、右侧按钮是否会压住左侧长标题（需 `.truncate()` 或固定宽度预留）。"),
            ],
        },
        BankDomainPack {
            id: "security_audit",
            name: "安全审计与红线包",
            tagline: "路径穿越 · 凭据脱敏 · 最小权限",
            entries: &[
                ("sec-path-fence", "路径穿越与文件名净化", BankCategory::PinnedRule, "所有外部路径必须经规范化校验确保严格落在工作区内，拦截 `..`、隐藏点文件与 NUL 二进制负载。"),
                ("sec-secret-mask", "日志与 URL 凭据零明文", BankCategory::PinnedRule, "严禁将 API Key、Token 或带凭据的 Query String 写入日志、异常信息或跨进程环境变量。"),
            ],
        },
        BankDomainPack {
            id: "refactor_tdd",
            name: "架构重构与 TDD 包",
            tagline: "反屎山拆解 · 先测后改 · 小步提交",
            entries: &[
                ("tdd-red-green", "先写失败回归测试再修复", BankCategory::SessionPattern, "先针对 `{{bug_name}}` 编写可稳定复现的失败单测，再做最小实现让单测转绿，最后复跑全量套件确认零回归。"),
                ("anti-spaghetti", "反屎山模块化拆解规范", BankCategory::Snippet, "单文件超过 1000 行或函数超过 200 行时按单一职责拆分子模块，抽离重复样板构造器，保持零死代码与清晰接口边界。"),
            ],
        },
    ]
}

#[derive(Debug, Clone)]
pub struct DuplicateBankPair {
    pub keep_id: String,
    pub keep_shortcut: String,
    pub drop_id: String,
    pub drop_shortcut: String,
    pub similarity_pct: u32,
}

fn char_bigrams(s: &str) -> HashSet<(char, char)> {
    let chars: Vec<char> = s
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, ',' | '.' | '，' | '。' | '；' | ':' | '：' | '`' | '*'))
        .collect();
    let mut set = HashSet::new();
    for w in chars.windows(2) {
        set.insert((w[0], w[1]));
    }
    set
}

/// 0-Token Jaccard 2-gram similarity detector to spot redundant or near-duplicate bank assets.
pub fn find_duplicate_bank_pairs(entries: &[BankEntry]) -> Vec<DuplicateBankPair> {
    let grams: Vec<HashSet<(char, char)>> = entries.iter().map(|e| char_bigrams(&e.content)).collect();
    let mut out = Vec::new();
    for i in 0..entries.len() {
        if grams[i].len() < 8 {
            continue;
        }
        for j in (i + 1)..entries.len() {
            if grams[j].len() < 8 {
                continue;
            }
            let inter = grams[i].intersection(&grams[j]).count();
            let union = grams[i].union(&grams[j]).count().max(1);
            let sim = (inter as f64 / union as f64) * 100.0;
            if sim >= 58.0 {
                // Keep the higher-use / pinned entry as primary
                let (keep, drop) = if (entries[i].pinned, entries[i].use_count)
                    >= (entries[j].pinned, entries[j].use_count)
                {
                    (&entries[i], &entries[j])
                } else {
                    (&entries[j], &entries[i])
                };
                out.push(DuplicateBankPair {
                    keep_id: keep.id.clone(),
                    keep_shortcut: keep.shortcut.clone(),
                    drop_id: drop.id.clone(),
                    drop_shortcut: drop.shortcut.clone(),
                    similarity_pct: sim.round() as u32,
                });
            }
        }
    }
    out.sort_by(|a, b| b.similarity_pct.cmp(&a.similarity_pct));
    out
}

/// Composes multiple selected Context Bank entries into a single clean, structured context bundle.
pub fn compose_context_bundle(entries: &[BankEntry], selected_ids: &[String]) -> (String, usize) {
    let mut blocks = Vec::new();
    for id in selected_ids {
        if let Some(e) = entries.iter().find(|x| &x.id == id) {
            blocks.push(format!("[上下文资产 #{} · {}]\n{}", e.shortcut, e.title, e.content.trim()));
        }
    }
    let joined = blocks.join("\n\n");
    let est_tokens = (joined.chars().count() / 2).max(if joined.is_empty() { 0 } else { 1 });
    (joined, est_tokens)
}
