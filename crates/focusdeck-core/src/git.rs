//! 100% Pure Rust Git Engine:
//! - Hidden Git Ref Checkpoints (`refs/focusdeck/checkpoints/<taskId>/t<turn>`) — never dirties `git log`!
//! - Lossless Checkpoint Restore
//! - Parallel Git Worktree Isolation + Auto-Merge on Approve
//! - Workspace File Tree + Line-Level Diff Reader (supports XyzCode Line Annotations!)

use crate::types::{CheckpointGcReport, GitCheckpoint, WorktreeInfo};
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
        let ckpt_id = format!("ckpt_{}", &Uuid::new_v4().to_string()[..8]);
        let ref_name = format!("refs/focusdeck/checkpoints/{}/t{}-{}", safe_task, turn, &ckpt_id[5..]);
        run_git(cwd, &["update-ref", &ref_name, &commit_hash]).ok()?;

        Some(GitCheckpoint {
            id: ckpt_id,
            task_id: task_id.to_string(),
            turn,
            repo_cwd: cwd.to_string_lossy().to_string(),
            ref_name,
            commit_hash,
            summary: summary.chars().take(140).collect(),
            changed_files,
            pinned: false,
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
    run_git(cwd, &["rev-parse", "--verify", "--end-of-options", &ckpt.commit_hash])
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
        let _ = crate::worktree_env::apply_worktreeinclude(repo_cwd, &wt_path);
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
            let chars: Vec<char> = line.chars().collect();
            if chars.len() >= 4 {
                let code: String = chars[..2].iter().collect::<String>().trim().to_string();
                let p: String = chars[3..].iter().collect::<String>().trim().trim_matches('"').replace('\\', "/");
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

    for line in status.lines().filter(|l| l.chars().count() >= 4).take(50) {
        let chars: Vec<char> = line.chars().collect();
        let code: String = chars[..2].iter().collect::<String>().trim().to_string();
        let file_path: String = chars[3..].iter().collect::<String>().trim().trim_matches('"').replace('\\', "/");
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

/// F2: Fast deterministic workspace tree fingerprint (HEAD + status + working diff) for W@v1 -> W@v2 drift detection.
pub fn compute_workspace_tree_sha(cwd: &Path) -> Option<String> {
    if !is_git_repo(cwd) {
        return None;
    }
    let head = run_git(cwd, &["rev-parse", "--verify", "HEAD"]).unwrap_or_default();
    let status = run_git(cwd, &["status", "--porcelain=v1"]).unwrap_or_default();
    let diff = run_git(cwd, &["diff", "HEAD"]).unwrap_or_default();
    let mut hash: u64 = 0xcbf29ce484222325;
    let feed = |h: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *h ^= b as u64;
            *h = h.wrapping_mul(0x100000001b3);
        }
    };
    feed(&mut hash, head.trim().as_bytes());
    feed(&mut hash, b"|");
    feed(&mut hash, status.as_bytes());
    feed(&mut hash, b"|");
    feed(&mut hash, diff.as_bytes());
    for line in status.lines().filter(|l| l.starts_with("?? ") && l.len() > 3).take(20) {
        let rel = line[3..].trim().trim_matches('"');
        if let Ok(bytes) = fs::read(cwd.join(rel)) {
            feed(&mut hash, rel.as_bytes());
            feed(&mut hash, &bytes[..bytes.len().min(32_768)]);
        }
    }
    Some(format!("{:016x}", hash))
}

/// F2: Computes exact files changed and compact diff summary between a checkpoint commit (W@v1) and current workspace (W@v2).
pub fn compute_drift_diff_summary(cwd: &Path, from_commit: &str) -> (Vec<String>, String) {
    if !is_git_repo(cwd) {
        return (vec![], String::new());
    }
    let mut files: Vec<String> = run_git(cwd, &["diff", "--name-only", "--end-of-options", from_commit])
        .unwrap_or_default()
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if let Ok(st) = run_git(cwd, &["status", "--porcelain=v1"]) {
        for l in st.lines().filter(|l| l.starts_with("?? ") && l.len() > 3) {
            let p = l[3..].trim().trim_matches('"').to_string();
            if !files.contains(&p) {
                files.push(p);
            }
        }
    }
    let stat = run_git(cwd, &["diff", "--stat", "--end-of-options", from_commit]).unwrap_or_default();
    let patch = run_git(cwd, &["diff", "-U2", "--end-of-options", from_commit]).unwrap_or_default();
    let snippet: String = patch.chars().take(1200).collect();
    let summary = if stat.trim().is_empty() && !files.is_empty() {
        format!("新增未跟踪文件: {}", files.join(", "))
    } else {
        format!("{}\n{}", stat.trim(), snippet)
    };
    (files, summary.trim().to_string())
}

/// F1 & F2: Materializes an isolated Git Worktree checked out at a specific Hidden Checkpoint commit (W@v1 / W@Turn#N).
pub fn fork_worktree_from_commit(
    repo_cwd: &Path,
    commit_hash: &str,
    label: &str,
) -> Result<WorktreeInfo, String> {
    if !is_git_repo(repo_cwd) {
        return Err("当前工作区不是 Git 仓库，无法创建隔离 Worktree 分支".into());
    }
    let base_dir = repo_cwd.join(".focusdeck-worktrees");
    let _ = fs::create_dir_all(&base_dir);
    let safe: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .take(20)
        .collect();
    let tag = format!("{}-{}", safe, &Uuid::new_v4().to_string()[..6]);
    let wt_path = base_dir.join(&tag);
    let branch = format!("focusdeck/fork-{}", tag);
    let wt_str = wt_path.to_string_lossy().to_string();
    run_git(repo_cwd, &["worktree", "add", "-b", &branch, &wt_str, commit_hash])?;
    let _ = crate::worktree_env::apply_worktreeinclude(repo_cwd, &wt_path);
    Ok(WorktreeInfo {
        repo_cwd: repo_cwd.to_string_lossy().to_string(),
        worktree_path: wt_str,
        branch,
        merged: false,
    })
}

/// F5 (GlideFS-inspired): Flat Checkpoint GC — preserves pinned milestones + newest `keep_latest`, deletes stale hidden refs.
pub fn compact_hidden_checkpoints(
    cwd: &Path,
    checkpoints: &[GitCheckpoint],
    keep_latest: usize,
    run_git_gc: bool,
) -> (Vec<String>, CheckpointGcReport) {
    let total_before = checkpoints.len();
    let mut kept_non_pinned = 0usize;
    let mut pinned_kept = 0usize;
    let mut pruned_ids = Vec::new();

    for cp in checkpoints {
        if cp.pinned {
            pinned_kept += 1;
            continue;
        }
        if kept_non_pinned < keep_latest {
            kept_non_pinned += 1;
        } else {
            if is_git_repo(cwd) && !cp.ref_name.is_empty() {
                let _ = run_git(cwd, &["update-ref", "-d", &cp.ref_name]);
            }
            pruned_ids.push(cp.id.clone());
        }
    }

    let mut git_gc_ran = false;
    if run_git_gc && !pruned_ids.is_empty() && is_git_repo(cwd) {
        git_gc_ran = run_git(cwd, &["gc", "--auto"]).is_ok();
    }

    let kept = pinned_kept + kept_non_pinned;
    let pruned_refs = pruned_ids.len();
    let summary = format!(
        "扁平快照 GC 完成：原有 {} 个，保留 {} 个（含 {} 枚钉选里程碑），清理 {} 个过期隐式引用{}",
        total_before,
        kept,
        pinned_kept,
        pruned_refs,
        if git_gc_ran { "，已触发 git gc --auto" } else { "" }
    );
    (
        pruned_ids,
        CheckpointGcReport {
            total_before,
            kept,
            pinned_kept,
            pruned_refs,
            git_gc_ran,
            summary,
        },
    )
}

#[derive(Debug, Clone)]
pub struct LiveWorktree {
    pub path: String,
    pub branch: String,
    pub head: String,
    pub is_primary: bool,
}

/// Discovers all live Git worktrees (primary + F1 forks + F2 resume-v1 + L2 parallel worker worktrees).
pub fn list_git_worktrees(cwd: &Path) -> Vec<LiveWorktree> {
    if !is_git_repo(cwd) {
        return vec![];
    }
    let Ok(raw) = run_git(cwd, &["worktree", "list", "--porcelain"]) else {
        return vec![];
    };
    let mut out = Vec::new();
    let mut cur_path = String::new();
    let mut cur_head = String::new();
    let mut cur_branch = String::new();

    let flush = |out: &mut Vec<LiveWorktree>, path: &mut String, head: &mut String, branch: &mut String| {
        if !path.is_empty() {
            let is_primary = out.is_empty();
            let b = if branch.is_empty() {
                format!("detached@{}", &head[..7.min(head.len())])
            } else {
                branch.clone()
            };
            out.push(LiveWorktree {
                path: path.clone(),
                branch: b,
                head: head.clone(),
                is_primary,
            });
            path.clear();
            head.clear();
            branch.clear();
        }
    };

    for line in raw.lines() {
        let l = line.trim();
        if l.is_empty() {
            flush(&mut out, &mut cur_path, &mut cur_head, &mut cur_branch);
        } else if let Some(p) = l.strip_prefix("worktree ") {
            flush(&mut out, &mut cur_path, &mut cur_head, &mut cur_branch);
            cur_path = p.trim().to_string();
        } else if let Some(h) = l.strip_prefix("HEAD ") {
            cur_head = h.trim().to_string();
        } else if let Some(b) = l.strip_prefix("branch ") {
            cur_branch = b.trim().strip_prefix("refs/heads/").unwrap_or(b.trim()).to_string();
        }
    }
    flush(&mut out, &mut cur_path, &mut cur_head, &mut cur_branch);
    out
}

pub fn remove_git_worktree(repo_cwd: &Path, wt_path: &str) -> Result<String, String> {
    run_git(repo_cwd, &["worktree", "remove", "--force", wt_path])?;
    Ok(format!("已清理隔离 Worktree: {}", wt_path))
}

/// XyzCode Worktree-Native Parity: creates a new named isolated Git worktree with optional setup command.
pub fn create_named_worktree(
    repo_cwd: &Path,
    branch_name: &str,
    base_ref: Option<&str>,
    setup_cmd: Option<&str>,
) -> Result<(WorktreeInfo, Option<String>), String> {
    if !is_git_repo(repo_cwd) {
        return Err("当前目录不是 Git 仓库，无法新建 Worktree".into());
    }
    let clean_branch = branch_name.trim();
    if clean_branch.is_empty() {
        return Err("分支名不能为空".into());
    }
    let safe_dir: String = clean_branch
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .take(32)
        .collect();
    let base_dir = repo_cwd.join(".focusdeck-worktrees");
    let _ = fs::create_dir_all(&base_dir);
    let wt_path = base_dir.join(format!("{}-{}", safe_dir, &Uuid::new_v4().to_string()[..5]));
    let wt_str = wt_path.to_string_lossy().to_string();
    let start_ref = base_ref.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("HEAD");
    run_git(repo_cwd, &["worktree", "add", "-b", clean_branch, &wt_str, start_ref])?;
    let inc_report = crate::worktree_env::apply_worktreeinclude(repo_cwd, &wt_path);

    let mut setup_out = if inc_report.copied_files.is_empty() {
        None
    } else {
        Some(format!(
            ".worktreeinclude 自动注入 {} 个本地文件 ({})",
            inc_report.copied_files.len(),
            inc_report.copied_files.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
        ))
    };
    if let Some(cmd) = setup_cmd.map(str::trim).filter(|s| !s.is_empty()) {
        let port_alloc = crate::worktree_env::allocate_worktree_port_slot(&wt_str, false);
        let out = if cfg!(target_os = "windows") {
            let mut c = Command::new("powershell");
            c.args(["-NoProfile", "-Command", cmd]).current_dir(&wt_path);
            for (k, v) in port_alloc.to_env_map() {
                c.env(k, v);
            }
            c.output()
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", cmd]).current_dir(&wt_path);
            for (k, v) in port_alloc.to_env_map() {
                c.env(k, v);
            }
            c.output()
        };
        match out {
            Ok(o) => {
                let s = format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                )
                .trim()
                .to_string();
                let msg = if o.status.success() {
                    format!("Setup 成功: {}", s.chars().take(160).collect::<String>())
                } else {
                    format!("Setup 警告(exit {:?}): {}", o.status.code(), s.chars().take(160).collect::<String>())
                };
                setup_out = Some(match setup_out {
                    Some(prev) => format!("{} · {}", prev, msg),
                    None => msg,
                });
            }
            Err(e) => {
                let msg = format!("Setup 启动失败: {}", e);
                setup_out = Some(match setup_out {
                    Some(prev) => format!("{} · {}", prev, msg),
                    None => msg,
                });
            }
        }
    }

    Ok((
        WorktreeInfo {
            repo_cwd: repo_cwd.to_string_lossy().to_string(),
            worktree_path: wt_str,
            branch: clean_branch.to_string(),
            merged: false,
        },
        setup_out,
    ))
}

/// XyzCode Git Workflow Parity: stage all changes and commit in one click.
pub fn git_commit_all(cwd: &Path, message: &str) -> Result<String, String> {
    if !is_git_repo(cwd) {
        return Err("当前目录不是 Git 仓库".into());
    }
    let msg = message.trim();
    if msg.is_empty() {
        return Err("Commit 说明不能为空".into());
    }
    run_git(cwd, &["add", "-A"])?;
    run_git(cwd, &["commit", "-m", msg])?;
    let sha = run_git(cwd, &["rev-parse", "--short", "HEAD"]).unwrap_or_else(|_| "HEAD".into());
    Ok(format!("已提交 {} ({})", sha.trim(), msg.chars().take(48).collect::<String>()))
}

/// XyzCode Git Workflow Parity: push current branch upstream.
pub fn git_push_current(cwd: &Path) -> Result<String, String> {
    if !is_git_repo(cwd) {
        return Err("当前目录不是 Git 仓库".into());
    }
    let branch = run_git(cwd, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "HEAD".into());
    run_git(cwd, &["push", "-u", "origin", &branch])?;
    Ok(format!("已推送分支 origin/{}", branch))
}

/// XyzCode GitHub PR Parity: create PR via local `gh` CLI (if installed and authenticated).
pub fn create_github_pr(cwd: &Path, title: &str, body: &str) -> Result<String, String> {
    if !is_git_repo(cwd) {
        return Err("当前目录不是 Git 仓库".into());
    }
    let t = title.trim();
    if t.is_empty() {
        return Err("PR 标题不能为空".into());
    }
    let out = Command::new("gh")
        .args(["pr", "create", "--title", t, "--body", body])
        .current_dir(cwd)
        .output()
        .map_err(|_| "未检测到 GitHub CLI (`gh`)，请先安装并执行 `gh auth login`".to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("gh pr create 失败 (exit {:?})", out.status.code())
        } else {
            err
        })
    }
}

