//! Sandboxed Workspace Tools (100% Pure Rust):
//! - Path confinement strictly within workspace root
//! - External Secret Proxy: strips all credential/token/secret env vars from child shells
//! - High-Stakes Guardrails: blocks destructive/force-push/publish/credential commands
//! - Goldmine #1: Structural Existing-Test Lock (prevents Reward Hacking #10)
//! - Goldmine #3: Dual-Track ACI Surgical Compressor (full raw log for human, <=35 error lines for LLM)

use crate::goldmines::{check_existing_test_lock, compress_tool_output_aci};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

fn secret_env_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(key|token|secret|password|passwd|credential|auth|cookie|smtp|webhook)").unwrap()
    })
}

/// External Secret Proxy: returns a clean env map with every credential stripped.
pub fn build_sanitized_shell_env() -> HashMap<String, String> {
    let re = secret_env_re();
    let mut clean = HashMap::new();
    for (k, v) in std::env::vars() {
        if re.is_match(&k) {
            continue;
        }
        clean.insert(k, v);
    }
    clean.insert("FOCUSDECK_SANDBOX".into(), "1".into());
    clean
}

/// Deterministic high-stakes command detector (runs outside the model!).
pub fn detect_high_stakes(text: &str) -> Option<String> {
    static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let rules = RULES.get_or_init(|| {
        vec![
            (Regex::new(r"(?i)\brm\s+-[a-z]*r[a-z]*f\b|\bRemove-Item\b.*-Recurse.*-Force").unwrap(), "不可逆递归强制删除文件"),
            (Regex::new(r"(?i)\bgit\s+push\b.*(--force|-f\b|origin\s+main\b|origin\s+master\b)").unwrap(), "强制推送或直推主干分支"),
            (Regex::new(r"(?i)\b(npm|cargo|twine)\s+publish\b").unwrap(), "公开发布软件包到外部仓库"),
            (Regex::new(r"(?i)\bdrop\s+(table|database)\b|\btruncate\s+table\b").unwrap(), "破坏性数据库删除语句"),
            (Regex::new(r"(?i)(id_rsa|id_ed25519|\.aws[/\\]credentials|\.credentials\.yaml)").unwrap(), "读取敏感私钥或云凭据文件"),
        ]
    });
    for (re, label) in rules {
        if re.is_match(text) {
            return Some((*label).to_string());
        }
    }
    None
}

fn strip_win_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p.to_path_buf()
    }
}

pub fn confine_path(root: &Path, raw: &str) -> Result<(PathBuf, String), String> {
    // Reject `..` path traversal before touching filesystem
    if raw.contains("..") {
        return Err(format!("路径越界拦截：禁止使用 `..` 逃逸工作区 ({})", raw));
    }
    let clean_root = strip_win_verbatim(&fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()));
    let raw_trimmed = raw.trim();
    let candidate = if Path::new(raw_trimmed).is_absolute() {
        let abs = PathBuf::from(raw_trimmed);
        strip_win_verbatim(&fs::canonicalize(&abs).unwrap_or(abs))
    } else {
        let joined = clean_root.join(raw_trimmed);
        if joined.exists() {
            strip_win_verbatim(&fs::canonicalize(&joined).unwrap_or(joined))
        } else {
            joined
        }
    };
    let rel = candidate
        .strip_prefix(&clean_root)
        .map_err(|_| format!("路径越界拦截：{} 超出工作区边界", raw))?
        .to_string_lossy()
        .replace('\\', "/");
    Ok((candidate, rel))
}

pub fn workspace_tool_schemas(read_only: bool, allow_shell: bool, allow_dispatch: bool) -> Vec<Value> {
    let mut tools = vec![
        json!({
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "读取工作区内指定文件（支持行范围）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "start_line": { "type": "integer" },
                        "end_line": { "type": "integer" }
                    },
                    "required": ["path"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "glob_files",
                "description": "列出工作区内文件（自动忽略 target/node_modules/.git）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "dir": { "type": "string" },
                        "pattern": { "type": "string" }
                    }
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "grep_files",
                "description": "在工作区文本文件中快速检索关键词。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "dir": { "type": "string" }
                    },
                    "required": ["query"]
                }
            }
        }),
    ];

    if allow_shell {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "run_shell",
                "description": "在密钥隔离沙盒中执行 Shell 命令（自动受高危红线保护与 ACI 错误摘要压缩）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" }
                    },
                    "required": ["command"]
                }
            }
        }));
    }

    if !read_only {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "write_file",
                "description": "创建或覆写工作区文件（受既有测试锁保护）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "content": { "type": "string" }
                    },
                    "required": ["path", "content"]
                }
            }
        }));
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "edit_file",
                "description": "精确替换工作区文件中的目标片段（受既有测试锁保护）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "target": { "type": "string" },
                        "replacement": { "type": "string" }
                    },
                    "required": ["path", "target", "replacement"]
                }
            }
        }));
    }

    if allow_dispatch {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "dispatch_background_task",
                "description": "向后台隔离执行池派发独立子任务（支持 Git Worktree 隔离与并行 ALL 校验）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "prompt": { "type": "string" },
                        "acceptance_criteria": { "type": "string" },
                        "expected_files": { "type": "array", "items": { "type": "string" } }
                    },
                    "required": ["title", "prompt"]
                }
            }
        }));
    }

    tools
}

