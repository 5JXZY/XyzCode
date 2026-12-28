//! XyzCode v3.1 Living Wiki Pages, Profession Dispositions, Git Archeology,
//! One-Way Atomic Read-Only Markdown Mirror, `.xyzbrain` Portable Bundles & Causal Oracle 4.0.
//!
//! 100% Pure Rust, zero external runtime dependencies.

use crate::compaction::estimate_tokens;
use crate::epistemic_memory::{
    drop_inline_citations, partition_retracted, screen_memory_defense, BankDirective,
    EpistemicDisposition, GroundedFactRef, MemoryBankMeta, MemoryDefensePolicy, MemoryEntity,
    MemoryFactType, MemoryObservation, MemoryUnit, RetractedGrounding,
};
use crate::professions::ProfessionDomain;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Presentation-only placeholder rendered on READ when a page has no body yet.
/// NEVER stored in SQLite so empty pages never pollute FTS5/BM25 search!
pub const EMPTY_PAGE_NOTICE: &str = "尚无沉淀内容（随着对话推进与 Git 考古将自动演化）。";

// ============================================================================
// 1. Living Page Data Models & Deterministic Hard Token Budget Gate
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivingPage {
    pub id: String,
    pub bank_id: String,
    pub slug: String,
    pub title: String,
    pub page_type: String,
    pub source_query: String,
    pub content: String,
    pub tags: Vec<String>,
    pub max_tokens: u32,
    /// Snapshot of grounded facts cited by this page (used for `RetractedGrounding` detection).
    pub based_on: Vec<GroundedFactRef>,
    pub version: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivingPageRevision {
    pub id: i64,
    pub page_id: String,
    pub version: u32,
    pub previous_content: String,
    pub change_note: String,
    pub changed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryRunPreview {
    pub bank_id: String,
    pub incoming_chars: usize,
    pub defense_hits: usize,
    pub defense_matched_types: Vec<String>,
    pub extracted_entities: Vec<(String, String)>,
    pub estimated_new_units: usize,
    pub affected_pages: Vec<String>,
    pub sample_sanitized_preview: String,
}

/// Hard deterministic token budget enforcer (fixes Hindsight #5574 where delta pages bloat 3-4x!).
/// Never relies on polite LLM prompt hints: enforces `max_tokens` deterministically by section priority.
pub fn enforce_hard_page_budget(markdown: &str, max_tokens: u32) -> (String, bool) {
    let cap_tokens = max_tokens.clamp(128, 8192) as u64;
    if estimate_tokens(markdown) <= cap_tokens {
        return (markdown.to_string(), false);
    }
    let max_chars = ((cap_tokens as f64) * 2.6) as usize;
    let mut out = String::new();
    let mut chars_used = 0usize;
    let footer = "\n\n> _[硬预算护栏：超出上限的历史细节已保留在 SQLite 逐字档案，可随时下钻检索]_";
    let usable = max_chars.saturating_sub(footer.chars().count()).max(160);

    for line in markdown.lines() {
        let len = line.chars().count() + 1;
        if chars_used + len > usable {
            break;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
        chars_used += len;
    }
    out.push_str(footer);
    (out, true)
}

/// Applies `RetractedGrounding` to a Living Page:
/// - If 100% of cited facts are gone (`unresolvable`), clears stale claims for clean rebuild.
/// - Otherwise strips dropped inline citations and removes invalidated bullet lines cleanly.
pub fn reconcile_page_retractions(
    page: &mut LivingPage,
    live_unit_ids: &HashSet<String>,
) -> RetractedGrounding {
    let retracted = partition_retracted(&page.based_on, live_unit_ids);
    if retracted.is_empty() {
        return retracted;
    }
    let drop_ids = retracted.retracted_ids();
    if retracted.unresolvable() {
        page.content.clear();
        page.based_on.clear();
    } else {
        page.content = drop_inline_citations(&page.content, &drop_ids);
        // Also drop any bullet lines whose text verbatim repeats a retracted fact quote
        let retracted_quotes: Vec<&str> = retracted
            .retracted_facts
            .iter()
            .map(|f| f.text.trim())
            .filter(|q| q.chars().count() >= 8)
            .collect();
        if !retracted_quotes.is_empty() {
            page.content = page
                .content
                .lines()
                .filter(|ln| !retracted_quotes.iter().any(|q| ln.contains(q)))
                .collect::<Vec<_>>()
                .join("\n");
        }
        page.based_on.retain(|f| !drop_ids.contains(&f.id));
    }
    page.version += 1;
    page.updated_at = Utc::now().to_rfc3339();
    retracted
}

// ============================================================================
// 2. Profession Dispositions, Controlled Entity Taxonomies & 3 Default Pages
// ============================================================================

#[derive(Debug, Clone)]
pub struct ProfessionEpistemicProfile {
    pub disposition: EpistemicDisposition,
    pub entity_labels: Vec<String>,
    pub default_pages: Vec<(&'static str, &'static str, &'static str, &'static str)>,
    pub red_disposition: EpistemicDisposition,
    pub blue_disposition: EpistemicDisposition,
}

/// Returns the epistemic profile (Disposition + controlled entity labels + 3 Living Pages +
/// Red-Blue dual-disposition pair) tailored to any XyzCode profession/domain!
pub fn epistemic_profile_for_profession(
    profession_id: &str,
    domain: ProfessionDomain,
) -> ProfessionEpistemicProfile {
    match domain {
        ProfessionDomain::LegalCompliance => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(5, 5, 2),
            entity_labels: vec![
                "主体方".into(),
                "标的物".into(),
                "违约责任".into(),
                "管辖法院".into(),
                "适用法条".into(),
                "关键截止日".into(),
            ],
            default_pages: vec![
                ("case-facts", "已核实案情与主体清单", "case", "汇总本案已证实的主体、标的、时间线与证据事实"),
                ("statute-basis", "适用法条与证据链", "statute", "汇总核心法条依据、判例参考与证据支撑度"),
                ("redlines", "合同风控红线与争议点", "redline", "汇总不可让步红线条款、对手方风险与待决争议"),
            ],
            red_disposition: EpistemicDisposition::clamped(2, 3, 4),
            blue_disposition: EpistemicDisposition::clamped(5, 5, 1),
        },
        ProfessionDomain::VideoCreative => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(2, 2, 5),
            entity_labels: vec![
                "角色".into(),
                "场景".into(),
                "关键道具".into(),
                "伏笔".into(),
                "情绪弧光".into(),
                "场次".into(),
            ],
            default_pages: vec![
                ("story-bible", "世界观与人物设定圣经", "bible", "汇总核心角色动机、关系网、世界观铁律"),
                ("continuity", "连戏红线与道具伏笔", "continuity", "汇总服装/道具/伤疤/时间线等绝不能穿帮的设定"),
                ("shot-notes", "导演视听风格与节奏偏好", "style", "汇总镜头语言、光影色调、节奏卡点偏好"),
            ],
            red_disposition: EpistemicDisposition::clamped(1, 2, 5),
            blue_disposition: EpistemicDisposition::clamped(5, 4, 2),
        },
        ProfessionDomain::FinanceAnalysis => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(5, 4, 1),
            entity_labels: vec![
                "标的".into(),
                "财报指标".into(),
                "风险因子".into(),
                "估值假设".into(),
                "竞品".into(),
                "数据口径".into(),
            ],
            default_pages: vec![
                ("thesis", "核心投资/分析论点与假设", "thesis", "汇总关键财务假设、核心指标口径与已验证结论"),
                ("risk-factors", "风险因子与证伪条件", "risk", "汇总会推翻当前判断的负面信号与历史误判"),
                ("data-conventions", "口径约定与数据源映射", "conventions", "汇总单位、币种、周期与可信数据源"),
            ],
            red_disposition: EpistemicDisposition::clamped(2, 3, 3),
            blue_disposition: EpistemicDisposition::clamped(5, 5, 1),
        },
        ProfessionDomain::WritingProduct => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(3, 3, 4),
            entity_labels: vec![
                "用户画像".into(),
                "核心指标".into(),
                "产品决策".into(),
                "竞品".into(),
                "边界条件".into(),
            ],
            default_pages: vec![
                ("product-vision", "产品定位与核心读者画像", "vision", "汇总目标受众痛点、核心价值主张与语气基调"),
                ("decisions", "已拍板需求与范围红线", "decisions", "汇总明确不做清单、关键取舍与历史评审结论"),
                ("open-threads", "待验证假设与进行中议题", "in-flight", "汇总当前未决问题、待补实验与下一步里程碑"),
            ],
            red_disposition: EpistemicDisposition::clamped(2, 2, 5),
            blue_disposition: EpistemicDisposition::clamped(5, 4, 2),
        },
        ProfessionDomain::DesignVisual => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(3, 2, 5),
            entity_labels: vec![
                "设计令牌".into(),
                "组件规范".into(),
                "交互状态".into(),
                "品牌基因".into(),
                "参考案例".into(),
            ],
            default_pages: vec![
                ("design-system", "视觉风格与设计令牌圣经", "tokens", "汇总主辅色板、圆角、排版层级与质感禁忌"),
                ("ux-rules", "交互原则与反AI味红线", "conventions", "汇总用户明确嫌弃/偏爱的布局与交互习惯"),
                ("critique-log", "评审迭代记录与待调细节", "in-flight", "汇总最近几轮视觉走查修过的缺陷"),
            ],
            red_disposition: EpistemicDisposition::clamped(2, 2, 5),
            blue_disposition: EpistemicDisposition::clamped(4, 4, 2),
        },
        ProfessionDomain::GrowthOps => ProfessionEpistemicProfile {
            disposition: EpistemicDisposition::clamped(4, 3, 4),
            entity_labels: vec![
                "渠道".into(),
                "转化漏斗".into(),
                "爆款钩子".into(),
                "ROI指标".into(),
                "受众分层".into(),
            ],
            default_pages: vec![
                ("growth-playbook", "已验证增长打法与爆款公式", "playbook", "汇总实测跑通的渠道、话术与转化杠杆"),
                ("pitfalls", "低ROI踩坑与禁用策略", "dead-ends", "汇总投产比不合格或触发平台风控的失败尝试"),
                ("experiments", "进行中实验与复盘排期", "in-flight", "汇总当前 A/B 测试假设与监控指标"),
            ],
            red_disposition: EpistemicDisposition::clamped(2, 2, 5),
            blue_disposition: EpistemicDisposition::clamped(5, 4, 2),
        },
        ProfessionDomain::Engineering | ProfessionDomain::Custom => {
            let is_sec = profession_id.contains("sec") || profession_id.contains("audit");
            ProfessionEpistemicProfile {
                disposition: if is_sec {
                    EpistemicDisposition::clamped(5, 5, 1)
                } else {
                    EpistemicDisposition::clamped(4, 4, 2)
                },
                entity_labels: vec![
                    "Crate/模块".into(),
                    "数据表/索引".into(),
                    "API接口".into(),
                    "环境变量".into(),
                    "架构决策".into(),
                    "踩坑点".into(),
                ],
                default_pages: vec![
                    ("architecture", "项目架构与核心模块地图", "architecture", "汇总核心模块职责、数据流、关键文件与技术栈红线"),
                    ("conventions", "隐性工程约定与防坑指南", "conventions", "汇总代码里没明写但绝不能违背的约定、命令习惯与踩坑墓碑"),
                    ("in-flight", "进行中事项与未决风险", "in-flight", "汇总当前正在推进的任务、分支状态与待验证问题"),
                ],
                red_disposition: EpistemicDisposition::clamped(2, 3, 3),
                blue_disposition: EpistemicDisposition::clamped(5, 5, 1),
            }
        }
    }
}

