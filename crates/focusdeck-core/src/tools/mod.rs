//! Modular Sandboxed Toolbox (100% Pure Rust):
//! - `fs.rs`:      L0 FS-Direct workspace file tools (read/glob/grep/write/edit + existing-test lock)
//! - `shell.rs`:   Sandboxed shell execution with hard timeout termination + secret proxy + ACI compression
//! - `vision.rs`:  Multimodal image loader (`inspect_image`) -> base64 data URI for Vision LLMs
//! - `browser.rs`: Pure-Rust HTTP fetch, headless Chromium/Edge JS DOM dump + screenshot, system browser open
//! - `desktop.rs`: Native OS desktop windows, live screenshot -> Vision, clipboard & guarded UI actions

pub mod browser;
pub mod desktop;
pub mod fs;
pub mod shell;
pub mod vision;

pub use shell::{
    execute_sandboxed_shell, execute_sandboxed_shell_with_env,
    execute_sandboxed_shell_with_secrets, execute_sandboxed_shell_with_timeout,
};
pub use vision::{load_image_attachment, ImageAttachment};

use crate::secrets_vault::check_storage_privacy_fence;

use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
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
    if let Some(fence_reason) = check_storage_privacy_fence(text) {
        return Some(fence_reason);
    }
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

fn canonicalize_with_existing_ancestor(p: &Path) -> PathBuf {
    if let Ok(c) = std::fs::canonicalize(p) {
        return strip_win_verbatim(&c);
    }
    let mut tail = Vec::new();
    let mut cur = p.to_path_buf();
    while !cur.exists() {
        let Some(name) = cur.file_name() else {
            return strip_win_verbatim(p);
        };
        tail.push(name.to_os_string());
        let Some(parent) = cur.parent() else {
            return strip_win_verbatim(p);
        };
        cur = parent.to_path_buf();
    }
    let mut base = strip_win_verbatim(&std::fs::canonicalize(&cur).unwrap_or(cur));
    for seg in tail.into_iter().rev() {
        base.push(seg);
    }
    base
}

pub fn confine_path(root: &Path, raw: &str) -> Result<(PathBuf, String), String> {
    confine_path_with_policy(root, raw, false)
}

/// Resolves a filesystem path according to active permission policy:
/// - `allow_outside_workspace == false` (WorkspaceDefault): strictly confines inside `root`, rejecting `..` escapes.
/// - `allow_outside_workspace == true` (FullAccess): allows absolute or relative paths anywhere on disk while
///   STILL enforcing the encrypted Vault / storage privacy fence.
pub fn confine_path_with_policy(
    root: &Path,
    raw: &str,
    allow_outside_workspace: bool,
) -> Result<(PathBuf, String), String> {
    if let Some(fence_reason) = check_storage_privacy_fence(raw) {
        return Err(fence_reason);
    }
    if !allow_outside_workspace && raw.contains("..") {
        return Err(format!("路径越界拦截：禁止使用 `..` 逃逸工作区 ({})", raw));
    }
    let clean_root = strip_win_verbatim(&std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()));
    let raw_trimmed = raw.trim();
    let candidate = if Path::new(raw_trimmed).is_absolute() {
        canonicalize_with_existing_ancestor(Path::new(raw_trimmed))
    } else {
        canonicalize_with_existing_ancestor(&clean_root.join(raw_trimmed))
    };
    if let Some(fence_reason) = check_storage_privacy_fence(&candidate.to_string_lossy()) {
        return Err(fence_reason);
    }
    if allow_outside_workspace {
        let display = candidate
            .strip_prefix(&clean_root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| candidate.to_string_lossy().replace('\\', "/"));
        return Ok((candidate, display));
    }
    let rel = candidate
        .strip_prefix(&clean_root)
        .map_err(|_| format!("路径越界拦截：{} 超出工作区边界", raw))?
        .to_string_lossy()
        .replace('\\', "/");
    Ok((candidate, rel))
}

