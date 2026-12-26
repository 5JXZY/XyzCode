//! 100% Pure Rust Git Engine:
//! - Hidden Git Ref Checkpoints (`refs/focusdeck/checkpoints/<taskId>/t<turn>`) — never dirties `git log`!
//! - Lossless Checkpoint Restore
//! - Parallel Git Worktree Isolation + Auto-Merge on Approve
//! - Workspace File Tree + Line-Level Diff Reader (supports Orca-style Line Annotations!)

use crate::types::{GitCheckpoint, WorktreeInfo};
use chrono::Utc;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use uuid::Uuid;

fn run_git(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("无法启动 git: {}", e))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn is_git_repo(cwd: &Path) -> bool {
    run_git(cwd, &["rev-parse", "--is-inside-work-tree"])
        .map(|s| s.trim() == "true")
        .unwrap_or(false)
}

/// Captures a Hidden Git Ref snapshot using a temporary GIT_INDEX_FILE so the user's real
/// staging area & active branch commits are 100% untouched.
pub fn create_hidden_checkpoint(
    cwd: &Path,
    task_id: &str,
    turn: u32,
    summary: &str,
) -> Option<GitCheckpoint> {
    if !is_git_repo(cwd) {
        return None;
    }
    let status = run_git(cwd, &["status", "--porcelain=v1"]).ok()?;
    let changed_files = status.lines().filter(|l| !l.trim().is_empty()).count();
    let head = run_git(cwd, &["rev-parse", "--verify", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string());
    let git_dir_raw = run_git(cwd, &["rev-parse", "--git-dir"]).ok()?;
    let git_dir = cwd.join(git_dir_raw.trim());
    let tmp_index = git_dir.join(format!("focusdeck-idx-{}", &Uuid::new_v4().to_string()[..8]));

    let run_with_idx = |args: &[&str]| -> Result<String, String> {
        let out = Command::new("git")
            .args(args)
            .current_dir(cwd)
            .env("GIT_INDEX_FILE", &tmp_index)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).to_string())
        }
    };

    let result = (|| -> Option<GitCheckpoint> {
        if let Some(ref h) = head {
            let _ = run_with_idx(&["read-tree", h]);
        }
        run_with_idx(&["add", "-A"]).ok()?;
        let tree_hash = run_with_idx(&["write-tree"]).ok()?.trim().to_string();

        let msg = format!(
            "focusdeck checkpoint {} t{}: {}",
            task_id,
            turn,
            summary.chars().take(100).collect::<String>()
        );
        let mut commit_args = vec!["commit-tree", &tree_hash, "-m", &msg];
        if let Some(ref h) = head {
            commit_args.push("-p");
            commit_args.push(h);
        }
        let commit_hash = run_git(cwd, &commit_args).ok()?.trim().to_string();

        let safe_task: String = task_id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let ref_name = format!("refs/focusdeck/checkpoints/{}/t{}", safe_task, turn);
        run_git(cwd, &["update-ref", &ref_name, &commit_hash]).ok()?;

        Some(GitCheckpoint {
            id: format!("ckpt_{}", &Uuid::new_v4().to_string()[..8]),
            task_id: task_id.to_string(),
            turn,
            repo_cwd: cwd.to_string_lossy().to_string(),
            ref_name,
            commit_hash,
            summary: summary.chars().take(140).collect(),
            changed_files,
            created_at: Utc::now().to_rfc3339(),
        })
    })();

    let _ = fs::remove_file(&tmp_index);
    result
}

pub fn restore_hidden_checkpoint(ckpt: &GitCheckpoint) -> Result<String, String> {
    let cwd = Path::new(&ckpt.repo_cwd);
    if !is_git_repo(cwd) {
        return Err("目标目录不是 Git 仓库".into());
    }
    run_git(cwd, &["rev-parse", "--verify", &ckpt.commit_hash])
        .map_err(|_| format!("隐式快照引用已失效: {}", ckpt.ref_name))?;
    run_git(cwd, &["checkout", &ckpt.commit_hash, "--", "."])?;
    Ok(format!(
        "已无痕恢复至快照 t{} ({})，分支 commit 历史完全未被污染。",
        ckpt.turn,
        &ckpt.commit_hash[..ckpt.commit_hash.len().min(7)]
    ))
}

pub fn create_isolated_worktree(repo_cwd: &Path, task_id: &str) -> Option<WorktreeInfo> {
    if !is_git_repo(repo_cwd) {
        return None;
    }
    let safe_id: String = task_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let branch = format!("focusdeck/{}", safe_id);
    let wt_root = repo_cwd.join(".focusdeck-worktrees");
    let _ = fs::create_dir_all(&wt_root);
    let wt_path = wt_root.join(&safe_id);
    let wt_str = wt_path.to_string_lossy().to_string();

    if run_git(repo_cwd, &["worktree", "add", "-b", &branch, &wt_str, "HEAD"]).is_ok() {
        Some(WorktreeInfo {
            repo_cwd: repo_cwd.to_string_lossy().to_string(),
            worktree_path: wt_str,
            branch,
            merged: false,
        })
    } else {
        None
    }
}