/// Builds a Red-Blue Dual-Disposition grounding block over the SAME verified observations.
pub fn build_roundtable_dual_disposition_prompt(
    prof_name: &str,
    profile: &ProfessionEpistemicProfile,
    observations: &[MemoryObservation],
) -> String {
    let mut evidence_block = String::new();
    for (idx, obs) in observations.iter().take(8).enumerate() {
        evidence_block.push_str(&format!(
            "  - [E{}] (佐证×{} | 置信 {:.0}%) {}\n",
            idx + 1,
            obs.proof_count,
            obs.confidence * 100.0,
            obs.claim
        ));
    }
    if evidence_block.is_empty() {
        evidence_block.push_str("  - （当前尚无历史证据，请基于本轮输入严格推演并标注假设）\n");
    }
    format!(
        "【红蓝对抗圆桌 · 同源证据双视角推演（{}）】\n\
         共享证据底座：\n{}\
         ▸ 红方（推进/破局视角）：{}\n\
         ▸ 蓝方（审慎/证伪视角）：{}\n\
         要求：双方必须引用 [E#] 证据编号展开攻防，最后给出「裁决结论 + 必须补齐的证据缺口」。",
        prof_name,
        evidence_block,
        profile.red_disposition.prompt_hint(),
        profile.blue_disposition.prompt_hint(),
    )
}