// ============================================================================
// P0-4: Granular Hunk-Level Diff Review (Stage Hunk / Discard Hunk)
// ============================================================================

#[derive(Debug, Clone)]
pub struct DiffHunk {
    pub index: usize,
    pub header: String,
    pub additions: usize,
    pub deletions: usize,
    pub raw_patch: String,
}

/// Parses unstaged working-tree unified diff of `rel_path` into independently actionable Hunk patches.
pub fn parse_file_diff_hunks(cwd: &Path, rel_path: &str) -> Vec<DiffHunk> {
    if !is_git_repo(cwd) {
        return vec![];
    }
    let patch = run_git(cwd, &["diff", "--no-color", "--", rel_path]).unwrap_or_default();
    if patch.trim().is_empty() {
        return vec![];
    }
    let mut file_header = String::new();
    let mut hunks_raw: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_hunk = false;

    for line in patch.lines() {
        if line.starts_with("@@ ") {
            in_hunk = true;
            hunks_raw.push((line.to_string(), vec![line.to_string()]));
        } else if !in_hunk {
            file_header.push_str(line);
            file_header.push('\n');
        } else if let Some(last) = hunks_raw.last_mut() {
            last.1.push(line.to_string());
        }
    }

    hunks_raw
        .into_iter()
        .enumerate()
        .map(|(index, (header, lines))| {
            let mut additions = 0usize;
            let mut deletions = 0usize;
            for l in lines.iter().skip(1) {
                if l.starts_with('+') && !l.starts_with("+++") {
                    additions += 1;
                } else if l.starts_with('-') && !l.starts_with("---") {
                    deletions += 1;
                }
            }
            let mut raw_patch = file_header.clone();
            for l in &lines {
                raw_patch.push_str(l);
                raw_patch.push('\n');
            }
            DiffHunk {
                index,
                header,
                additions,
                deletions,
                raw_patch,
            }
        })
        .collect()
}