pub fn merge_and_cleanup_worktree(wt: &WorktreeInfo, commit_msg: &str) -> Result<String, String> {
    let wt_path = Path::new(&wt.worktree_path);
    let repo = Path::new(&wt.repo_cwd);
    let _ = run_git(wt_path, &["add", "-A"]);
    let _ = run_git(wt_path, &["commit", "-m", commit_msg]);
    run_git(repo, &["merge", "--no-ff", &wt.branch, "-m", commit_msg])?;
    let _ = run_git(repo, &["worktree", "remove", "--force", &wt.worktree_path]);
    let _ = run_git(repo, &["branch", "-d", &wt.branch]);
    Ok(format!("已自动合并隔离分支 {} 并清理 Worktree", wt.branch))
}

#[derive(Debug, Clone)]
pub struct WorkspaceEntry {
    pub name: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub git_status: Option<String>,
}

pub fn list_workspace_entries(cwd: &Path, rel_dir: &str) -> Vec<WorkspaceEntry> {
    let target = if rel_dir.is_empty() {
        cwd.to_path_buf()
    } else {
        cwd.join(rel_dir)
    };
    let mut git_map: HashMap<String, String> = HashMap::new();
    if let Ok(st) = run_git(cwd, &["status", "--porcelain=v1"]) {
        for line in st.lines() {
            if line.len() >= 4 {
                let code = line[..2].trim().to_string();
                let p = line[3..].trim().trim_matches('"').replace('\\', "/");
                git_map.insert(p, code);
            }
        }
    }

    let ignored = [".git", "target", "node_modules", "dist", ".focusdeck-worktrees"];
    let Ok(rd) = fs::read_dir(&target) else { return vec![] };
    let mut entries = Vec::new();
    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        if ignored.contains(&name.as_str()) {
            continue;
        }
        let full = item.path();
        let rel = full
            .strip_prefix(cwd)
            .unwrap_or(&full)
            .to_string_lossy()
            .replace('\\', "/");
        let is_dir = full.is_dir();
        let git_status = git_map.get(&rel).cloned();
        entries.push(WorkspaceEntry {
            name,
            rel_path: rel,
            is_dir,
            git_status,
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    entries
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub kind: char, // '+' | '-' | '@' | ' '
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct FileDiff {
    pub path: String,
    pub status: String,
    pub additions: usize,
    pub deletions: usize,
    pub lines: Vec<DiffLine>,
}

pub fn get_workspace_diff(cwd: &Path) -> (bool, String, Vec<FileDiff>) {
    if !is_git_repo(cwd) {
        return (false, String::new(), vec![]);
    }
    let branch = run_git(cwd, &["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_else(|_| "HEAD".into())
        .trim()
        .to_string();
    let status = run_git(cwd, &["status", "--porcelain=v1"]).unwrap_or_default();
    let mut files = Vec::new();

    for line in status.lines().filter(|l| l.len() >= 4).take(50) {
        let code = line[..2].trim().to_string();
        let file_path = line[3..].trim().trim_matches('"').replace('\\', "/");
        let mut diff_lines = Vec::new();
        let mut adds = 0usize;
        let mut dels = 0usize;

        if code == "??" {
            let full: PathBuf = cwd.join(&file_path);
            if let Ok(content) = fs::read_to_string(&full) {
                for l in content.lines().take(120) {
                    adds += 1;
                    diff_lines.push(DiffLine {
                        kind: '+',
                        text: format!("+{}", l),
                    });
                }
            }
        } else {
            let patch = run_git(cwd, &["diff", "HEAD", "--", &file_path])
                .or_else(|_| run_git(cwd, &["diff", "--", &file_path]))
                .unwrap_or_default();
            for pl in patch.lines().take(180) {
                let kind = if pl.starts_with('+') && !pl.starts_with("+++") {
                    adds += 1;
                    '+'
                } else if pl.starts_with('-') && !pl.starts_with("---") {
                    dels += 1;
                    '-'
                } else if pl.starts_with("@@") {
                    '@'
                } else {
                    ' '
                };
                diff_lines.push(DiffLine {
                    kind,
                    text: pl.to_string(),
                });
            }
        }

        files.push(FileDiff {
            path: file_path,
            status: code,
            additions: adds,
            deletions: dels,
            lines: diff_lines,
        });
    }

    (true, branch, files)
}

pub fn revert_single_file(cwd: &Path, rel_path: &str) -> Result<String, String> {
    run_git(cwd, &["checkout", "--", rel_path])?;
    Ok(format!("已撤销 {} 的未提交改动", rel_path))
}
