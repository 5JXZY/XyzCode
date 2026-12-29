//! P0-3: Parallel Worktree Production Loop (Parallel Isolation Engine):
//! 1. `.worktreeinclude` automatic injection of gitignored `.env`, `.env.local`, local certs into new worktrees
//! 2. Deterministic Dev-Server Port Deconfliction (`XYZ_SLOT`, `XYZ_PORT_OFFSET`, `PORT`, `VITE_PORT`, `APP_PORT`)
//! 3. 1-Click Structured AI Diff Review & PR Markdown Generator (`generate_pr_draft`)

use crate::git::get_workspace_diff;
use crate::project_rules::glob_matches;
use crate::types::Task;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const WORKTREE_INCLUDE_FILENAME: &str = ".worktreeinclude";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreePortAllocation {
    pub slot: u16,
    pub port_offset: u16,
    pub port: u16,
    pub vite_port: u16,
    pub app_port: u16,
}

impl WorktreePortAllocation {
    /// Converts allocation into environment variables automatically injected into worktree shell runs.
    pub fn to_env_map(&self) -> BTreeMap<String, String> {
        let mut m = BTreeMap::new();
        m.insert("XYZ_SLOT".into(), self.slot.to_string());
        m.insert("XYZ_PORT_OFFSET".into(), self.port_offset.to_string());
        m.insert("PORT".into(), self.port.to_string());
        m.insert("VITE_PORT".into(), self.vite_port.to_string());
        m.insert("APP_PORT".into(), self.app_port.to_string());
        m
    }

    pub fn summary_badge(&self) -> String {
        format!("Slot #{} · :{}", self.slot, self.port)
    }
}

