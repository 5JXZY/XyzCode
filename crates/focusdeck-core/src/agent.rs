//! Dual-Mode Pure-Rust Agent Engine:
//! 1. Native Streaming BYOK ReAct Loop (`reqwest` + `rustls`, zero OpenSSL, SSE streaming + tool calls + Token Fuse)
//! 2. External CLI Control-Plane Drivers (`dsh`, `codex`, `gemini`, `opencode`) — XyzCode native control-plane

use crate::capabilities::builtin_capability_packs;
use crate::mcp_client::{call_external_mcp_tool, load_external_mcp_servers};
use crate::modes::RoleModeDef;
use crate::secrets_vault::SecretsVault;
use crate::store::FocusStore;
use crate::tools::{
    confine_path, execute_sandboxed_shell_with_env, execute_workspace_tool,
    shell::DEFAULT_SHELL_TIMEOUT_SECS, workspace_tool_schemas, ImageAttachment,
};
use crate::worktree_env::allocate_worktree_port_slot;
use crate::types::{
    compute_weighted_tau, ArtifactRef, CliDriverInfo, PlanStep, ProviderConfig, ProviderKind,
    TokenLedger, ToolCallRecord, TurnMetrics,
};
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};

/// Shared HTTP/2 + TLS keep-alive client pool across all agent turns (eliminates 150-400ms TLS cold start per turn!).
/// Uses connect_timeout + per-chunk SSE idle timeout instead of a hard 120s total-stream timeout so long reasoning streams never truncate!
fn shared_agent_http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(15))
                .pool_idle_timeout(Duration::from_secs(90))
                .pool_max_idle_per_host(8)
                .tcp_nodelay(true)
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}
use std::time::{Duration, Instant};
use uuid::Uuid;

// ============================================================================
// External CLI Discovery & Execution (Passive health check)
// ============================================================================

pub fn discover_cli_drivers() -> Vec<CliDriverInfo> {
    let specs = [
        ("dsh", "DeepSeek Harness (dsh)", "dsh", "DeepSeek 官方 Harness CLI"),
        ("claude", "Claude Code CLI", "claude", "Anthropic 官方终端编码 Agent"),
        ("codex", "OpenAI Codex CLI", "codex", "OpenAI 官方终端编码 Agent"),
        ("gemini", "Google Gemini CLI", "gemini", "Google Gemini 终端编码 Agent"),
        ("opencode", "OpenCode CLI", "opencode", "开源多模型终端编码 Agent"),
    ];
    let finder = if cfg!(target_os = "windows") { "where.exe" } else { "which" };
    specs
        .iter()
        .map(|(id, name, cmd, tagline)| {
            let resolved = Command::new(finder)
                .arg(cmd)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| {
                    let lines: Vec<String> = String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty())
                        .collect();
                    // On Windows prefer .exe/.cmd over extensionless POSIX shims
                    lines
                        .iter()
                        .find(|l| {
                            let low = l.to_lowercase();
                            low.ends_with(".exe") || low.ends_with(".cmd") || low.ends_with(".bat")
                        })
                        .cloned()
                        .or_else(|| lines.into_iter().next())
                });
            CliDriverInfo {
                id: (*id).into(),
                name: (*name).into(),
                command: (*cmd).into(),
                installed: resolved.is_some(),
                resolved_path: resolved,
                tagline: (*tagline).into(),
            }
        })
        .collect()
}

pub fn run_external_cli(driver_id: &str, cwd: &Path, prompt: &str) -> Result<String, String> {
    let drivers = discover_cli_drivers();
    let Some(drv) = drivers.into_iter().find(|d| d.id == driver_id) else {
        return Err(format!("不支持的 CLI 驱动: {}", driver_id));
    };
    let Some(exe) = drv.resolved_path else {
        return Err(format!("本机未安装 {}，请改用内置 BYOK 模型", drv.command));
    };
    let args: Vec<&str> = match driver_id {
        "claude" => vec!["-p", prompt],
        "codex" => vec!["exec", prompt],
        "gemini" => vec!["-p", prompt],
        "opencode" => vec!["run", prompt],
        "dsh" => vec!["run", "--prompt", prompt],
        _ => vec![prompt],
    };
    let low_exe = exe.to_lowercase();
    let out = if cfg!(target_os = "windows") && (low_exe.ends_with(".cmd") || low_exe.ends_with(".bat")) {
        let mut cmd = Command::new("cmd.exe");
        cmd.arg("/C").arg(&exe).args(&args).current_dir(cwd);
        cmd.output()
    } else {
        Command::new(&exe).args(&args).current_dir(cwd).output()
    }
    .map_err(|e| format!("CLI 启动失败: {}", e))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if err.is_empty() {
            Err(format!("{} 退出码 {}", drv.command, out.status.code().unwrap_or(-1)))
        } else {
            Err(err)
        }
    }
}

/// Scans standard environment variables to 1-click import local API keys without manual copy-paste.
pub fn detect_env_provider_keys() -> Vec<(ProviderKind, &'static str, String)> {
    let candidates = [
        (ProviderKind::DeepSeek, "DEEPSEEK_API_KEY"),
        (ProviderKind::MiniMax, "MINIMAX_API_KEY"),
        (ProviderKind::Zhipu, "ZHIPU_API_KEY"),
        (ProviderKind::OpenAI, "OPENAI_API_KEY"),
        (ProviderKind::Gemini, "GEMINI_API_KEY"),
        (ProviderKind::OpenRouter, "OPENROUTER_API_KEY"),
        (ProviderKind::SiliconFlow, "SILICONFLOW_API_KEY"),
    ];
    let mut found = Vec::new();
    for (kind, var) in candidates {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim().to_string();
            if !trimmed.is_empty() {
                found.push((kind, var, trimmed));
            }
        }
    }
    found
}

// ============================================================================
// Native Pure-Rust Streaming BYOK ReAct Loop
// ============================================================================