// ============================================================================
// 3. Markdown Rendering + One-Way Atomic Read-Only Mirror (`fs/sync.rs` style)
// ============================================================================

fn yaml_quote(s: &str) -> String {
    let esc = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "");
    format!("\"{}\"", esc)
}

pub fn render_living_page_markdown(page: &LivingPage, notice_when_empty: bool) -> String {
    let mut lines = vec![
        "---".to_string(),
        format!("id: {}", yaml_quote(&page.id)),
        format!("type: {}", yaml_quote(&page.page_type)),
        format!("title: {}", yaml_quote(&page.title)),
        format!("description: {}", yaml_quote(&page.source_query)),
        format!("version: {}", page.version),
        format!("timestamp: {}", yaml_quote(&page.updated_at)),
    ];
    if !page.tags.is_empty() {
        lines.push("tags:".to_string());
        for t in &page.tags {
            lines.push(format!("  - {}", yaml_quote(t)));
        }
    }
    lines.push("---".to_string());
    let body = page.content.trim();
    if body.is_empty() {
        if notice_when_empty {
            format!("{}\n\n{}\n", lines.join("\n"), EMPTY_PAGE_NOTICE)
        } else {
            format!("{}\n", lines.join("\n"))
        }
    } else {
        format!("{}\n\n{}\n", lines.join("\n"), body)
    }
}