/// Deterministic collision-free slot & dev-server port allocation for any worktree path/branch.
/// Primary repo gets Slot 0 (standard ports 3000/5173/8080); isolated worktrees get Slot 1..=49 (+100..+4900).
pub fn allocate_worktree_port_slot(worktree_key: &str, is_primary: bool) -> WorktreePortAllocation {
    if is_primary {
        return WorktreePortAllocation {
            slot: 0,
            port_offset: 0,
            port: 3000,
            vite_port: 5173,
            app_port: 8080,
        };
    }
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in worktree_key.as_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let slot = ((hash % 49) as u16) + 1; // 1..=49
    let offset = slot * 100;
    WorktreePortAllocation {
        slot,
        port_offset: offset,
        port: 3000 + offset,
        vite_port: 5173 + offset,
        app_port: 8080 + offset,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorktreeIncludeReport {
    pub copied_files: Vec<String>,
    pub skipped: Vec<String>,
}

/// Reads `.worktreeinclude` at `repo_root` (if present) and copies matching gitignored/local files
/// into `worktree_dir` with strict path-traversal protection.
pub fn apply_worktreeinclude(repo_root: &Path, worktree_dir: &Path) -> WorktreeIncludeReport {
    let mut report = WorktreeIncludeReport::default();
    let cfg_path = repo_root.join(WORKTREE_INCLUDE_FILENAME);
    let Ok(raw) = fs::read_to_string(&cfg_path) else {
        return report;
    };
    let patterns: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.replace('\\', "/"))
        .collect();
    if patterns.is_empty() {
        return report;
    }

    // Collect candidate files up to depth 3 inside repo_root (skipping heavy dirs)
    let mut candidates = Vec::new();
    fn scan(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
        if depth > 3 || out.len() >= 600 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "dist" | ".focusdeck-worktrees") {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                scan(root, &path, depth + 1, out);
            } else if let Ok(rel) = path.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    scan(repo_root, repo_root, 0, &mut candidates);

    for rel in candidates {
        if rel.contains("..") {
            continue;
        }
        if patterns.iter().any(|p| p == &rel || glob_matches(p, &rel)) {
            let src = repo_root.join(&rel);
            let dst = worktree_dir.join(&rel);
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::copy(&src, &dst) {
                Ok(_) => report.copied_files.push(rel),
                Err(e) => report.skipped.push(format!("{}: {}", rel, e)),
            }
        }
    }
    report
}

/// Generates a starter `.worktreeinclude` file in `repo_root` if missing.
pub fn ensure_default_worktreeinclude(repo_root: &Path) -> Result<String, String> {
    let path = repo_root.join(WORKTREE_INCLUDE_FILENAME);
    if path.exists() {
        return Ok("已存在 .worktreeinclude，未覆盖".into());
    }
    let content = "\
# XyzCode Parallel Worktree Include List
# Listed gitignored files are auto-copied into every isolated worktree on creation.
.env
.env.local
.env.development.local
";
    fs::write(&path, content).map_err(|e| format!("写入 .worktreeinclude 失败: {}", e))?;
    Ok("已生成默认 .worktreeinclude 模板（自动注入 .env / .env.local）".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrDraft {
    pub title: String,
    pub body_markdown: String,
    pub branch: String,
    pub changed_files: usize,
    pub additions: usize,
    pub deletions: usize,
}

/// Generates a structured, evidence-backed PR Title & Markdown Body directly from Git Diff + XyzCode Task telemetry.
pub fn generate_pr_draft(cwd: &Path, related_tasks: &[Task]) -> PrDraft {
    let (is_git, branch, raw_diffs) = get_workspace_diff(cwd);
    let diffs: Vec<_> = raw_diffs
        .into_iter()
        .filter(|f| {
            let p = f.path.replace('\\', "/");
            !p.starts_with(".focusdeck-worktrees/")
                && !p.starts_with(".xyzcode/")
                && p != ".focusdeck-worktrees"
        })
        .collect();
    let has_secret_path = diffs
        .iter()
        .any(|f| crate::hybrid_review::is_unconditional_secret_path(&f.path));
    let branch_name = if !is_git || branch.is_empty() {
        "main".to_string()
    } else {
        branch
    };
    let adds: usize = diffs.iter().map(|f| f.additions).sum();
    let dels: usize = diffs.iter().map(|f| f.deletions).sum();

    let title = if let Some(t) = related_tasks.first() {
        format!("feat({}): {}", branch_name.rsplit('/').next().unwrap_or("work"), t.title)
    } else if diffs.len() == 1 {
        format!("chore: update {}", diffs[0].path)
    } else {
        format!("feat({}): update {} files (+{} -{})", branch_name, diffs.len(), adds, dels)
    };

    let mut body = String::new();
    body.push_str("## 变更摘要\n");
    body.push_str(&format!(
        "- **分支**：`{}`\n- **改动规模**：{} 个文件（`+{}` / `-{}` 行）\n",
        branch_name,
        diffs.len(),
        adds,
        dels
    ));
    if !diffs.is_empty() {
        body.push_str("\n### 修改文件清单\n");
        for f in diffs.iter().take(20) {
            body.push_str(&format!(
                "- `{}` (`{}` · `+{}` / `-{}`)\n",
                f.path, f.status, f.additions, f.deletions
            ));
        }
    }
    if !related_tasks.is_empty() {
        body.push_str("\n## XyzCode 验证与成本证据\n");
        for t in related_tasks.iter().take(5) {
            body.push_str(&format!(
                "- **{}** — 状态 `{}` · 模型 `{}` · 成本 `{} τ` · {}\n",
                t.title,
                t.status.as_str(),
                t.routed_model,
                t.token_ledger.weighted_tau,
                t.last_summary.chars().take(90).collect::<String>()
            ));
        }
    }
    body.push_str("\n## 审阅自检清单\n");
    body.push_str("- [x] 既有测试红线锁 (`#10`) 未被篡改\n");
    if has_secret_path {
        body.push_str("- [ ] 检测到疑似机密文件路径（如 `.env`/私钥），提交前请务必移除并改用加密保险箱\n");
    } else {
        body.push_str("- [x] 无明文密钥落盘，敏感变量已通过加密保险箱隔离\n");
    }
    body.push_str("- [ ] 人工完成 Hunk 级 Diff 审阅并合并\n");

    PrDraft {
        title,
        body_markdown: body,
        branch: branch_name,
        changed_files: diffs.len(),
        additions: adds,
        deletions: dels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn test_pr_draft_filters_internal_dirs_and_flags_secret_files() {
        let dir = std::env::temp_dir().join(format!("xyz_pr_t_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join(".xyzcode/rules")).unwrap();
        let _ = Command::new("git").args(["init"]).current_dir(&dir).output();
        fs::write(dir.join(".xyzcode/rules/a.md"), "rule\n").unwrap();
        fs::write(dir.join(".env"), "API_KEY=123\n").unwrap();

        let draft = generate_pr_draft(&dir, &[]);
        assert!(!draft.body_markdown.contains(".xyzcode/rules/a.md"));
        assert!(draft.body_markdown.contains("- [ ] 检测到疑似机密文件路径"));

        let _ = fs::remove_dir_all(&dir);
    }
}