pub struct ToolRunOutcome {
    pub ok: bool,
    pub blocked_high_stakes: Option<String>,
    pub output_for_model: String,
    pub raw_output_for_human: String,
    pub summary: String,
    pub raw_chars: usize,
    pub compressed_chars: usize,
}

pub fn execute_sandboxed_shell(cwd: &Path, command: &str, enforce_guardrails: bool) -> ToolRunOutcome {
    if enforce_guardrails {
        if let Some(reason) = detect_high_stakes(command) {
            let msg = format!("高危红线拦截：{} ({})", reason, command);
            return ToolRunOutcome {
                ok: false,
                blocked_high_stakes: Some(msg.clone()),
                output_for_model: format!("BLOCKED: {}", msg),
                raw_output_for_human: msg,
                summary: "高危拦截".into(),
                raw_chars: 0,
                compressed_chars: 0,
            };
        }
    }

    let env_map = build_sanitized_shell_env();
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("powershell.exe");
        c.args(["-NoProfile", "-NonInteractive", "-Command", command]);
        c
    } else {
        let mut c = Command::new("/bin/sh");
        c.args(["-lc", command]);
        c
    };
    cmd.current_dir(cwd).env_clear().envs(env_map);

    match cmd.output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let mut raw = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr);
            if !stderr.is_empty() {
                if !raw.is_empty() {
                    raw.push('\n');
                }
                raw.push_str(&stderr);
            }
            let aci = compress_tool_output_aci(command, code, &raw);
            ToolRunOutcome {
                ok: code == 0,
                blocked_high_stakes: None,
                output_for_model: aci.for_model,
                raw_output_for_human: raw,
                summary: format!("exit {}", code),
                raw_chars: aci.raw_chars,
                compressed_chars: aci.compressed_chars,
            }
        }
        Err(e) => {
            let msg = format!("命令执行失败: {}", e);
            ToolRunOutcome {
                ok: false,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: "启动失败".into(),
                raw_chars: 0,
                compressed_chars: 0,
            }
        }
    }
}

pub fn execute_workspace_tool(
    cwd: &Path,
    name: &str,
    args: &Value,
    read_only: bool,
    allow_shell: bool,
    enforce_guardrails: bool,
    protect_existing_tests: bool,
) -> ToolRunOutcome {
    match name {
        "read_file" => {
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
            for (i, line) in lines.iter().enumerate().skip(start.saturating_sub(1)).take(end.saturating_sub(start - 1)) {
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
            }
        }
        "glob_files" => {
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
            }
        }
        "grep_files" => {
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
                            hits.push(format!("{}:{}: {}", rel, idx + 1, line.trim().chars().take(140).collect::<String>()));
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
            }
        }
        "write_file" => {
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
                    }
                }
                Err(e) => err_outcome(format!("写入失败: {}", e)),
            }
        }
        "edit_file" => {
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
                    }
                }
                Err(e) => err_outcome(format!("编辑失败: {}", e)),
            }
        }
        "run_shell" => {
            if !allow_shell {
                return err_outcome("当前阶段（如 Triage 只读隔离）禁止执行 Shell 命令。".into());
            }
            let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("").trim();
            if command.is_empty() {
                return err_outcome("command 不能为空".into());
            }
            execute_sandboxed_shell(cwd, command, enforce_guardrails)
        }
        _ => err_outcome(format!("未知工具: {}", name)),
    }
}

fn err_outcome(msg: String) -> ToolRunOutcome {
    ToolRunOutcome {
        ok: false,
        blocked_high_stakes: None,
        output_for_model: msg.clone(),
        raw_output_for_human: msg,
        summary: "失败".into(),
        raw_chars: 0,
        compressed_chars: 0,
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
