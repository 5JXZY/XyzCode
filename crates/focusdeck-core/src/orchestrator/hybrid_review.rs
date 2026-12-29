//! XyzCode v3.2 Hybrid Precision Review Orchestrator Facade:
//! Connects Deterministic Affinity Grouping, L0 Static Prescan, Universal Protected-Subject Veto,
//! Behavior Impact Briefs, 4-Quadrant Rework Compare, v3.1 Epistemic Memory Suppression & Pet QA Alerts.

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, GeneAxis};
use crate::epistemic_memory::MemoryFactType;
use crate::git::get_workspace_diff;
use crate::hybrid_review::{
    compare_review_sessions, execute_deterministic_hybrid_review, finding_identity_key,
    format_human_tokens, is_unconditional_secret_path, ReviewCompareResult, ReviewFinding,
    ReviewSessionSnapshot,
};
use anyhow::Result;
use std::collections::HashSet;

impl FocusOrchestrator {
    /// Reads all human-marked false-positive suppression keys persisted in the active Epistemic Bank!
    pub fn suppressed_review_keys(&self) -> HashSet<String> {
        let bank_id = self.active_memory_bank_id();
        self.store
            .list_memory_units(&bank_id, 300)
            .into_iter()
            .filter(|u| u.tags.iter().any(|t| t == "review:suppress"))
            .map(|u| u.context)
            .filter(|k| !k.is_empty())
            .collect()
    }

    /// Pure read-only preview of review cost, affinity groups & L0 prescan (does NOT persist a duplicate snapshot!).
    pub fn estimate_hybrid_workspace_review(&self) -> ReviewSessionSnapshot {
        let cwd = self.workspace_dir();
        let (_, _, diffs) = get_workspace_diff(&cwd);
        let prof = self.resolved_profession();
        let suppressed = self.suppressed_review_keys();
        execute_deterministic_hybrid_review(&cwd, &prof.id, prof.domain, &diffs, &suppressed)
    }

    /// Runs a full 0-Token deterministic Hybrid Precision Review pass over current workspace diffs,
    /// persists the immutable snapshot (prevents `#2500` regrouping drift), and triggers Pet QA alerts!
    pub fn run_hybrid_workspace_review(&self) -> ReviewSessionSnapshot {
        let snap = self.estimate_hybrid_workspace_review();
        let _ = self.store.save_review_session(&snap);

        let blocking = snap
            .findings
            .iter()
            .filter(|f| f.severity == crate::hybrid_review::FindingSeverity::Blocking)
            .count();
        if blocking > 0 {
            self.record_companion_merit(
                CompanionAction::Guarding,
                16,
                GeneAxis::Guard,
                Some(&format!(
                    "质检拦截 {} 条受保护阻断缺陷（预估审阅仅需 ~{} tok）！",
                    blocking,
                    format_human_tokens(snap.estimate.total_tokens)
                )),
            );
        } else if !snap.groups.is_empty() {
            self.record_companion_merit(
                CompanionAction::Celebrating,
                10,
                GeneAxis::Guard,
                Some(&format!(
                    "混合审阅通过：{} 个亲和分组 0 阻断缺陷！",
                    snap.groups.len()
                )),
            );
        }
        snap
    }

    /// Returns the most recent persisted review session for the current workspace.
    pub fn latest_review_session(&self) -> Option<ReviewSessionSnapshot> {
        let ws = self.workspace_dir().to_string_lossy().to_string();
        self.store.list_review_sessions(Some(&ws), 1).into_iter().next()
    }

    /// Compares the latest two review runs into 4 disjoint quadrants (`New / Persisting / Resolved / NotReviewed`).
    pub fn compare_latest_two_reviews(&self) -> Option<ReviewCompareResult> {
        let ws = self.workspace_dir().to_string_lossy().to_string();
        let list = self.store.list_review_sessions(Some(&ws), 2);
        if list.len() < 2 {
            return None;
        }
        let after = &list[0];
        let before = &list[1];
        let after_reviewed: HashSet<String> = after.reviewed_paths.iter().cloned().collect();
        let cmp = compare_review_sessions(
            &before.findings,
            &after.findings,
            Some(&after_reviewed),
            &after.renamed_paths,
        );
        if !cmp.resolved.is_empty() && cmp.new.is_empty() && cmp.persisting.is_empty() {
            self.record_companion_merit(
                CompanionAction::Celebrating,
                22,
                GeneAxis::Coding,
                Some(&format!("返工四象限清零！已修复 {} 条缺陷且 0 新增！", cmp.resolved.len())),
            );
        }
        Some(cmp)
    }

    /// Teaches the v3.1 Epistemic Memory Brain to permanently suppress a noisy/false-positive finding!
    pub fn suppress_review_finding_in_memory(&self, finding: &ReviewFinding) -> Result<()> {
        let key = finding_identity_key(finding, &finding.path);
        let note = format!(
            "人工标记误报降噪（{}:{} [{}]）：{}",
            finding.path, finding.line, finding.category, finding.title
        );
        let _ = self.epistemic_retain(
            None,
            MemoryFactType::Constraint,
            &note,
            &key,
            vec!["scope:main".into(), "review:suppress".into()],
            None,
            None,
            None,
        )?;
        Ok(())
    }