pub struct ToolRunOutcome {
    pub ok: bool,
    pub blocked_high_stakes: Option<String>,
    pub output_for_model: String,
    pub raw_output_for_human: String,
    pub summary: String,
    pub raw_chars: usize,
    pub compressed_chars: usize,
    pub attached_images: Vec<ImageAttachment>,
}

pub(crate) fn err_outcome(msg: String) -> ToolRunOutcome {
    ToolRunOutcome {
        ok: false,
        blocked_high_stakes: None,
        output_for_model: msg.clone(),
        raw_output_for_human: msg,
        summary: "失败".into(),
        raw_chars: 0,
        compressed_chars: 0,
        attached_images: vec![],
    }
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
        json!({
            "type": "function",
            "function": {
                "name": "inspect_image",
                "description": "读取工作区内的 PNG/JPEG/WebP 图片并直接送入多模态视觉模型识图分析。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" }
                    },
                    "required": ["path"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "browser_fetch",
                "description": "纯 Rust 极速抓取网页内容（提取标题、正文文本与链接）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "url": { "type": "string" }
                    },
                    "required": ["url"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "browser_inspect",
                "description": "调用本机无头 Edge/Chrome 渲染动态 JS 页面并提取 DOM，可选 screenshot=true 自动截图送视觉识别。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "url": { "type": "string" },
                        "screenshot": { "type": "boolean" }
                    },
                    "required": ["url"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "browser_open",
                "description": "在用户默认可见浏览器中打开指定网页 URL。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "url": { "type": "string" }
                    },
                    "required": ["url"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "desktop_windows",
                "description": "列出当前电脑上所有可见桌面窗口的 PID、进程名与窗口标题。",
                "parameters": { "type": "object", "properties": {} }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "desktop_screenshot",
                "description": "截取当前电脑桌面画面为 PNG 并自动附加给视觉模型进行屏幕识别。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "filename": { "type": "string" }
                    }
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "desktop_clipboard",
                "description": if read_only { "读取系统剪贴板文本（只读模式仅支持 action: read）。" } else { "读取或写入系统剪贴板文本（action: read | write）。" },
                "parameters": {
                    "type": "object",
                    "properties": {
                        "action": { "type": "string", "enum": if read_only { json!(["read"]) } else { json!(["read", "write"]) } },
                        "text": { "type": "string" }
                    },
                    "required": ["action"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "use_pack",
                "description": "按需挂载清单中的能力包（如 browser_automation / desktop_takeover / git_worktree_squad），展开完整规则。",
                "parameters": {
                    "type": "object",
                    "properties": { "pack_id": { "type": "string" } },
                    "required": ["pack_id"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "drop_pack",
                "description": "卸载当前会话中不再需要的按需能力包，释放系统提示词空间。",
                "parameters": {
                    "type": "object",
                    "properties": { "pack_id": { "type": "string" } },
                    "required": ["pack_id"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "update_steps",
                "description": "向用户展示实时多步骤执行进度清单（XyzCode Live Checklist）。复杂任务分 3~8 步并在推进时实时更新状态。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "steps": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "title": { "type": "string" },
                                    "status": { "type": "string", "enum": ["pending", "in_progress", "done", "failed"] }
                                },
                                "required": ["title", "status"]
                            }
                        }
                    },
                    "required": ["steps"]
                }
            }
        }),
    ];

    if !read_only || allow_shell {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "mcp_call",
                "description": "调用已连接的外部 MCP Server 工具（先查看外部 MCP 清单或通过 use_pack(\"mcp:<id>\") 展开）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "server_id": { "type": "string" },
                        "tool_name": { "type": "string" },
                        "arguments": { "type": "object" }
                    },
                    "required": ["server_id", "tool_name"]
                }
            }
        }));
    }

    if !read_only {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "create_artifact",
                "description": "生成结构化 Markdown 文档产物（架构方案、分析报告、验收说明等），在对话中以可点击阅读的 Artifact 卡片呈现，避免长文本刷屏。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "filename": { "type": "string" },
                        "summary": { "type": "string" },
                        "content": { "type": "string" }
                    },
                    "required": ["title", "content"]
                }
            }
        }));
    }

    if allow_shell {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "run_shell",
                "description": "在密钥隔离沙盒中执行 Shell 命令（自动受高危红线、超时强杀与 ACI 错误压缩保护）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" },
                        "timeout_secs": { "type": "integer" }
                    },
                    "required": ["command"]
                }
            }
        }));
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "desktop_action",
                "description": "受护栏保护的电脑桌面交互（click 坐标点击 / type 文本输入 / hotkey 组合键，支持 dry_run 演练）。",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "action": { "type": "string", "enum": ["click", "type", "hotkey"] },
                        "x": { "type": "integer" },
                        "y": { "type": "integer" },
                        "text": { "type": "string" },
                        "keys": { "type": "string" },
                        "dry_run": { "type": "boolean" }
                    },
                    "required": ["action"]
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