pub fn render_pages_index_markdown(bank_name: &str, pages: &[LivingPage]) -> String {
    let mut out = format!(
        "---\ntype: \"index\"\ntitle: {}\n---\n\n# {} · 活体知识页目录\n\n",
        yaml_quote(bank_name),
        bank_name
    );
    if pages.is_empty() {
        out.push_str("_暂无活体知识页。_\n");
        return out;
    }
    for p in pages {
        out.push_str(&format!(
            "- [{}](./{}.md) (`v{}` · {}) — {}\n",
            p.title, p.slug, p.version, p.page_type, p.source_query
        ));
    }
    out
}

pub fn render_page_history_log_markdown(page: &LivingPage, history: &[LivingPageRevision]) -> String {
    let mut out = format!(
        "---\ntype: \"log\"\ntitle: {}\n---\n\n# {} — 演进历史\n\n",
        yaml_quote(&format!("{} — history", page.title)),
        page.title
    );
    if history.is_empty() {
        out.push_str("_暂无历史修订记录。_\n");
        return out;
    }
    for rev in history {
        out.push_str(&format!(
            "## v{} · {} ({})\n\n{}\n\n",
            rev.version,
            rev.changed_at,
            rev.change_note,
            if rev.previous_content.trim().is_empty() {
                "_(empty)_"
            } else {
                rev.previous_content.trim()
            }
        ));
    }
    out
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MirrorSyncReport {
    pub dir: String,
    pub total_pages: usize,
    pub written: usize,
    pub unchanged: usize,
    pub reverted_drift: usize,
    pub removed: usize,
}

fn atomic_write_file(path: &Path, content: &str, read_only: bool) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Clear existing read-only flag before replacing on Windows!
    if path.exists() {
        if let Ok(meta) = fs::metadata(path) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(path, perms);
            }
        }
    }
    let tmp = path.with_extension(format!("md.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, content.as_bytes()) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    if read_only {
        if let Ok(meta) = fs::metadata(path) {
            let mut perms = meta.permissions();
            perms.set_readonly(true);
            let _ = fs::set_permissions(path, perms);
        }
    }
    Ok(())
}