    /// Generates a surgical 1-click fix prompt for a specific review finding (审→修→验闭环!).
    pub fn build_fix_prompt_for_finding(&self, finding: &ReviewFinding) -> String {
        let sug_part = finding
            .suggestion_code
            .as_deref()
            .map(|s| format!("\n建议补丁参考：\n```\n{}\n```", s))
            .unwrap_or_default();
        format!(
            "[混合审阅台 · 一键精准修复]\n\
             目标位置：`{}:{}`（类别：`{}` · 严重度：{}）\n\
             问题描述：{} — {}\n\
             原代码片段：`{}`{}\n\
             请做最小精准修复并运行相关测试验证 0 回归，不要改动无关逻辑。",
            finding.path,
            finding.line,
            finding.category,
            finding.severity.zh_label(),
            finding.title,
            finding.content,
            finding.existing_code,
            sug_part
        )
    }

    /// Generates a zero-extra-key Delegate Mode review handoff bundle for external host agents!
    pub fn build_delegate_review_bundle(&self) -> String {
        let snap = self.estimate_hybrid_workspace_review();
        let meta = self.ensure_active_memory_bank();
        let mut out = format!(
            "# XyzCode v{} 委托审阅流水线（Delegate Mode · 0 额外 Key）\n\
             - 工作区：`{}`\n\
             - 规则指纹：`{}`\n\
             - 预估底线：{} 文件 · {} 亲和分组 · 约 {} 输入 + {} 输出 ≈ {} tokens\n\
             - 机密路径硬拦截已排除：{} 个文件\n\
             - 认识论人格：{}\n\n## 亲和审查分组（严禁漏审）\n",
            env!("CARGO_PKG_VERSION"),
            snap.workspace,
            snap.rule_config_sha256,
            snap.estimate.files,
            snap.groups.len(),
            format_human_tokens(snap.estimate.input_tokens),
            format_human_tokens(snap.estimate.output_tokens),
            format_human_tokens(snap.estimate.total_tokens),
            snap.skipped_secrets.len(),
            meta.disposition.prompt_hint(),
        );
        for g in &snap.groups {
            out.push_str(&format!(
                "- **{}** ({} · ~{} tok): `{}`\n",
                g.group_id,
                g.rationale,
                format_human_tokens(g.est_tokens),
                g.files.join("`, `")
            ));
        }
        out.push_str(&format!("\n## 行为影响简报\n{}\n", snap.brief.summary_line));
        if !snap.findings.is_empty() {
            out.push_str("\n## L0 确定性预筛已命中（受保护一票否决）\n");
            for f in &snap.findings {
                out.push_str(&format!(
                    "- **[{}]** `{}:{}` {} — {}\n",
                    f.severity.zh_label(),
                    f.path,
                    f.line,
                    f.title,
                    f.content
                ));
            }
        }
        out
    }

    /// Scans a directory's non-secret files (Whole-File Audit analogous to `ocr scan`).
    pub fn scan_directory_secret_audit(&self, rel_dir: &str) -> (usize, Vec<String>) {
        let ws = self.workspace_dir();
        let base = if rel_dir.trim().is_empty() || rel_dir.trim() == "." {
            ws.clone()
        } else {
            match crate::tools::confine_path(&ws, rel_dir) {
                Ok((confined, _)) => confined,
                Err(_) => return (0, Vec::new()),
            }
        };
        let canon_root = std::fs::canonicalize(&ws).unwrap_or(ws);
        let mut scanned = 0usize;
        let mut secrets_blocked = Vec::new();
        fn walk(root: &std::path::Path, dir: &std::path::Path, depth: usize, scanned: &mut usize, secrets: &mut Vec<String>) {
            if depth > 4 || *scanned >= 400 {
                return;
            }
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if matches!(name.as_str(), ".git" | "target" | "node_modules" | "dist" | ".xyzcode" | ".focusdeck-worktrees") {
                    continue;
                }
                let p = e.path();
                if p.is_dir() {
                    walk(root, &p, depth + 1, scanned, secrets);
                } else {
                    let canon_p = std::fs::canonicalize(&p).unwrap_or(p);
                    if let Ok(rel) = canon_p.strip_prefix(root) {
                        let rel_s = rel.to_string_lossy().replace('\\', "/");
                        if is_unconditional_secret_path(&rel_s) {
                            secrets.push(rel_s);
                        } else {
                            *scanned += 1;
                        }
                    }
                }
            }
        }
        let canon_base = std::fs::canonicalize(&base).unwrap_or(base);
        if !canon_base.starts_with(&canon_root) {
            return (0, Vec::new());
        }
        walk(&canon_root, &canon_base, 0, &mut scanned, &mut secrets_blocked);
        (scanned, secrets_blocked)
    }
}
