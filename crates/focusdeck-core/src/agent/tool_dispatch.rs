//! Tool Argument Normalization, Guardrails & Async-Safe (`spawn_blocking`) Tool Dispatcher.

use super::http_sse::RawToolAcc;
use super::{sanitize_artifact_filename, AgentTurnState, ByokRequest, DispatchToolCall};
use crate::capabilities::builtin_capability_packs;
use crate::mcp_client::{call_external_mcp_tool, load_external_mcp_servers};
use crate::modes::RoleModeDef;
use crate::tools::{
    confine_path, execute_sandboxed_shell_with_env, execute_workspace_tool_with_policy,
    shell::DEFAULT_SHELL_TIMEOUT_SECS, ImageAttachment,
};
use crate::types::{ArtifactRef, PlanStep, ToolCallRecord};
use crate::worktree_env::allocate_worktree_port_slot;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::Instant;

#[derive(Debug, Clone)]
pub(super) struct PreparedToolCall {
    pub id: String,
    pub name: String,
    pub parsed_args: Value,
    pub normalized_args_json: String,
    pub parse_failed: bool,
}

/// Normalizes raw streamed tool arguments so:
/// 1. Empty `""` or repaired JSON is always emitted as valid JSON into `assistant.tool_calls` (prevents HTTP 400).
/// 2. Corrupted/truncated non-empty JSON sets `parse_failed = true` so mutating tools refuse blind `{}` execution.
pub(super) fn prepare_tool_calls(calls: Vec<RawToolAcc>) -> Vec<PreparedToolCall> {
    calls
        .into_iter()
        .map(|tc| {
            let trimmed = tc.arguments.trim();
            if trimmed.is_empty() {
                return PreparedToolCall {
                    id: tc.id,
                    name: tc.name,
                    parsed_args: json!({}),
                    normalized_args_json: "{}".into(),
                    parse_failed: false,
                };
            }
            let raw_valid = serde_json::from_str::<Value>(trimmed).is_ok();
            let (parsed_args, repaired) = crate::hybrid_review::parse_tool_args_resilient(trimmed);
            let parse_failed = !raw_valid && !repaired;
            let normalized_args_json = if parse_failed {
                "{}".into()
            } else {
                serde_json::to_string(&parsed_args).unwrap_or_else(|_| "{}".into())
            };
            PreparedToolCall {
                id: tc.id,
                name: tc.name,
                parsed_args,
                normalized_args_json,
                parse_failed,
            }
        })
        .collect()
}

pub(super) enum ToolDispatchSignal {
    Continue,
    BlockedHighStakes(String),
}

fn push_live_running_slot(req: &ByokRequest, tc: &PreparedToolCall) {
    if let Some(ref ltc) = req.live_tool_calls {
        if let Ok(mut list) = ltc.lock() {
            list.push(ToolCallRecord {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args_summary: tc.parsed_args.to_string().chars().take(120).collect(),
                result_summary: "执行中…".into(),
                status: "running".into(),
                duration_ms: 0,
                raw_output_chars: 0,
                compressed_chars: 0,
            });
        }
    }
}