pub fn execute_workspace_tool(
    cwd: &Path,
    name: &str,
    args: &Value,
    read_only: bool,
    allow_shell: bool,
    enforce_guardrails: bool,
    protect_existing_tests: bool,
) -> ToolRunOutcome {
    execute_workspace_tool_with_policy(
        cwd,
        name,
        args,
        read_only,
        allow_shell,
        enforce_guardrails,
        protect_existing_tests,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn execute_workspace_tool_with_policy(
    cwd: &Path,
    name: &str,
    args: &Value,
    read_only: bool,
    allow_shell: bool,
    enforce_guardrails: bool,
    protect_existing_tests: bool,
    allow_outside_workspace: bool,
) -> ToolRunOutcome {
    match name {
        "read_file" => fs::run_read_file_with_policy(cwd, args, allow_outside_workspace),
        "glob_files" => fs::run_glob_files_with_policy(cwd, args, allow_outside_workspace),
        "grep_files" => fs::run_grep_files_with_policy(cwd, args, allow_outside_workspace),
        "write_file" => fs::run_write_file_with_policy(cwd, args, read_only, protect_existing_tests, allow_outside_workspace),
        "edit_file" => fs::run_edit_file_with_policy(cwd, args, read_only, protect_existing_tests, allow_outside_workspace),
        "inspect_image" => vision::run_inspect_image(cwd, args),
        "browser_fetch" => browser::run_browser_fetch(args),
        "browser_inspect" => browser::run_browser_inspect(cwd, args),
        "browser_open" => browser::run_browser_open(args),
        "desktop_windows" => desktop::run_desktop_windows(),
        "desktop_screenshot" => desktop::run_desktop_screenshot(cwd, args),
        "desktop_clipboard" => {
            if read_only && args.get("action").and_then(|v| v.as_str()) == Some("write") {
                return err_outcome("当前只读边界禁止写入系统剪贴板。".into());
            }
            desktop::run_desktop_clipboard(args)
        }
        "desktop_action" => {
            if !allow_shell {
                return err_outcome("当前只读阶段禁止执行桌面交互操作。".into());
            }
            desktop::run_desktop_action(args, enforce_guardrails)
        }
        "run_shell" => {
            if !allow_shell {
                return err_outcome("当前阶段（如 Triage 只读隔离）禁止执行 Shell 命令。".into());
            }
            let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("").trim();
            if command.is_empty() {
                return err_outcome("command 不能为空".into());
            }
            let timeout = args
                .get("timeout_secs")
                .and_then(|v| v.as_u64())
                .unwrap_or(shell::DEFAULT_SHELL_TIMEOUT_SECS);
            shell::execute_sandboxed_shell_with_timeout(cwd, command, enforce_guardrails, timeout)
        }
        _ => err_outcome(format!("未知工具: {}", name)),
    }
}