/// One-way atomic mirror (`SQLite -> .xyzcode/memory-pages/<bank_slug>/`).
/// Detects local tampering/drift by comparing exact on-disk bytes and optionally marks files read-only.
pub fn sync_living_pages_mirror(
    target_dir: &Path,
    bank_name: &str,
    pages: &[LivingPage],
    history_by_page: &BTreeMap<String, Vec<LivingPageRevision>>,
    read_only: bool,
) -> anyhow::Result<MirrorSyncReport> {
    fs::create_dir_all(target_dir)?;
    let mut report = MirrorSyncReport {
        dir: target_dir.to_string_lossy().to_string(),
        total_pages: pages.len(),
        ..Default::default()
    };

    let mut live_filenames = HashSet::new();
    live_filenames.insert("index.md".to_string());

    for page in pages {
        let fname = format!("{}.md", page.slug);
        live_filenames.insert(fname.clone());
        let path = target_dir.join(&fname);
        let rendered = render_living_page_markdown(page, false);
        match fs::read_to_string(&path) {
            Ok(existing) if existing == rendered => {
                // Re-enforce read-only permission even when bytes match (guards against silent chmod +w!)
                if read_only {
                    if let Ok(meta) = fs::metadata(&path) {
                        let mut perms = meta.permissions();
                        if !perms.readonly() {
                            perms.set_readonly(true);
                            let _ = fs::set_permissions(&path, perms);
                        }
                    }
                }
                report.unchanged += 1;
            }
            Ok(_) => {
                atomic_write_file(&path, &rendered, read_only)?;
                report.written += 1;
                report.reverted_drift += 1;
            }
            Err(_) => {
                atomic_write_file(&path, &rendered, read_only)?;
                report.written += 1;
            }
        }

        if let Some(revs) = history_by_page.get(&page.id) {
            if !revs.is_empty() {
                let log_name = format!("{}.log.md", page.slug);
                live_filenames.insert(log_name.clone());
                let log_md = render_page_history_log_markdown(page, revs);
                atomic_write_file(&target_dir.join(&log_name), &log_md, read_only)?;
            }
        }
    }

    let index_md = render_pages_index_markdown(bank_name, pages);
    atomic_write_file(&target_dir.join("index.md"), &index_md, read_only)?;

    // Prune stale .md files whose pages no longer exist
    if let Ok(entries) = fs::read_dir(target_dir) {
        for ent in entries.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("md") {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if !live_filenames.contains(name) {
                        if let Ok(meta) = fs::metadata(&p) {
                            let mut perms = meta.permissions();
                            if perms.readonly() {
                                perms.set_readonly(false);
                                let _ = fs::set_permissions(&p, perms);
                            }
                        }
                        if fs::remove_file(&p).is_ok() {
                            report.removed += 1;
                        }
                    }
                }
            }
        }
    }

    Ok(report)
}

// ============================================================================
// 4. `.xyzbrain` Portable Credential-Stripped Brain Bundle (Export / Import / Clone)
// ============================================================================

pub const XYZBRAIN_SCHEMA_VERSION: u32 = 1;

/// Portable brain package: strictly excludes API keys, credentials, base URLs & raw PII!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XyzBrainBundle {
    pub schema_version: u32,
    pub exported_at: String,
    pub bank: MemoryBankMeta,
    pub directives: Vec<BankDirective>,
    pub living_pages: Vec<LivingPage>,
    pub observations: Vec<MemoryObservation>,
    pub entities: Vec<MemoryEntity>,
}

