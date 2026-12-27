//! L0 FS-Direct Workspace Tools (`read_file`, `glob_files`, `grep_files`, `write_file`, `edit_file`).
//! Pure Rust direct filesystem I/O: 0 shell spawns, 0 VM wakeups, strict workspace confinement & existing-test lock.

use super::{confine_path, err_outcome, ToolRunOutcome};
use crate::goldmines::check_existing_test_lock;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn run_read_file(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path(cwd, raw_path) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    let Ok(content) = fs::read_to_string(&full) else {
        return err_outcome(format!("文件不存在或无法读取: {}", rel));
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = args.get("start_line").and_then(|v| v.as_u64()).unwrap_or(1).max(1) as usize;
    let end = args
        .get("end_line")
        .and_then(|v| v.as_u64())
        .map(|n| n as usize)
        .unwrap_or(start + 220)
        .min(lines.len());
    let mut out = String::new();
    for (i, line) in lines
        .iter()
        .enumerate()
        .skip(start.saturating_sub(1))
        .take(end.saturating_sub(start - 1))
    {
        out.push_str(&format!("{}: {}\n", i + 1, line));
    }
    let len = out.len();
    ToolRunOutcome {
        ok: true,
        blocked_high_stakes: None,
        output_for_model: out.chars().take(18_000).collect(),
        raw_output_for_human: out,
        summary: format!("读取 {} (L{}-L{})", rel, start, end),
        raw_chars: len,
        compressed_chars: len.min(18_000),
        attached_images: vec![],
    }
}

pub fn run_glob_files(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or(".");
    let pat = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
    let (base, _) = match confine_path(cwd, dir) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    let mut found = Vec::new();
    walk_dir_files(&base, cwd, &mut found, 350);
    if !pat.is_empty() {
        found.retain(|f| f.to_lowercase().contains(&pat));
    }
    let count = found.len();
    let out = found.into_iter().take(120).collect::<Vec<_>>().join("\n");
    let len = out.len();
    ToolRunOutcome {
        ok: true,
        blocked_high_stakes: None,
        output_for_model: out.clone(),
        raw_output_for_human: out,
        summary: format!("扫描 {} 文件", count),
        raw_chars: len,
        compressed_chars: len,
        attached_images: vec![],
    }
}

pub fn run_grep_files(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("").trim();
    if query.is_empty() {
        return err_outcome("query 不能为空".into());
    }
    let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or(".");
    let (base, _) = match confine_path(cwd, dir) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    let mut files = Vec::new();
    walk_dir_files(&base, cwd, &mut files, 350);
    let q_lower = query.to_lowercase();
    let mut hits = Vec::new();
    for rel in files {
        if hits.len() >= 50 {
            break;
        }
        if let Ok(txt) = fs::read_to_string(cwd.join(&rel)) {
            for (idx, line) in txt.lines().enumerate() {
                if line.to_lowercase().contains(&q_lower) {
                    hits.push(format!(
                        "{}:{}: {}",
                        rel,
                        idx + 1,
                        line.trim().chars().take(140).collect::<String>()
                    ));
                    if hits.len() >= 50 {
                        break;
                    }
                }
            }
        }
    }
    let out = if hits.is_empty() {
        format!("未搜索到 \"{}\"", query)
    } else {
        hits.join("\n")
    };
    let len = out.len();
    ToolRunOutcome {
        ok: true,
        blocked_high_stakes: None,
        output_for_model: out.clone(),
        raw_output_for_human: out,
        summary: format!("命中 {} 处", hits.len()),
        raw_chars: len,
        compressed_chars: len,
        attached_images: vec![],
    }
}

pub fn run_write_file(
    cwd: &Path,
    args: &Value,
    read_only: bool,
    protect_existing_tests: bool,
) -> ToolRunOutcome {
    if read_only {
        return err_outcome("当前阶段处于只读边界（打破致命三角），禁止写入文件。".into());
    }
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path(cwd, raw_path) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    if let Err(lock_err) = check_existing_test_lock(cwd, &rel, protect_existing_tests) {
        return err_outcome(lock_err);
    }
    if let Some(p) = full.parent() {
        let _ = fs::create_dir_all(p);
    }
    match fs::write(&full, content) {
        Ok(_) => {
            let msg = format!("已写入 {} ({} bytes)", rel, content.len());
            ToolRunOutcome {
                ok: true,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: format!("写入 {}", rel),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![],
            }
        }
        Err(e) => err_outcome(format!("写入失败: {}", e)),
    }
}

pub fn run_edit_file(
    cwd: &Path,
    args: &Value,
    read_only: bool,
    protect_existing_tests: bool,
) -> ToolRunOutcome {
    if read_only {
        return err_outcome("当前阶段处于只读边界，禁止编辑文件。".into());
    }
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let target = args.get("target").and_then(|v| v.as_str()).unwrap_or("");
    let replacement = args.get("replacement").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path(cwd, raw_path) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    if let Err(lock_err) = check_existing_test_lock(cwd, &rel, protect_existing_tests) {
        return err_outcome(lock_err);
    }
    let Ok(current) = fs::read_to_string(&full) else {
        return err_outcome(format!("文件不存在: {}", rel));
    };
    let Some(pos) = current.find(target) else {
        return err_outcome(format!("未在 {} 中匹配到 target 文本，请先 read_file 核对", rel));
    };
    let mut next = String::with_capacity(current.len() + replacement.len());
    next.push_str(&current[..pos]);
    next.push_str(replacement);
    next.push_str(&current[pos + target.len()..]);
    match fs::write(&full, next) {
        Ok(_) => {
            let msg = format!("已精确更新 {}", rel);
            ToolRunOutcome {
                ok: true,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: format!("编辑 {}", rel),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![],
            }
        }
        Err(e) => err_outcome(format!("编辑失败: {}", e)),
    }
}

fn walk_dir_files(base: &Path, root: &Path, out: &mut Vec<String>, max: usize) {
    if out.len() >= max {
        return;
    }
    let ignored = [".git", "target", "node_modules", "dist", ".focusdeck-worktrees"];
    let Ok(rd) = fs::read_dir(base) else { return };
    for entry in rd.flatten() {
        if out.len() >= max {
            break;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if ignored.contains(&name.as_str()) {
            continue;
        }
        let p = entry.path();
        if p.is_dir() {
            walk_dir_files(&p, root, out, max);
        } else if let Ok(rel) = p.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}