pub struct ByokRequest {
    pub provider: ProviderConfig,
    pub model: String,
    pub reasoning_effort: Option<String>,
    pub cwd: std::path::PathBuf,
    pub system_prompt: String,
    pub history: Vec<(String, String)>, // (role, content)
    pub user_images: Vec<ImageAttachment>,
    pub read_only: bool,
    pub allow_shell: bool,
    pub allow_dispatch: bool,
    pub enforce_guardrails: bool,
    pub protect_existing_tests: bool,
    pub max_steps: usize,
    pub token_cap_tau: u64,
    /// Optional mid-flight Steer queue drained safely between tool rounds without aborting!
    pub steer_queue: Option<Arc<Mutex<Vec<String>>>>,
    /// Optional encrypted secrets vault for static least-privilege `$XYZ_SECRET_*` Shell injection.
    pub vault: Option<Arc<Mutex<SecretsVault>>>,
    /// Optional per-session mounted capability packs (`use_pack` / `drop_pack`).
    pub mounted_packs: Option<Arc<Mutex<BTreeSet<String>>>>,
    /// Live indicator for visible Desktop-Control Takeover Banner + emergency pause flag.
    pub desktop_active: Option<Arc<AtomicBool>>,
    pub desktop_paused: Option<Arc<AtomicBool>>,
    /// P1-5: Optional hard file-glob write restriction enforced by active Role Mode (e.g. Architect -> `*.md`).
    pub write_globs: Vec<String>,
    /// P0-1: Optional store reference for outbound `mcp_call` & `use_pack("mcp:<id>")`.
    pub mcp_store: Option<Arc<FocusStore>>,
    /// v2.1: Instant stream & tool-loop abort flag (explicit UI Stop button).
    pub cancel_flag: Option<Arc<AtomicBool>>,
    /// v2.1: Optional live reasoning stream sink (`delta/reasoning_content`) for XyzCode Thinking Drawer!
    pub reasoning_sink: Option<Arc<Mutex<String>>>,
    /// v2.2 XyzCode Output: Live streaming tool-call feed (running -> done in real time!).
    pub live_tool_calls: Option<Arc<Mutex<Vec<ToolCallRecord>>>>,
    /// v2.2 XyzCode Output: Live execution checklist updated by `update_steps`.
    pub live_steps: Option<Arc<Mutex<Vec<PlanStep>>>>,
}

#[derive(Debug, Clone)]
pub struct DispatchToolCall {
    pub title: String,
    pub prompt: String,
    pub acceptance_criteria: String,
    pub expected_files: Vec<String>,
}

pub struct ByokResult {
    pub ok: bool,
    pub content: String,
    pub reasoning_summary: Option<String>,
    pub cancelled: bool,
    pub tool_calls: Vec<ToolCallRecord>,
    pub plan_steps: Vec<PlanStep>,
    pub artifacts: Vec<ArtifactRef>,
    pub turn_metrics: TurnMetrics,
    pub dispatches: Vec<DispatchToolCall>,
    pub usage: TokenLedger,
    pub blocked_high_stakes: Option<String>,
    pub budget_fuse_tripped: bool,
    pub max_raw_tool_chars: usize,
    pub aci_chars_saved: u64,
    pub error: Option<String>,
}

impl ByokResult {
    fn failed(err: String) -> Self {
        Self {
            ok: false,
            content: String::new(),
            reasoning_summary: None,
            cancelled: false,
            tool_calls: vec![],
            plan_steps: vec![],
            artifacts: vec![],
            turn_metrics: TurnMetrics::default(),
            dispatches: vec![],
            usage: TokenLedger::default(),
            blocked_high_stakes: None,
            budget_fuse_tripped: false,
            max_raw_tool_chars: 0,
            aci_chars_saved: 0,
            error: Some(err),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cancelled_turn(
        final_text: String,
        final_reasoning: String,
        tool_calls: Vec<ToolCallRecord>,
        plan_steps: Vec<PlanStep>,
        artifacts: Vec<ArtifactRef>,
        turn_metrics: TurnMetrics,
        dispatches: Vec<DispatchToolCall>,
        usage: TokenLedger,
        max_raw_tool_chars: usize,
        aci_chars_saved: u64,
    ) -> Self {
        Self {
            ok: true,
            content: if final_text.is_empty() {
                "已手动停止生成。".into()
            } else {
                format!("{}\n\n[已由用户手动停止生成]", final_text)
            },
            reasoning_summary: (!final_reasoning.trim().is_empty()).then_some(final_reasoning),
            cancelled: true,
            tool_calls,
            plan_steps,
            artifacts,
            turn_metrics,
            dispatches,
            usage,
            blocked_high_stakes: None,
            budget_fuse_tripped: false,
            max_raw_tool_chars,
            aci_chars_saved,
            error: None,
        }
    }
}

/// Normalizes user-entered OpenAI-compatible Base URLs so common mistakes NEVER cause 404s:
/// - Trims whitespace & trailing slashes
/// - Strips accidental `/chat/completions`, `/completions`, or `/models` suffixes
/// - Auto-appends `/v1` for bare local Ollama hosts (`http://localhost:11434`)
pub fn normalize_openai_base_url(raw: &str) -> String {
    let mut s = raw.trim().trim_end_matches('/').to_string();
    for suffix in ["/chat/completions", "/completions", "/models"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim_end_matches('/').to_string();
        }
    }
    let low = s.to_ascii_lowercase();
    if (low == "http://localhost:11434" || low == "http://127.0.0.1:11434") && !low.ends_with("/v1") {
        s.push_str("/v1");
    }
    s
}

/// Sanitizes an LLM-proposed artifact filename into a guaranteed-safe `.md` basename
/// (blocks path traversal `..`, slashes, hidden dotfiles, and pure non-ASCII empties).
pub fn sanitize_artifact_filename(raw_name: &str) -> String {
    let stripped = raw_name.trim().trim_end_matches(".md").trim_end_matches(".MD");
    let cleaned: String = stripped
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '-' || c == '_');
    let base = if trimmed.is_empty() {
        format!("artifact_{}", &Uuid::new_v4().to_string()[..8])
    } else {
        trimmed.chars().take(64).collect()
    };
    format!("{}.md", base)
}

#[derive(Default)]
struct RawToolAcc {
    id: String,
    name: String,
    arguments: String,
}