fn handle_update_steps(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    t0: Instant,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
) {
    let mut next_steps = Vec::new();
    if let Some(arr) = tc.parsed_args.get("steps").and_then(|v| v.as_array()) {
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
    if next_steps.is_empty() {
        let msg = "参数错误：`update_steps` 需要非空 `steps` 数组（每项含非空 `title`），已保留现有进度清单未清空。";
        state.record_tool(
            req.live_tool_calls.as_ref(),
            messages,
            ToolCallRecord {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args_summary: "empty_steps".into(),
                result_summary: "参数校验失败".into(),
                status: "error".into(),
                duration_ms: t0.elapsed().as_millis() as u64,
                raw_output_chars: 0,
                compressed_chars: 0,
            },
            msg.into(),
        );
        return;
    }
    state.plan_steps = next_steps.clone();
    if let Some(ref ls) = req.live_steps {
        if let Ok(mut s) = ls.lock() {
            *s = next_steps;
        }
    }
    state.record_tool(
        req.live_tool_calls.as_ref(),
        messages,
        ToolCallRecord {
            id: tc.id.clone(),
            name: tc.name.clone(),
            args_summary: format!("{} 个执行步骤", state.plan_steps.len()),
            result_summary: "已更新实时进度清单".into(),
            status: "done".into(),
            duration_ms: t0.elapsed().as_millis() as u64,
            raw_output_chars: 0,
            compressed_chars: 0,
        },
        "OK: 已向用户更新进度清单。".into(),
    );
}

fn handle_create_artifact(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    t0: Instant,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
) {
    if req.read_only {
        let msg = "只读边界拦截：当前处于只读模式，禁止调用 `create_artifact` 写入磁盘文档。";
        state.record_blocked(req.live_tool_calls.as_ref(), messages, tc, "read_only", "只读边界拦截", msg);
        return;
    }
    let title = tc.parsed_args.get("title").and_then(|v| v.as_str()).unwrap_or("文档产物").trim();
    let summary = tc.parsed_args.get("summary").and_then(|v| v.as_str()).unwrap_or("点击阅读完整 Markdown 文档").trim();
    let content = tc.parsed_args.get("content").and_then(|v| v.as_str()).unwrap_or("");
    let raw_name = tc.parsed_args.get("filename").and_then(|v| v.as_str()).unwrap_or("");
    let fname = sanitize_artifact_filename(raw_name);
    let art_dir = req.cwd.join(".focusdeck-artifacts");
    let write_res = std::fs::create_dir_all(&art_dir).and_then(|_| std::fs::write(art_dir.join(&fname), content));
    let (ok_flag, reply) = match write_res {
        Ok(_) => {
            let rel = format!(".focusdeck-artifacts/{}", fname);
            state.artifacts.push(ArtifactRef {
                title: title.to_string(),
                path: rel.clone(),
                summary: summary.chars().take(160).collect(),
            });
            (
                true,
                format!("已生成结构化文档产物「{}」({})，已在对话中渲染 Artifact 卡片。", title, rel),
            )
        }
        Err(e) => (false, format!("写入文档产物失败: {}", e)),
    };
    state.record_tool(
        req.live_tool_calls.as_ref(),
        messages,
        ToolCallRecord {
            id: tc.id.clone(),
            name: tc.name.clone(),
            args_summary: title.to_string(),
            result_summary: reply.clone(),
            status: if ok_flag { "done".into() } else { "error".into() },
            duration_ms: t0.elapsed().as_millis() as u64,
            raw_output_chars: content.len(),
            compressed_chars: content.len(),
        },
        reply,
    );
}

fn handle_use_or_drop_pack(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    t0: Instant,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
) {
    let pid = tc.parsed_args.get("pack_id").and_then(|v| v.as_str()).unwrap_or("").trim();
    if tc.name == "drop_pack" {
        if let Some(ref mp) = req.mounted_packs {
            if let Ok(mut set) = mp.lock() {
                set.remove(pid);
            }
        }
        state.record_tool(
            req.live_tool_calls.as_ref(),
            messages,
            ToolCallRecord {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args_summary: pid.to_string(),
                result_summary: "已卸载能力包".into(),
                status: "done".into(),
                duration_ms: t0.elapsed().as_millis() as u64,
                raw_output_chars: 0,
                compressed_chars: 0,
            },
            format!("已卸载能力包 `{}`，已释放上下文空间。", pid),
        );
        return;
    }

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
    state.record_tool(
        req.live_tool_calls.as_ref(),
        messages,
        ToolCallRecord {
            id: tc.id.clone(),
            name: tc.name.clone(),
            args_summary: pid.to_string(),
            result_summary: "按需挂载能力包".into(),
            status: "done".into(),
            duration_ms: t0.elapsed().as_millis() as u64,
            raw_output_chars: reply.len(),
            compressed_chars: reply.len(),
        },
        reply,
    );
}

async fn handle_mcp_call(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    t0: Instant,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
) {
    if req.read_only && !req.allow_shell {
        let msg = "只读边界拦截：当前只读无 Shell 模式禁止调用外部 `mcp_call`。";
        state.record_blocked(req.live_tool_calls.as_ref(), messages, tc, "read_only", "只读边界拦截", msg);
        return;
    }
    let sid = tc.parsed_args.get("server_id").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let tname = tc.parsed_args.get("tool_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let margs = tc.parsed_args.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let res = if let Some(ref st) = req.mcp_store {
        let st_clone = st.clone();
        let vault_clone = req.vault.clone();
        let sid_c = sid.clone();
        let tname_c = tname.clone();
        tokio::task::spawn_blocking(move || {
            call_external_mcp_tool(&st_clone, &sid_c, &tname_c, margs, vault_clone.as_ref())
        })
        .await
        .unwrap_or_else(|e| Err(format!("MCP 调用线程异常: {}", e)))
    } else {
        Err("当前会话未启用外部 MCP Client 存储".into())
    };
    let (ok_flag, content) = match res {
        Ok(txt) => (true, txt),
        Err(e) => (false, format!("MCP 调用失败: {}", e)),
    };
    state.record_tool(
        req.live_tool_calls.as_ref(),
        messages,
        ToolCallRecord {
            id: tc.id.clone(),
            name: format!("mcp:{}/{}", sid, tname),
            args_summary: tname,
            result_summary: if ok_flag { "MCP 调用成功".into() } else { "MCP 调用失败".into() },
            status: if ok_flag { "done".into() } else { "error".into() },
            duration_ms: t0.elapsed().as_millis() as u64,
            raw_output_chars: content.len(),
            compressed_chars: content.len(),
        },
        content,
    );
}

fn check_role_write_glob_guard(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
) -> bool {
    if !matches!(tc.name.as_str(), "write_file" | "edit_file") || req.write_globs.is_empty() {
        return true;
    }
    let raw_p = tc.parsed_args.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
    let rel_p = match confine_path(&req.cwd, raw_p) {
        Ok((_, rel)) => rel,
        Err(err_msg) => {
            state.record_blocked(req.live_tool_calls.as_ref(), messages, tc, raw_p, "路径越界拦截", &err_msg);
            return false;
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
        state.record_blocked(req.live_tool_calls.as_ref(), messages, tc, &rel_p, "角色模式 Glob 拦截", &msg);
        return false;
    }
    true
}

pub(super) async fn dispatch_single_tool<FBeat>(
    req: &ByokRequest,
    tc: &PreparedToolCall,
    state: &mut AgentTurnState,
    messages: &mut Vec<Value>,
    pending_vision_images: &mut Vec<(String, ImageAttachment)>,
    on_heartbeat: &mut FBeat,
) -> ToolDispatchSignal
where
    FBeat: FnMut(&str),
{
    let t0 = Instant::now();
    on_heartbeat(&format!("执行工具 {}", tc.name));
    push_live_running_slot(req, tc);

    if tc.parse_failed {
        let msg = format!(
            "工具 `{}` 入参 JSON 损坏或截断，无法解析；请重新输出完整合法的 JSON 参数后再调用。",
            tc.name
        );
        state.record_tool(
            req.live_tool_calls.as_ref(),
            messages,
            ToolCallRecord {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args_summary: "invalid_json".into(),
                result_summary: "入参 JSON 损坏".into(),
                status: "error".into(),
                duration_ms: t0.elapsed().as_millis() as u64,
                raw_output_chars: 0,
                compressed_chars: 0,
            },
            msg,
        );
        return ToolDispatchSignal::Continue;
    }

    match tc.name.as_str() {
        "update_steps" => {
            handle_update_steps(req, tc, t0, state, messages);
            return ToolDispatchSignal::Continue;
        }
        "create_artifact" => {
            handle_create_artifact(req, tc, t0, state, messages);
            return ToolDispatchSignal::Continue;
        }
        "dispatch_background_task" if req.allow_dispatch => {
            let d = DispatchToolCall {
                title: tc.parsed_args.get("title").and_then(|v| v.as_str()).unwrap_or("后台任务").to_string(),
                prompt: tc.parsed_args.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                acceptance_criteria: tc
                    .parsed_args
                    .get("acceptance_criteria")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                expected_files: tc
                    .parsed_args
                    .get("expected_files")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default(),
            };
            let title_copy = d.title.clone();
            state.dispatches.push(d);
            state.record_tool(
                req.live_tool_calls.as_ref(),
                messages,
                ToolCallRecord {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    args_summary: title_copy.clone(),
                    result_summary: "已加入后台派单队列".into(),
                    status: "done".into(),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    raw_output_chars: 0,
                    compressed_chars: 0,
                },
                format!("已排入后台隔离执行队列：「{}」", title_copy),
            );
            return ToolDispatchSignal::Continue;
        }
        "use_pack" | "drop_pack" => {
            handle_use_or_drop_pack(req, tc, t0, state, messages);
            return ToolDispatchSignal::Continue;
        }
        "mcp_call" => {
            handle_mcp_call(req, tc, t0, state, messages).await;
            return ToolDispatchSignal::Continue;
        }
        _ => {}
    }

    if !check_role_write_glob_guard(req, tc, state, messages) {
        return ToolDispatchSignal::Continue;
    }

    let is_desktop_tool = matches!(tc.name.as_str(), "desktop_action" | "desktop_screenshot");
    if is_desktop_tool {
        if req.desktop_paused.as_ref().map(|p| p.load(Ordering::SeqCst)).unwrap_or(false) {
            let msg = "用户已点击「暂停桌面接管」，已安全中止本次桌面工具调用。";
            state.record_blocked(req.live_tool_calls.as_ref(), messages, tc, "desktop_paused", "用户已暂停接管", msg);
            return ToolDispatchSignal::Continue;
        }
        if let Some(ref act) = req.desktop_active {
            act.store(true, Ordering::SeqCst);
        }
    }

    // Offload synchronous FS/Shell/Browser/Desktop tool execution onto Tokio's blocking pool
    // so long shell commands NEVER starve the async gateway or other concurrent tasks!
    let cwd = req.cwd.clone();
    let tool_name = tc.name.clone();
    let parsed_args = tc.parsed_args.clone();
    let read_only = req.read_only;
    let allow_shell = req.allow_shell;
    let enforce_guardrails = req.enforce_guardrails;
    let protect_existing_tests = req.protect_existing_tests;
    let allow_outside_workspace = req.allow_outside_workspace;
    let vault = req.vault.clone();

    let out = tokio::task::spawn_blocking(move || {
        if tool_name == "run_shell" && allow_shell {
            let command = parsed_args.get("command").and_then(|v| v.as_str()).unwrap_or("").trim();
            if !command.is_empty() {
                let timeout = parsed_args
                    .get("timeout_secs")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(DEFAULT_SHELL_TIMEOUT_SECS);
                let secret_env = vault
                    .as_ref()
                    .and_then(|v| v.lock().ok())
                    .map(|v| v.resolve_referenced_for_shell(command))
                    .unwrap_or_default();
                let cwd_str = cwd.to_string_lossy();
                let is_primary = !cwd_str.contains(".focusdeck-worktrees");
                let port_alloc = allocate_worktree_port_slot(&cwd_str, is_primary);
                let extra_env: std::collections::HashMap<String, String> =
                    port_alloc.to_env_map().into_iter().collect();
                return execute_sandboxed_shell_with_env(
                    &cwd,
                    command,
                    enforce_guardrails,
                    timeout,
                    &extra_env,
                    &secret_env,
                );
            }
        }
        execute_workspace_tool_with_policy(
            &cwd,
            &tool_name,
            &parsed_args,
            read_only,
            allow_shell,
            enforce_guardrails,
            protect_existing_tests,
            allow_outside_workspace,
        )
    })
    .await
    .unwrap_or_else(|e| crate::tools::err_outcome(format!("工具执行线程异常终止: {}", e)));

    if is_desktop_tool {
        if let Some(ref act) = req.desktop_active {
            act.store(false, Ordering::SeqCst);
        }
    }

    state.max_raw_tool_chars = state.max_raw_tool_chars.max(out.raw_chars);
    if out.raw_chars > out.compressed_chars {
        state.aci_chars_saved += (out.raw_chars - out.compressed_chars) as u64;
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
        args_summary: tc.parsed_args.to_string().chars().take(160).collect(),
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

    if let Some(blocked) = out.blocked_high_stakes {
        state.sync_and_push_record(req.live_tool_calls.as_ref(), rec);
        return ToolDispatchSignal::BlockedHighStakes(blocked);
    }

    let model_tool_output = if out.ok {
        state.failure_streak.record_success(&tc.name);
        out.output_for_model
    } else {
        match state.failure_streak.record_failure(&tc.name, &out.output_for_model) {
            crate::hybrid_review::ToolFailureEscalation::PlainRetry(m)
            | crate::hybrid_review::ToolFailureEscalation::ExplicitWarn(m)
            | crate::hybrid_review::ToolFailureEscalation::GracefulSkip(m) => m,
        }
    };

    state.record_tool(req.live_tool_calls.as_ref(), messages, rec, model_tool_output);
    for img in out.attached_images {
        pending_vision_images.push((tc.name.clone(), img));
    }
    ToolDispatchSignal::Continue
}