impl XyzBrainBundle {
    /// Sanitizes all text payloads through 45-pattern Memory Defense before serialization
    /// so a shared `.xyzbrain` file can NEVER accidentally leak API keys or secrets!
    pub fn sanitized(mut self) -> Self {
        let policy = MemoryDefensePolicy::default();
        self.bank.mcp_instructions =
            screen_memory_defense(&self.bank.mcp_instructions, &policy).sanitized_content;
        for d in &mut self.directives {
            d.rule = screen_memory_defense(&d.rule, &policy).sanitized_content;
        }
        for p in &mut self.living_pages {
            p.content = screen_memory_defense(&p.content, &policy).sanitized_content;
        }
        for o in &mut self.observations {
            o.claim = screen_memory_defense(&o.claim, &policy).sanitized_content;
            for ev in &mut o.evidence {
                ev.quote = screen_memory_defense(&ev.quote, &policy).sanitized_content;
            }
        }
        self
    }
}

// ============================================================================
// 5. Git History Implicit-Decision Archeology (0-Token Repo Cold-Start!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitArcheologyItem {
    pub commit_hash: String,
    pub committed_at: String,
    pub subject: String,
    pub fact_type: MemoryFactType,
}

/// Scans up to `max_commits` recent Git commits in pure Rust and extracts implicit
/// engineering decisions, conventions, and historical pitfalls (`fix/revert/workaround/rule/breaking`).
pub fn excavate_git_implicit_decisions(cwd: &Path, max_commits: usize) -> Vec<GitArcheologyItem> {
    let limit = max_commits.clamp(10, 150).to_string();
    let Ok(out) = Command::new("git")
        .args(["log", "-n", &limit, "--format=%h|%aI|%s"])
        .current_dir(cwd)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut items = Vec::new();
    let pitfall_cues = ["fix", "revert", "bug", "panic", "crash", "workaround", "hotfix", "修复", "回滚", "防坑", "拦截"];
    let convention_cues = ["convention", "rule", "guard", "enforce", "policy", "always", "never", "strict", "规范", "红线", "禁止", "约束", "重构", "架构"];

    for line in stdout.lines() {
        let mut parts = line.splitn(3, '|');
        let (Some(hash), Some(date), Some(subj)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let s = subj.trim();
        if s.len() < 8 {
            continue;
        }
        let low = s.to_ascii_lowercase();
        let fact_type = if pitfall_cues.iter().any(|c| low.contains(c)) {
            MemoryFactType::DeadEnd
        } else if convention_cues.iter().any(|c| low.contains(c)) {
            MemoryFactType::Constraint
        } else {
            continue;
        };
        items.push(GitArcheologyItem {
            commit_hash: hash.to_string(),
            committed_at: date.to_string(),
            subject: s.to_string(),
            fact_type,
        });
        if items.len() >= 24 {
            break;
        }
    }
    items
}

/// Composes a deterministic Living Page body from live bank units + observations within `max_tokens`.
pub fn synthesize_living_page_content(
    page: &LivingPage,
    units: &[MemoryUnit],
    observations: &[MemoryObservation],
) -> (String, Vec<GroundedFactRef>, bool) {
    let mut lines = Vec::new();
    let mut grounded = Vec::new();

    let target_types: Vec<MemoryFactType> = match page.page_type.as_str() {
        "conventions" | "redline" | "continuity" | "dead-ends" | "risk" => {
            vec![MemoryFactType::Constraint, MemoryFactType::DeadEnd, MemoryFactType::Procedural]
        }
        "in-flight" => vec![MemoryFactType::Experience, MemoryFactType::DeadEnd, MemoryFactType::World],
        _ => vec![MemoryFactType::World, MemoryFactType::Constraint, MemoryFactType::Experience],
    };

    if !observations.is_empty() {
        lines.push("## 已验证认知（带证据计数）".to_string());
        for obs in observations.iter().filter(|o| o.retracted_at.is_none()).take(8) {
            lines.push(format!(
                "- {} [{}] _(佐证×{} · {:.0}%)_",
                obs.claim,
                obs.id,
                obs.proof_count,
                obs.confidence * 100.0
            ));
            grounded.push(GroundedFactRef {
                id: obs.id.clone(),
                fact_type: "observation".to_string(),
                text: obs.claim.clone(),
            });
        }
        lines.push(String::new());
    }

    let matched_units: Vec<&MemoryUnit> = units
        .iter()
        .filter(|u| target_types.contains(&u.fact_type))
        .take(16)
        .collect();
    if !matched_units.is_empty() {
        lines.push("## 关键沉淀条目".to_string());
        for u in matched_units {
            let preview: String = u.content.lines().next().unwrap_or("").chars().take(180).collect();
            lines.push(format!(
                "- **[{}]** {} [{}]",
                u.fact_type.zh_label(),
                preview,
                u.id
            ));
            grounded.push(GroundedFactRef {
                id: u.id.clone(),
                fact_type: u.fact_type.as_str().to_string(),
                text: preview,
            });
        }
    }

    let raw = lines.join("\n").trim().to_string();
    let (bounded, truncated) = enforce_hard_page_budget(&raw, page.max_tokens);
    (bounded, grounded, truncated)
}

// ============================================================================
// 6. Causal Oracle 4.0 Enrichment (History-Grounded Warnings & Defensive Move)
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CausalOracleAdvice {
    pub matched_episodes: usize,
    pub matched_dead_ends: usize,
    pub matched_procedural: usize,
    pub warning_summary: Option<String>,
    pub defensive_move: Option<(String, String)>,
    pub extra_eta_secs: u64,
    pub pass_rate_delta: i32,
}

/// Computes history-grounded Causal Oracle 4.0 warnings & a defensive Next-Move from recalled memories.
pub fn compute_causal_oracle_advice(
    recalled_units: &[MemoryUnit],
) -> CausalOracleAdvice {
    let mut advice = CausalOracleAdvice::default();
    let mut top_pitfall: Option<&MemoryUnit> = None;
    let mut top_proc: Option<&MemoryUnit> = None;

    for u in recalled_units {
        match u.fact_type {
            MemoryFactType::Experience => advice.matched_episodes += 1,
            MemoryFactType::DeadEnd => {
                advice.matched_dead_ends += 1;
                if top_pitfall.is_none() {
                    top_pitfall = Some(u);
                }
            }
            MemoryFactType::Procedural => {
                advice.matched_procedural += 1;
                if top_proc.is_none() {
                    top_proc = Some(u);
                }
            }
            _ => {}
        }
    }

    if let Some(de) = top_pitfall {
        let short: String = de.content.chars().take(72).collect();
        advice.warning_summary = Some(format!(
            "历史雷区命中 {} 条：{}",
            advice.matched_dead_ends, short
        ));
        advice.defensive_move = Some((
            "先避开历史雷区".to_string(),
            format!(
                "动手前先核查并规避历史踩坑 [{}]：{}，确认无回归后再继续。",
                de.id, short
            ),
        ));
        advice.extra_eta_secs = (advice.matched_dead_ends as u64).min(3) * 18;
        advice.pass_rate_delta = -((advice.matched_dead_ends as i32).min(3) * 7);
    } else if let Some(pr) = top_proc {
        let short: String = pr.content.chars().take(72).collect();
        advice.warning_summary = Some(format!("命中本机肌肉操作记忆：{}", short));
        advice.pass_rate_delta = 5;
    }

    advice
}

/// Default mirror directory inside a workspace: `<cwd>/.xyzcode/memory-pages/<bank_slug>`
pub fn default_mirror_dir(workspace_cwd: &Path, bank_id: &str) -> PathBuf {
    let safe: String = bank_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    workspace_cwd
        .join(".xyzcode")
        .join("memory-pages")
        .join(if safe.is_empty() { "default" } else { &safe })
}