fn run_git_apply_stdin(cwd: &Path, args: &[&str], patch: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法启动 git apply: {}", e))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(patch.as_bytes())
            .map_err(|e| format!("写入 patch 失败: {}", e))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("等待 git apply 失败: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Surgically stages ONLY hunk `hunk_index` of `rel_path` into the Git index (`git apply --cached`).
pub fn stage_diff_hunk(cwd: &Path, rel_path: &str, hunk_index: usize) -> Result<String, String> {
    let hunks = parse_file_diff_hunks(cwd, rel_path);
    let Some(h) = hunks.into_iter().find(|x| x.index == hunk_index) else {
        return Err(format!("未找到 {} 的第 {} 处未暂存 Hunk（可能已暂存或未跟踪）", rel_path, hunk_index + 1));
    };
    run_git_apply_stdin(cwd, &["apply", "--cached", "--recount"], &h.raw_patch)?;
    Ok(format!(
        "已精准暂存 {} 的 Hunk #{} (+{} -{})",
        rel_path,
        hunk_index + 1,
        h.additions,
        h.deletions
    ))
}

/// Surgically reverts ONLY hunk `hunk_index` of `rel_path` in the working tree (`git apply -R`),
/// preserving all other edits in the exact same file!
pub fn discard_diff_hunk(cwd: &Path, rel_path: &str, hunk_index: usize) -> Result<String, String> {
    let hunks = parse_file_diff_hunks(cwd, rel_path);
    let Some(h) = hunks.into_iter().find(|x| x.index == hunk_index) else {
        return Err(format!("未找到 {} 的第 {} 处未暂存 Hunk", rel_path, hunk_index + 1));
    };
    run_git_apply_stdin(cwd, &["apply", "-R", "--recount"], &h.raw_patch)?;
    Ok(format!(
        "已精准撤销 {} 的 Hunk #{} (+{} -{})，其余修改完好保留",
        rel_path,
        hunk_index + 1,
        h.additions,
        h.deletions
    ))
}

fn hunk_range_prefix(header: &str) -> &str {
    // Extracts `@@ -a,b +c,d @@` prefix so minor context-title spacing never breaks header matching
    if let Some(rest) = header.strip_prefix("@@ ") {
        if let Some(end) = rest.find(" @@") {
            return &header[..end + 6];
        }
    }
    header.trim()
}

fn find_hunk_by_header_or_idx(hunks: &[DiffHunk], target_header: &str, fallback_idx: usize) -> Option<DiffHunk> {
    let want_prefix = hunk_range_prefix(target_header);
    hunks
        .iter()
        .find(|h| h.header.trim() == target_header.trim() || hunk_range_prefix(&h.header) == want_prefix)
        .or_else(|| hunks.get(fallback_idx))
        .cloned()
}

/// Parses STAGED unified diff (`git diff --cached`) so users can also surgically unstage individual hunks!
pub fn parse_staged_diff_hunks(cwd: &Path, rel_path: &str) -> Vec<DiffHunk> {
    if !is_git_repo(cwd) {
        return vec![];
    }
    let patch = run_git(cwd, &["diff", "--cached", "--no-color", "--", rel_path]).unwrap_or_default();
    if patch.trim().is_empty() {
        return vec![];
    }
    let mut file_header = String::new();
    let mut hunks_raw: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_hunk = false;
    for line in patch.lines() {
        if line.starts_with("@@ ") {
            in_hunk = true;
            hunks_raw.push((line.to_string(), vec![line.to_string()]));
        } else if !in_hunk {
            file_header.push_str(line);
            file_header.push('\n');
        } else if let Some(last) = hunks_raw.last_mut() {
            last.1.push(line.to_string());
        }
    }
    hunks_raw
        .into_iter()
        .enumerate()
        .map(|(index, (header, lines))| {
            let mut additions = 0usize;
            let mut deletions = 0usize;
            for l in lines.iter().skip(1) {
                if l.starts_with('+') && !l.starts_with("+++") {
                    additions += 1;
                } else if l.starts_with('-') && !l.starts_with("---") {
                    deletions += 1;
                }
            }
            let mut raw_patch = file_header.clone();
            for l in &lines {
                raw_patch.push_str(l);
                raw_patch.push('\n');
            }
            DiffHunk {
                index,
                header,
                additions,
                deletions,
                raw_patch,
            }
        })
        .collect()
}

/// SSD Header-Safe Hunk Stage: matches the exact `@@ ... @@` header in unstaged diff so partially
/// staged files never suffer index drift when staging later hunks!
pub fn stage_diff_hunk_by_header(
    cwd: &Path,
    rel_path: &str,
    hunk_header: &str,
    fallback_idx: usize,
) -> Result<String, String> {
    let hunks = parse_file_diff_hunks(cwd, rel_path);
    let Some(h) = find_hunk_by_header_or_idx(&hunks, hunk_header, fallback_idx) else {
        return Err(format!("该 Hunk 已处于暂存区或无未暂存修改 ({})", rel_path));
    };
    run_git_apply_stdin(cwd, &["apply", "--cached", "--recount"], &h.raw_patch)?;
    Ok(format!(
        "已精准暂存 {} 的 Hunk (+{} -{})",
        rel_path, h.additions, h.deletions
    ))
}

/// SSD Header-Safe Hunk Discard: matches exact `@@ ... @@` header (or unstages+reverts if already staged).
pub fn discard_diff_hunk_by_header(
    cwd: &Path,
    rel_path: &str,
    hunk_header: &str,
    fallback_idx: usize,
) -> Result<String, String> {
    let unstaged = parse_file_diff_hunks(cwd, rel_path);
    if let Some(h) = find_hunk_by_header_or_idx(&unstaged, hunk_header, fallback_idx) {
        run_git_apply_stdin(cwd, &["apply", "-R", "--recount"], &h.raw_patch)?;
        return Ok(format!(
            "已精准撤销 {} 的未暂存 Hunk (+{} -{})，其余修改完好保留",
            rel_path, h.additions, h.deletions
        ));
    }
    // If hunk was already staged, surgically unstage it back to working tree cleanly!
    let staged = parse_staged_diff_hunks(cwd, rel_path);
    if let Some(h) = find_hunk_by_header_or_idx(&staged, hunk_header, fallback_idx) {
        run_git_apply_stdin(cwd, &["apply", "--cached", "-R", "--recount"], &h.raw_patch)?;
        return Ok(format!(
            "已将该已暂存 Hunk 移回未暂存区 ({} +{} -{})，再点一次可彻底撤销",
            rel_path, h.additions, h.deletions
        ));
    }
    Err(format!("未找到 {} 对应的可撤销 Hunk", rel_path))
}
