//! L0 FS-Direct Workspace Tools (`read_file`, `glob_files`, `grep_files`, `write_file`, `edit_file`).
//! Pure Rust direct filesystem I/O: 0 shell spawns, 0 VM wakeups, strict workspace confinement & existing-test lock.

use super::{confine_path_with_policy, err_outcome, ToolRunOutcome};
use crate::goldmines::check_existing_test_lock;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn run_read_file(cwd: &Path, args: &Value) -> ToolRunOutcome {
    run_read_file_with_policy(cwd, args, false)
}

pub fn run_read_file_with_policy(cwd: &Path, args: &Value, allow_outside: bool) -> ToolRunOutcome {
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path_with_policy(cwd, raw_path, allow_outside) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    if crate::hybrid_review::is_unconditional_secret_path(&rel) {
        return err_outcome(format!(
            "机密路径硬拦截：禁止将凭证/私钥文件送入模型上下文（模板文件 .env.example/.sample/.template 除外）: {}",
            rel
        ));
    }
    let meta = match fs::metadata(&full) {
        Ok(m) => m,
        Err(_) => return err_outcome(format!("文件不存在或无法读取: {}", rel)),
    };
    if meta.len() > 2 * 1024 * 1024 {
        return err_outcome(format!(
            "文件过大 ({:.1} MB > 2 MB 保护上限)，请改用 grep_files 检索或分段命令读取: {}",
            meta.len() as f64 / (1024.0 * 1024.0),
            rel
        ));
    }
    let Ok(raw_bytes) = fs::read(&full) else {
        return err_outcome(format!("文件不存在或无法读取: {}", rel));
    };
    if raw_bytes.iter().take(4096).any(|&b| b == 0) {
        return err_outcome(format!("检测到二进制文件，无法按纯文本读取（若为图片请用 inspect_image）: {}", rel));
    }
    let content = String::from_utf8_lossy(&raw_bytes);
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
    run_glob_files_with_policy(cwd, args, false)
}

pub fn run_glob_files_with_policy(cwd: &Path, args: &Value, allow_outside: bool) -> ToolRunOutcome {
    let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or(".");
    let pat = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
    let (base, _) = match confine_path_with_policy(cwd, dir, allow_outside) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    let clean_root = if allow_outside {
        base.clone()
    } else {
        confine_path_with_policy(cwd, ".", false)
            .map(|(p, _)| p)
            .unwrap_or_else(|_| cwd.to_path_buf())
    };
    let mut found = Vec::new();
    walk_dir_files(&base, &clean_root, &mut found, 350);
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
    run_grep_files_with_policy(cwd, args, false)
}

pub fn run_grep_files_with_policy(cwd: &Path, args: &Value, allow_outside: bool) -> ToolRunOutcome {
    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("").trim();
    if query.is_empty() {
        return err_outcome("query 不能为空".into());
    }
    let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or(".");
    let (base, _) = match confine_path_with_policy(cwd, dir, allow_outside) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    let clean_root = if allow_outside {
        base.clone()
    } else {
        confine_path_with_policy(cwd, ".", false)
            .map(|(p, _)| p)
            .unwrap_or_else(|_| cwd.to_path_buf())
    };
    let mut files = Vec::new();
    walk_dir_files(&base, &clean_root, &mut files, 350);
    let q_lower = query.to_lowercase();
    let mut hits = Vec::new();
    for rel in files {
        if hits.len() >= 50 {
            break;
        }
        if let Ok(txt) = fs::read_to_string(clean_root.join(&rel)) {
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
    run_write_file_with_policy(cwd, args, read_only, protect_existing_tests, false)
}

pub fn run_write_file_with_policy(
    cwd: &Path,
    args: &Value,
    read_only: bool,
    protect_existing_tests: bool,
    allow_outside: bool,
) -> ToolRunOutcome {
    if read_only {
        return err_outcome("当前阶段处于只读边界（打破致命三角），禁止写入文件。".into());
    }
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path_with_policy(cwd, raw_path, allow_outside) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    if crate::hybrid_review::is_unconditional_secret_path(&rel) {
        return err_outcome(format!(
            "机密路径硬拦截：禁止将凭证/私钥文件送入模型上下文（模板文件 .env.example/.sample/.template 除外）: {}",
            rel
        ));
    }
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
    run_edit_file_with_policy(cwd, args, read_only, protect_existing_tests, false)
}

pub fn run_edit_file_with_policy(
    cwd: &Path,
    args: &Value,
    read_only: bool,
    protect_existing_tests: bool,
    allow_outside: bool,
) -> ToolRunOutcome {
    if read_only {
        return err_outcome("当前阶段处于只读边界，禁止编辑文件。".into());
    }
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let target = args.get("target").and_then(|v| v.as_str()).unwrap_or("");
    let replacement = args.get("replacement").and_then(|v| v.as_str()).unwrap_or("");
    if target.is_empty() {
        return err_outcome("edit_file 的 target 不能为空（如需整文件写入请用 write_file）".into());
    }
    let (full, rel) = match confine_path_with_policy(cwd, raw_path, allow_outside) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    if crate::hybrid_review::is_unconditional_secret_path(&rel) {
        return err_outcome(format!(
            "机密路径硬拦截：禁止将凭证/私钥文件送入模型上下文（模板文件 .env.example/.sample/.template 除外）: {}",
            rel
        ));
    }
    if let Err(lock_err) = check_existing_test_lock(cwd, &rel, protect_existing_tests) {
        return err_outcome(lock_err);
    }
    let Ok(current) = fs::read_to_string(&full) else {
        return err_outcome(format!("文件不存在: {}", rel));
    };
    // Support Windows CRLF files transparently when LLM sends LF-only target/replacement.
    let (eff_target, eff_repl) = if current.contains(target) {
        (target.to_string(), replacement.to_string())
    } else if current.contains("\r\n") && !target.contains("\r\n") {
        let crlf_target = target.replace('\n', "\r\n");
        if current.contains(&crlf_target) {
            let crlf_repl = if replacement.contains("\r\n") {
                replacement.to_string()
            } else {
                replacement.replace('\n', "\r\n")
            };
            (crlf_target, crlf_repl)
        } else {
            return err_outcome(format!("未在 {} 中匹配到 target 文本，请先 read_file 核对", rel));
        }
    } else {
        return err_outcome(format!("未在 {} 中匹配到 target 文本，请先 read_file 核对", rel));
    };
    let match_count = current.matches(&eff_target).count();
    if match_count > 1 {
        return err_outcome(format!(
            "target 在 {} 中命中了 {} 处（存在歧义），请多附带 1~2 行上下文以确保唯一精确定位",
            rel, match_count
        ));
    }
    let Some(pos) = current.find(&eff_target) else {
        return err_outcome(format!("未在 {} 中匹配到 target 文本，请先 read_file 核对", rel));
    };
    let mut next = String::with_capacity(current.len() + eff_repl.len());
    next.push_str(&current[..pos]);
    next.push_str(&eff_repl);
    next.push_str(&current[pos + eff_target.len()..]);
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
            if let Ok(rel) = p.strip_prefix(root) {
                let rel_s = rel.to_string_lossy().replace('\\', "/");
                if crate::hybrid_review::is_unconditional_secret_path(&format!("{}/x", rel_s)) {
                    continue;
                }
            }
            walk_dir_files(&p, root, out, max);
        } else if let Ok(rel) = p.strip_prefix(root) {
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            if !crate::hybrid_review::is_unconditional_secret_path(&rel_s) {
                out.push(rel_s);
            }
        }
    }
}