pub async fn run_byok_agent<FDelta, FBeat>(
    req: ByokRequest,
    mut on_delta: FDelta,
    mut on_heartbeat: FBeat,
) -> ByokResult
where
    FDelta: FnMut(&str),
    FBeat: FnMut(&str),
{
    let client = match shared_agent_http_client() {
        Ok(c) => c,
        Err(e) => return ByokResult::failed(e),
    };

    let tools = workspace_tool_schemas(req.read_only, req.allow_shell, req.allow_dispatch);
    let mut messages: Vec<Value> = vec![json!({ "role": "system", "content": req.system_prompt })];
    let last_user_idx = req.history.iter().rposition(|(r, _)| r == "user");
    for (idx, (r, c)) in req.history.iter().enumerate() {
        if Some(idx) == last_user_idx && !req.user_images.is_empty() {
            let mut parts = vec![json!({ "type": "text", "text": c })];
            for img in &req.user_images {
                parts.push(json!({
                    "type": "image_url",
                    "image_url": { "url": img.data_uri }
                }));
            }
            messages.push(json!({ "role": r, "content": parts }));
        } else {
            messages.push(json!({ "role": r, "content": c }));
        }
    }

    let turn_started = Instant::now();
    let mut tool_records = Vec::new();
    let mut failure_streak = crate::hybrid_review::ToolFailureStreak::default();
    let mut plan_steps: Vec<PlanStep> = Vec::new();
    let mut artifacts: Vec<ArtifactRef> = Vec::new();
    let mut dispatches = Vec::new();
    let mut usage = TokenLedger::default();
    let mut final_text = String::new();
    let mut final_reasoning = String::new();
    let mut max_raw_tool_chars = 0usize;
    let mut aci_chars_saved = 0u64;

    let build_metrics = |u: &TokenLedger, hit_limit: bool| TurnMetrics {
        weighted_tau: u.weighted_tau,
        prompt_tokens: u.uncached_input + u.cache_read,
        cached_tokens: u.cache_read,
        completion_tokens: u.output,
        duration_ms: turn_started.elapsed().as_millis() as u64,
        hit_step_limit: hit_limit,
    };

    let endpoint = format!("{}/chat/completions", normalize_openai_base_url(&req.provider.base_url));
    let is_cancelled = || {
        req.cancel_flag
            .as_ref()
            .map(|f| f.load(Ordering::SeqCst))
            .unwrap_or(false)
    };

    let max_steps = req.max_steps.clamp(1, 60);
    for step in 0..max_steps {
        if is_cancelled() {
            return ByokResult::cancelled_turn(
                final_text,
                final_reasoning,
                tool_records,
                plan_steps,
                artifacts,
                build_metrics(&usage, false),
                dispatches,
                usage,
                max_raw_tool_chars,
                aci_chars_saved,
            );
        }
        on_heartbeat(&format!("推理中 ({} · Step {})", req.model, step + 1));

        let mut body = json!({
            "model": req.model,
            "messages": messages,
            "stream": true,
            "stream_options": { "include_usage": true }
        });
        if let Some(ref eff) = req.reasoning_effort {
            if !eff.trim().is_empty() {
                body["reasoning_effort"] = json!(eff.trim());
            }
        }
        if !tools.is_empty() {
            body["tools"] = json!(tools);
            body["tool_choice"] = json!("auto");
        }

        // XyzCode robustness + Inverted HTTP-400 Proxy Compat defense:
        // 1. Exponential backoff (800ms -> 2000ms -> 4000ms) on transient network/429/500/502/503/504 errors;
        // 2. On HTTP 400 with optional `stream_options`/`reasoning_effort`, auto-strip & retry once cleanly!
        let backoff_ms = [800u64, 2000, 4000];
        let mut resp_opt = None;
        let mut last_err = String::new();
        let mut stripped_compat = false;
        let mut attempt = 0usize;
        loop {
            if is_cancelled() {
                break;
            }
            let mut http_req = client.post(&endpoint).json(&body);
            if !req.provider.api_key.trim().is_empty() {
                http_req = http_req.bearer_auth(req.provider.api_key.trim());
            }
            match http_req.send().await {
                Ok(r) => {
                    let st = r.status().as_u16();
                    if r.status().is_success() {
                        resp_opt = Some(r);
                        break;
                    }
                    let err_txt = r.text().await.unwrap_or_default();
                    last_err = format!(
                        "模型接口 HTTP {}: {}",
                        st,
                        err_txt.chars().take(260).collect::<String>()
                    );
                    if st == 400 && !stripped_compat {
                        if let Some(obj) = body.as_object_mut() {
                            let had_opt = obj.remove("stream_options").is_some()
                                | obj.remove("reasoning_effort").is_some();
                            if had_opt {
                                stripped_compat = true;
                                on_heartbeat("上游不兼容扩展参数，自动降级标准协议重试...");
                                continue;
                            }
                        }
                    }
                    let retryable = matches!(st, 429 | 500 | 502 | 503 | 504);
                    if retryable && attempt < backoff_ms.len() {
                        on_heartbeat(&format!(
                            "上游 HTTP {} 抖动，{}ms 后第 {} 次重试...",
                            st,
                            backoff_ms[attempt],
                            attempt + 1
                        ));
                        tokio::time::sleep(Duration::from_millis(backoff_ms[attempt])).await;
                        attempt += 1;
                        continue;
                    }
                    break;
                }
                Err(e) => {
                    last_err = format!("网络请求失败: {}", e);
                    if attempt < backoff_ms.len() {
                        on_heartbeat(&format!(
                            "网络连接抖动，{}ms 后第 {} 次重试...",
                            backoff_ms[attempt],
                            attempt + 1
                        ));
                        tokio::time::sleep(Duration::from_millis(backoff_ms[attempt])).await;
                        attempt += 1;
                        continue;
                    }
                    break;
                }
            }
        }

        if is_cancelled() {
            return ByokResult::cancelled_turn(
                final_text,
                final_reasoning,
                tool_records,
                plan_steps,
                artifacts,
                build_metrics(&usage, false),
                dispatches,
                usage,
                max_raw_tool_chars,
                aci_chars_saved,
            );
        }

        let Some(resp) = resp_opt else {
            return ByokResult {
                ok: false,
                content: final_text,
                reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
                cancelled: false,
                tool_calls: tool_records,
                plan_steps,
                artifacts,
                turn_metrics: build_metrics(&usage, false),
                dispatches,
                usage,
                blocked_high_stakes: None,
                budget_fuse_tripped: false,
                max_raw_tool_chars,
                aci_chars_saved,
                error: Some(last_err),
            };
        };

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();

        let mut turn_text = String::new();
        let mut tool_acc: BTreeMap<usize, RawToolAcc> = BTreeMap::new();
        let mut prompt_tokens = 0u64;
        let mut cached_tokens = 0u64;
        let mut completion_tokens = 0u64;

        if content_type.contains("application/json") && !content_type.contains("event-stream") {
            let v: Value = resp.json().await.unwrap_or(Value::Null);
            if let Some(err_msg) = v
                .pointer("/error/message")
                .and_then(|x| x.as_str())
                .or_else(|| v.get("error").and_then(|x| x.as_str()))
            {
                return ByokResult {
                    ok: false,
                    content: final_text,
                    reasoning_summary: (!final_reasoning.trim().is_empty()).then_some(final_reasoning),
                    cancelled: false,
                    tool_calls: tool_records,
                    plan_steps,
                    artifacts,
                    turn_metrics: build_metrics(&usage, false),
                    dispatches,
                    usage,
                    blocked_high_stakes: None,
                    budget_fuse_tripped: false,
                    max_raw_tool_chars,
                    aci_chars_saved,
                    error: Some(format!("上游返回错误: {}", err_msg)),
                };
            }
            if let Some(rc) = v
                .pointer("/choices/0/message/reasoning_content")
                .or_else(|| v.pointer("/choices/0/message/reasoning"))
                .and_then(|x| x.as_str())
            {
                if !rc.is_empty() {
                    final_reasoning.push_str(rc);
                    if let Some(ref rs) = req.reasoning_sink {
                        if let Ok(mut s) = rs.lock() {
                            s.push_str(rc);
                        }
                    }
                }
            }
            if let Some(c) = v.pointer("/choices/0/message/content").and_then(|x| x.as_str()) {
                turn_text.push_str(c);
                on_delta(c);
            }
            if let Some(arr) = v.pointer("/choices/0/message/tool_calls").and_then(|x| x.as_array()) {
                for (i, tc) in arr.iter().enumerate() {
                    tool_acc.insert(
                        i,
                        RawToolAcc {
                            id: tc.get("id").and_then(|x| x.as_str()).unwrap_or("call_0").to_string(),
                            name: tc.pointer("/function/name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            arguments: tc.pointer("/function/arguments").and_then(|x| x.as_str()).unwrap_or("{}").to_string(),
                        },
                    );
                }
            }
            prompt_tokens = v.pointer("/usage/prompt_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
            cached_tokens = v
                .pointer("/usage/prompt_tokens_details/cached_tokens")
                .or_else(|| v.pointer("/usage/prompt_cache_hit_tokens"))
                .and_then(|x| x.as_u64())
                .unwrap_or(0);
            completion_tokens = v.pointer("/usage/completion_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        } else {
            let mut stream = resp.bytes_stream();
            let mut raw_buf: Vec<u8> = Vec::with_capacity(4096);
            let mut stream_err: Option<String> = None;
            let mut process_sse_line = |line: &str| {
                let line = line.trim();
                if !line.starts_with("data:") {
                    return;
                }
                let data = line[5..].trim();
                if data == "[DONE]" {
                    return;
                }
                let Ok(v) = serde_json::from_str::<Value>(data) else { return };
                if let Some(u) = v.get("usage").filter(|x| !x.is_null()) {
                    prompt_tokens = u.get("prompt_tokens").and_then(|x| x.as_u64()).unwrap_or(prompt_tokens);
                    cached_tokens = u
                        .pointer("/prompt_tokens_details/cached_tokens")
                        .or_else(|| u.get("prompt_cache_hit_tokens"))
                        .and_then(|x| x.as_u64())
                        .unwrap_or(cached_tokens);
                    completion_tokens = u.get("completion_tokens").and_then(|x| x.as_u64()).unwrap_or(completion_tokens);
                }
                if let Some(reason_txt) = v
                    .pointer("/choices/0/delta/reasoning_content")
                    .or_else(|| v.pointer("/choices/0/delta/reasoning"))
                    .and_then(|x| x.as_str())
                {
                    if !reason_txt.is_empty() {
                        if final_reasoning.len() < 12_000 {
                            final_reasoning.push_str(reason_txt);
                        }
                        if let Some(ref sink) = req.reasoning_sink {
                            if let Ok(mut s) = sink.lock() {
                                if s.len() < 12_000 {
                                    s.push_str(reason_txt);
                                }
                            }
                        }
                        on_heartbeat(&format!("深度思考中 ({} · Step {})", req.model, step + 1));
                    }
                }
                if let Some(delta_txt) = v.pointer("/choices/0/delta/content").and_then(|x| x.as_str()) {
                    turn_text.push_str(delta_txt);
                    on_delta(delta_txt);
                }
                if let Some(tcs) = v.pointer("/choices/0/delta/tool_calls").and_then(|x| x.as_array()) {
                    for tc in tcs {
                        let idx = tc.get("index").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                        let entry = tool_acc.entry(idx).or_insert_with(|| RawToolAcc {
                            id: format!("call_{}_{}", idx, &Uuid::new_v4().to_string()[..6]),
                            name: String::new(),
                            arguments: String::new(),
                        });
                        if let Some(id) = tc.get("id").and_then(|x| x.as_str()) {
                            if !id.is_empty() {
                                entry.id = id.to_string();
                            }
                        }
                        if let Some(n) = tc.pointer("/function/name").and_then(|x| x.as_str()) {
                            entry.name.push_str(n);
                        }
                        if let Some(a) = tc.pointer("/function/arguments").and_then(|x| x.as_str()) {
                            entry.arguments.push_str(a);
                        }
                    }
                }
            };
            // Frame SSE by raw `b'\n'` byte boundaries BEFORE UTF-8 decoding so multi-byte CJK chars split across TCP chunks never corrupt into `\u{FFFD}`!
            loop {
                if is_cancelled() {
                    break;
                }
                match tokio::time::timeout(Duration::from_secs(90), stream.next()).await {
                    Ok(Some(Ok(bytes))) => {
                        raw_buf.extend_from_slice(&bytes);
                        while let Some(nl) = raw_buf.iter().position(|&b| b == b'\n') {
                            let line_bytes: Vec<u8> = raw_buf.drain(..=nl).collect();
                            let line = String::from_utf8_lossy(&line_bytes);
                            process_sse_line(&line);
                        }
                    }
                    Ok(Some(Err(e))) => {
                        stream_err = Some(format!("SSE 流读取中断: {}", e));
                        break;
                    }
                    Ok(None) => break,
                    Err(_) => {
                        stream_err = Some("SSE 流超过 90 秒无新数据（空闲超时中断）".into());
                        break;
                    }
                }
            }
            if !raw_buf.is_empty() {
                let tail = String::from_utf8_lossy(&raw_buf);
                process_sse_line(&tail);
            }
            if let Some(se) = stream_err {
                if !is_cancelled() {
                    if !turn_text.is_empty() {
                        if !final_text.is_empty() {
                            final_text.push_str("\n\n");
                        }
                        final_text.push_str(&turn_text);
                    }
                    return ByokResult {
                        ok: false,
                        content: final_text,
                        reasoning_summary: (!final_reasoning.trim().is_empty()).then_some(final_reasoning),
                        cancelled: false,
                        tool_calls: tool_records,
                        plan_steps,
                        artifacts,
                        turn_metrics: build_metrics(&usage, false),
                        dispatches,
                        usage,
                        blocked_high_stakes: None,
                        budget_fuse_tripped: false,
                        max_raw_tool_chars,
                        aci_chars_saved,
                        error: Some(se),
                    };
                }
            }
        }

        if prompt_tokens == 0 && completion_tokens == 0 {
            prompt_tokens = 250;
            completion_tokens = (turn_text.len() as u64 / 3).max(20);
        }
        let uncached = prompt_tokens.saturating_sub(cached_tokens);
        usage.uncached_input += uncached;
        usage.cache_read += cached_tokens;
        usage.output += completion_tokens;
        usage.weighted_tau = compute_weighted_tau(usage.uncached_input, usage.cache_read, usage.output);
        usage.requests += 1;

        if !turn_text.is_empty() {
            if !final_text.is_empty() {
                final_text.push_str("\n\n");
            }
            final_text.push_str(&turn_text);
        }

        if is_cancelled() {
            return ByokResult::cancelled_turn(
                final_text,
                final_reasoning,
                tool_records,
                plan_steps,
                artifacts,
                build_metrics(&usage, false),
                dispatches,
                usage,
                max_raw_tool_chars,
                aci_chars_saved,
            );
        }

        // Per-Task Token Fuse circuit breaker (Honest Exit #2: Budget!)
        if req.token_cap_tau > 0 && usage.weighted_tau >= req.token_cap_tau {
            return ByokResult {
                ok: false,
                content: final_text,
                reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
                cancelled: false,
                tool_calls: tool_records,
                plan_steps,
                artifacts,
                turn_metrics: build_metrics(&usage, false),
                dispatches,
                usage,
                blocked_high_stakes: None,
                budget_fuse_tripped: true,
                max_raw_tool_chars,
                aci_chars_saved,
                error: Some("触发单任务 Token 保险丝熔断".into()),
            };
        }

        let calls: Vec<RawToolAcc> = tool_acc.into_values().filter(|c| !c.name.is_empty()).collect();
        if calls.is_empty() {
            return ByokResult {
                ok: true,
                content: if final_text.is_empty() { "已完成。".into() } else { final_text },
                reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
                cancelled: false,
                tool_calls: tool_records,
                plan_steps,
                artifacts,
                turn_metrics: build_metrics(&usage, false),
                dispatches,
                usage,
                blocked_high_stakes: None,
                budget_fuse_tripped: false,
                max_raw_tool_chars,
                aci_chars_saved,
                error: None,
            };
        }

        messages.push(json!({
            "role": "assistant",
            "content": turn_text,
            "tool_calls": calls.iter().map(|c| json!({
                "id": c.id,
                "type": "function",
                "function": { "name": c.name, "arguments": c.arguments }
            })).collect::<Vec<_>>()
        }));

        let mut pending_vision_images: Vec<(String, ImageAttachment)> = Vec::new();
        for tc in calls {
            if is_cancelled() {
                return ByokResult {
                    ok: true,
                    content: if final_text.is_empty() {
                        "已手动停止生成。".into()
                    } else {
                        format!("{}\n\n[已由用户手动停止生成]", final_text)
                    },
                    reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
                    cancelled: true,
                    tool_calls: tool_records,
                    plan_steps,
                    artifacts,
                    turn_metrics: build_metrics(&usage, false),
                    dispatches,
                    usage,
                    blocked_high_stakes: None,
                    budget_fuse_tripped: false,
                    max_raw_tool_chars,
                    aci_chars_saved,
                    error: None,
                };
            }
            let (parsed_args, _repaired_json) =
                crate::hybrid_review::parse_tool_args_resilient(&tc.arguments);
            let t0 = Instant::now();
            on_heartbeat(&format!("执行工具 {}", tc.name));

            // v2.2 XyzCode Output: push live "running" tool card so user watches every tool call in real time!
            let live_slot_id = tc.id.clone();
            if let Some(ref ltc) = req.live_tool_calls {
                if let Ok(mut list) = ltc.lock() {
                    list.push(ToolCallRecord {
                        id: live_slot_id.clone(),
                        name: tc.name.clone(),
                        args_summary: parsed_args.to_string().chars().take(120).collect(),
                        result_summary: "执行中…".into(),
                        status: "running".into(),
                        duration_ms: 0,
                        raw_output_chars: 0,
                        compressed_chars: 0,
                    });
                }
            }
            let sync_live_tool = |rec: &ToolCallRecord| {
                if let Some(ref ltc) = req.live_tool_calls {
                    if let Ok(mut list) = ltc.lock() {
                        if let Some(slot) = list.iter_mut().rev().find(|x| x.id == rec.id) {
                            *slot = rec.clone();
                        } else {
                            list.push(rec.clone());
                        }
                    }
                }
            };

            // v2.2 XyzCode Output: `update_steps` live execution checklist tool!
            if tc.name == "update_steps" {
                let mut next_steps = Vec::new();
                if let Some(arr) = parsed_args.get("steps").and_then(|v| v.as_array()) {
                    for s in arr.iter().take(12) {
                        let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
                        let status = s.get("status").and_then(|v| v.as_str()).unwrap_or("pending").trim();
                        if !title.is_empty() {
                            next_steps.push(PlanStep {
                                title: title.to_string(),
                                status: status.to_string(),
                            });
                        }
                    }
                }
                plan_steps = next_steps.clone();
                if let Some(ref ls) = req.live_steps {
                    if let Ok(mut s) = ls.lock() {
                        *s = next_steps;
                    }
                }
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: format!("{} 个执行步骤", plan_steps.len()),
                    result_summary: "已更新实时进度清单".into(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: 0,
                    compressed_chars: 0,
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": "OK: 已向用户更新进度清单。" }));
                continue;
            }

            // v2.2 XyzCode Output: `create_artifact` structured Markdown document card tool (guarded by read_only)!
            if tc.name == "create_artifact" {
                if req.read_only {
                    let msg = "只读边界拦截：当前处于只读模式，禁止调用 `create_artifact` 写入磁盘文档。";
                    let rec = ToolCallRecord {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args_summary: "read_only".into(),
                        result_summary: "只读边界拦截".into(),
                        status: "blocked".into(),
                        duration_ms: 0,
                        raw_output_chars: 0,
                        compressed_chars: 0,
                    };
                    sync_live_tool(&rec);
                    tool_records.push(rec);
                    messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": msg }));
                    continue;
                }
                let title = parsed_args.get("title").and_then(|v| v.as_str()).unwrap_or("文档产物").trim();
                let summary = parsed_args.get("summary").and_then(|v| v.as_str()).unwrap_or("点击阅读完整 Markdown 文档").trim();
                let content = parsed_args.get("content").and_then(|v| v.as_str()).unwrap_or("");
                let raw_name = parsed_args.get("filename").and_then(|v| v.as_str()).unwrap_or("");
                let fname = sanitize_artifact_filename(raw_name);
                let art_dir = req.cwd.join(".focusdeck-artifacts");
                let _ = std::fs::create_dir_all(&art_dir);
                let out_path = art_dir.join(&fname);
                let reply = match std::fs::write(&out_path, content) {
                    Ok(_) => {
                        let rel = format!(".focusdeck-artifacts/{}", fname);
                        artifacts.push(ArtifactRef {
                            title: title.to_string(),
                            path: rel.clone(),
                            summary: summary.chars().take(160).collect(),
                        });
                        format!("已生成结构化文档产物「{}」({})，已在对话中渲染 Artifact 卡片。", title, rel)
                    }
                    Err(e) => format!("写入文档产物失败: {}", e),
                };
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: title.to_string(),
                    result_summary: reply.clone(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: content.len(),
                    compressed_chars: content.len(),
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": reply }));
                continue;
            }

            if tc.name == "dispatch_background_task" && req.allow_dispatch {
                let d = DispatchToolCall {
                    title: parsed_args.get("title").and_then(|v| v.as_str()).unwrap_or("后台任务").to_string(),
                    prompt: parsed_args.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    acceptance_criteria: parsed_args
                        .get("acceptance_criteria")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    expected_files: parsed_args
                        .get("expected_files")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                };
                let title_copy = d.title.clone();
                dispatches.push(d);
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: title_copy.clone(),
                    result_summary: "已加入后台派单队列".into(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: 0,
                    compressed_chars: 0,
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": tc.id,
                    "content": format!("已排入后台隔离执行队列：「{}」", title_copy)
                }));
                continue;
            }

            if tc.name == "use_pack" {
                let pid = parsed_args.get("pack_id").and_then(|v| v.as_str()).unwrap_or("").trim();
                let reply = if let Some(def) = builtin_capability_packs().into_iter().find(|p| p.id == pid) {
                    if let Some(ref mp) = req.mounted_packs {
                        if let Ok(mut set) = mp.lock() {
                            set.insert(def.id.clone());
                        }
                    }
                    format!("已按需挂载能力包「{}」({})\n规则：{}", def.title, def.id, def.full_instructions)
                } else if let Some(mcp_id) = pid.strip_prefix("mcp:") {
                    if let Some(ref st) = req.mcp_store {
                        if let Some(srv) = load_external_mcp_servers(st).into_iter().find(|s| s.id == mcp_id) {
                            if let Some(ref mp) = req.mounted_packs {
                                if let Ok(mut set) = mp.lock() {
                                    set.insert(pid.to_string());
                                }
                            }
                            let tlist: Vec<String> = srv
                                .cached_tools
                                .iter()
                                .map(|t| format!("- `{}`: {}", t.name, t.description))
                                .collect();
                            format!(
                                "已按需挂载外部 MCP 服务「{}」(server_id=\"{}\")，可调用 `mcp_call`：\n{}",
                                srv.name,
                                srv.id,
                                if tlist.is_empty() { "(尚未探测工具列表)".into() } else { tlist.join("\n") }
                            )
                        } else {
                            format!("未找到外部 MCP 服务 `{}`", mcp_id)
                        }
                    } else {
                        format!("当前上下文未挂载外部 MCP 存储 `{}`", pid)
                    }
                } else {
                    format!("未找到能力包 `{}`", pid)
                };
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: pid.to_string(),
                    result_summary: "按需挂载能力包".into(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: reply.len(),
                    compressed_chars: reply.len(),
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": reply }));
                continue;
            }

            if tc.name == "mcp_call" {
                if req.read_only && !req.allow_shell {
                    let msg = "只读边界拦截：当前只读无 Shell 模式禁止调用外部 `mcp_call`。";
                    let rec = ToolCallRecord {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args_summary: "read_only".into(),
                        result_summary: "只读边界拦截".into(),
                        status: "blocked".into(),
                        duration_ms: 0,
                        raw_output_chars: 0,
                        compressed_chars: 0,
                    };
                    sync_live_tool(&rec);
                    tool_records.push(rec);
                    messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": msg }));
                    continue;
                }
                let sid = parsed_args.get("server_id").and_then(|v| v.as_str()).unwrap_or("").trim();
                let tname = parsed_args.get("tool_name").and_then(|v| v.as_str()).unwrap_or("").trim();
                let margs = parsed_args.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let res = if let Some(ref st) = req.mcp_store {
                    call_external_mcp_tool(st, sid, tname, margs, req.vault.as_ref())
                } else {
                    Err("当前会话未启用外部 MCP Client 存储".into())
                };
                let (ok_flag, content) = match res {
                    Ok(txt) => (true, txt),
                    Err(e) => (false, format!("MCP 调用失败: {}", e)),
                };
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: format!("mcp:{}/{}", sid, tname),
                    args_summary: tname.to_string(),
                    result_summary: if ok_flag { "MCP 调用成功".into() } else { "MCP 调用失败".into() },
                    status: if ok_flag { "done".into() } else { "error".into() },
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: content.len(),
                    compressed_chars: content.len(),
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": content }));
                continue;
            }

            // P1-5: Deterministic Role Mode File-Glob Hard Write Lock (reuses `RoleModeDef::check_file_write_allowed`!)
            if matches!(tc.name.as_str(), "write_file" | "edit_file") && !req.write_globs.is_empty() {
                let raw_p = parsed_args.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
                let rel_p = match confine_path(&req.cwd, raw_p) {
                    Ok((_, rel)) => rel,
                    Err(err_msg) => {
                        let rec = ToolCallRecord {
                            id: tc.id.clone(),
                            name: tc.name.clone(),
                            args_summary: raw_p.to_string(),
                            result_summary: "路径越界拦截".into(),
                            status: "blocked".into(),
                            duration_ms: 0,
                            raw_output_chars: 0,
                            compressed_chars: 0,
                        };
                        sync_live_tool(&rec);
                        tool_records.push(rec);
                        messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": err_msg }));
                        continue;
                    }
                };
                let guard_mode = RoleModeDef {
                    id: "active".into(),
                    name: "当前角色".into(),
                    short_tag: "Role".into(),
                    tagline: String::new(),
                    read_only: req.read_only,
                    allow_shell: req.allow_shell,
                    allow_dispatch: req.allow_dispatch,
                    write_globs: req.write_globs.clone(),
                    system_directive: String::new(),
                    builtin: true,
                };
                if let Err(msg) = guard_mode.check_file_write_allowed(&rel_p) {
                    let rec = ToolCallRecord {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args_summary: rel_p,
                        result_summary: "角色模式 Glob 拦截".into(),
                        status: "blocked".into(),
                        duration_ms: 0,
                        raw_output_chars: 0,
                        compressed_chars: 0,
                    };
                    sync_live_tool(&rec);
                    tool_records.push(rec);
                    messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": msg }));
                    continue;
                }
            }

            if tc.name == "drop_pack" {
                let pid = parsed_args.get("pack_id").and_then(|v| v.as_str()).unwrap_or("").trim();
                if let Some(ref mp) = req.mounted_packs {
                    if let Ok(mut set) = mp.lock() {
                        set.remove(pid);
                    }
                }
                let rec = ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: pid.to_string(),
                    result_summary: "已卸载能力包".into(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: 0,
                    compressed_chars: 0,
                };
                sync_live_tool(&rec);
                tool_records.push(rec);
                messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": format!("已卸载能力包 `{}`，已释放上下文空间。", pid) }));
                continue;
            }

            let is_desktop_tool = matches!(tc.name.as_str(), "desktop_action" | "desktop_screenshot");
            if is_desktop_tool {
                if let Some(ref paused) = req.desktop_paused {
                    if paused.load(Ordering::SeqCst) {
                        let msg = "用户已点击「暂停桌面接管」，已安全中止本次桌面工具调用。";
                        let rec = ToolCallRecord {
                            id: tc.id.clone(),
                            name: tc.name.clone(),
                            args_summary: "desktop_paused".into(),
                            result_summary: "用户已暂停接管".into(),
                            status: "blocked".into(),
                            duration_ms: 0,
                            raw_output_chars: 0,
                            compressed_chars: 0,
                        };
                        sync_live_tool(&rec);
                        tool_records.push(rec);
                        messages.push(json!({ "role": "tool", "tool_call_id": tc.id, "content": msg }));
                        continue;
                    }
                }
                if let Some(ref act) = req.desktop_active {
                    act.store(true, Ordering::SeqCst);
                }
            }

            let out = if tc.name == "run_shell" && req.allow_shell {
                let command = parsed_args.get("command").and_then(|v| v.as_str()).unwrap_or("").trim();
                if command.is_empty() {
                    execute_workspace_tool(
                        &req.cwd,
                        &tc.name,
                        &parsed_args,
                        req.read_only,
                        req.allow_shell,
                        req.enforce_guardrails,
                        req.protect_existing_tests,
                    )
                } else {
                    let timeout = parsed_args
                        .get("timeout_secs")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(DEFAULT_SHELL_TIMEOUT_SECS);
                    let secret_env = req
                        .vault
                        .as_ref()
                        .and_then(|v| v.lock().ok())
                        .map(|v| v.resolve_referenced_for_shell(command))
                        .unwrap_or_default();
                    // P0-3: Inject deterministic worktree port deconfliction vars as non-secret `extra_env`
                    // so `3000`/`5173`/`8080` in shell stdout are NEVER corrupted into `[REDACTED:PORT]`!
                    let cwd_str = req.cwd.to_string_lossy();
                    let is_primary = !cwd_str.contains(".focusdeck-worktrees");
                    let port_alloc = allocate_worktree_port_slot(&cwd_str, is_primary);
                    let extra_env: std::collections::HashMap<String, String> =
                        port_alloc.to_env_map().into_iter().collect();
                    execute_sandboxed_shell_with_env(
                        &req.cwd,
                        command,
                        req.enforce_guardrails,
                        timeout,
                        &extra_env,
                        &secret_env,
                    )
                }
            } else {
                execute_workspace_tool(
                    &req.cwd,
                    &tc.name,
                    &parsed_args,
                    req.read_only,
                    req.allow_shell,
                    req.enforce_guardrails,
                    req.protect_existing_tests,
                )
            };

            if is_desktop_tool {
                if let Some(ref act) = req.desktop_active {
                    act.store(false, Ordering::SeqCst);
                }
            }
            max_raw_tool_chars = max_raw_tool_chars.max(out.raw_chars);
            if out.raw_chars > out.compressed_chars {
                aci_chars_saved += (out.raw_chars - out.compressed_chars) as u64;
            }

            let status_str = if out.blocked_high_stakes.is_some() {
                "blocked"
            } else if out.ok {
                "done"
            } else {
                "error"
            };
            let rec = ToolCallRecord {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args_summary: parsed_args.to_string().chars().take(160).collect(),
                result_summary: if out.output_for_model.is_empty() {
                    out.summary.clone()
                } else {
                    format!("{} | {}", out.summary, out.output_for_model.chars().take(200).collect::<String>())
                },
                status: status_str.into(),
                duration_ms: t0.elapsed().as_millis() as u64,
                raw_output_chars: out.raw_chars,
                compressed_chars: out.compressed_chars,
            };
            sync_live_tool(&rec);
            tool_records.push(rec);

            if let Some(blocked) = out.blocked_high_stakes {
                return ByokResult {
                    ok: false,
                    content: final_text,
                    reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
                    cancelled: false,
                    tool_calls: tool_records,
                    plan_steps,
                    artifacts,
                    turn_metrics: build_metrics(&usage, false),
                    dispatches,
                    usage,
                    blocked_high_stakes: Some(blocked),
                    budget_fuse_tripped: false,
                    max_raw_tool_chars,
                    aci_chars_saved,
                    error: Some("高危红线拦截".into()),
                };
            }

            let model_tool_output = if out.ok {
                failure_streak.record_success(&tc.name);
                out.output_for_model
            } else {
                match failure_streak.record_failure(&tc.name, &out.output_for_model) {
                    crate::hybrid_review::ToolFailureEscalation::PlainRetry(m)
                    | crate::hybrid_review::ToolFailureEscalation::ExplicitWarn(m)
                    | crate::hybrid_review::ToolFailureEscalation::GracefulSkip(m) => m,
                }
            };

            messages.push(json!({
                "role": "tool",
                "tool_call_id": tc.id,
                "content": model_tool_output
            }));

            // Defer multimodal images until ALL `role: "tool"` messages for this assistant turn are appended
            // (OpenAI protocol strictly forbids interleaving `role: "user"` between `role: "tool"` replies!).
            for img in out.attached_images {
                pending_vision_images.push((tc.name.clone(), img));
            }
        }

        if !pending_vision_images.is_empty() {
            let tool_names: Vec<String> = pending_vision_images
                .iter()
                .map(|(n, _)| n.clone())
                .collect();
            let mut parts = vec![json!({
                "type": "text",
                "text": format!("[视觉工具 {} 返回图像，请直接基于以下画面内容进行分析]", tool_names.join(", "))
            })];
            for (_, img) in pending_vision_images {
                parts.push(json!({
                    "type": "image_url",
                    "image_url": { "url": img.data_uri }
                }));
            }
            messages.push(json!({ "role": "user", "content": parts }));
        }

        // Mid-Flight Enter-Steer Injection: drain any live user steering directives queued while running!
        if let Some(ref sq) = req.steer_queue {
            let drained: Vec<String> = sq
                .lock()
                .map(|mut q| std::mem::take(&mut *q))
                .unwrap_or_default();
            if !drained.is_empty() {
                let steer_block = format!(
                    "[用户中途插话纠偏 (Enter-Steer) — 请在不丢弃已完成进度的前提下立即按以下最新指令调整后续动作]\n{}",
                    drained
                        .iter()
                        .enumerate()
                        .map(|(i, s)| format!("{}. {}", i + 1, s))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                on_heartbeat("收到中途纠偏 (Steer)，正在调整方向…");
                messages.push(json!({ "role": "user", "content": steer_block }));
            }
        }
    }

    let limit_content = if final_text.is_empty() {
        format!(
            "> [!NOTE] 已达当前步数上限（{} 步），点击下方「▸ 继续」可无缝接着推进剩余步骤。",
            max_steps
        )
    } else {
        format!(
            "{}\n\n> [!NOTE] 已达当前步数上限（{} 步），点击下方「▸ 继续」可无缝接着推进剩余步骤。",
            final_text, max_steps
        )
    };
    ByokResult {
        ok: true,
        content: limit_content,
        reasoning_summary: (!final_reasoning.trim().is_empty()).then(|| final_reasoning),
        cancelled: false,
        tool_calls: tool_records,
        plan_steps,
        artifacts,
        turn_metrics: build_metrics(&usage, true),
        dispatches,
        usage,
        blocked_high_stakes: None,
        budget_fuse_tripped: false,
        max_raw_tool_chars,
        aci_chars_saved,
        error: None,
    }
}

pub async fn test_provider_connectivity(p: &ProviderConfig) -> Result<String, String> {
    let t0 = Instant::now();
    let client = shared_agent_http_client()?;
    let url = format!("{}/chat/completions", normalize_openai_base_url(&p.base_url));
    let model = if p.fast_model.is_empty() { &p.default_model } else { &p.fast_model };
    let mut req = client
        .post(&url)
        .timeout(Duration::from_secs(15))
        .json(&json!({
        "model": model,
        "messages": [{ "role": "user", "content": "Reply OK" }],
        "max_tokens": 8,
        "stream": false
    }));
    if !p.api_key.trim().is_empty() {
        req = req.bearer_auth(p.api_key.trim());
    }
    let resp = req.send().await.map_err(|e| format!("连接失败: {}", e))?;
    let ms = t0.elapsed().as_millis();
    if resp.status().is_success() {
        Ok(format!("{} · {}ms", model, ms))
    } else {
        let code = resp.status().as_u16();
        let body = resp.text().await.unwrap_or_default();
        Err(format!("HTTP {}: {}", code, body.chars().take(160).collect::<String>()))
    }
}

/// Fetches live model IDs from any OpenAI-compatible `GET {base_url}/models` endpoint (DeepSeek/OpenAI/MiniMax/Ollama/OpenRouter/vLLM).
pub async fn fetch_provider_models(base_url: &str, api_key: &str) -> Result<Vec<String>, String> {
    let base = normalize_openai_base_url(base_url);
    if base.is_empty() {
        return Err("Base URL 不能为空".into());
    }
    let client = shared_agent_http_client()?;
    let url = format!("{}/models", base);
    let mut req = client.get(&url).timeout(Duration::from_secs(12));
    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }
    let resp = req.send().await.map_err(|e| format!("拉取模型列表失败: {}", e))?;
    if !resp.status().is_success() {
        let code = resp.status().as_u16();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("GET /models HTTP {}: {}", code, body.chars().take(160).collect::<String>()));
    }
    let v: Value = resp.json().await.map_err(|e| format!("解析 /models JSON 失败: {}", e))?;
    let mut ids: Vec<String> = Vec::new();
    if let Some(arr) = v.get("data").and_then(|x| x.as_array()) {
        for item in arr {
            if let Some(id) = item.get("id").and_then(|x| x.as_str()) {
                if !id.trim().is_empty() {
                    ids.push(id.trim().to_string());
                }
            }
        }
    } else if let Some(arr) = v.get("models").and_then(|x| x.as_array()) {
        for item in arr {
            if let Some(id) = item.get("name").or_else(|| item.get("id")).and_then(|x| x.as_str()) {
                if !id.trim().is_empty() {
                    ids.push(id.trim().to_string());
                }
            }
        }
    }
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        Err("端点返回成功但未解析到模型 ID".into())
    } else {
        Ok(ids)
    }
}
