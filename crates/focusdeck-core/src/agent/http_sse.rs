//! Resilient HTTP Request Retry, Cancellable TTFB/SSE Stream Consumer & Multi-Provider Tool Delta Merger.

use futures_util::StreamExt;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use uuid::Uuid;

const HTTP_TTFB_TIMEOUT_SECS: u64 = 60;
const SSE_IDLE_TIMEOUT_SECS: u64 = 90;
const CANCEL_POLL_MS: u64 = 200;

#[derive(Default, Debug, Clone)]
pub(super) struct RawToolAcc {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Default)]
pub(super) struct StepStreamOutcome {
    pub turn_text: String,
    pub turn_reasoning: String,
    pub tool_calls: Vec<RawToolAcc>,
    pub prompt_tokens: u64,
    pub cached_tokens: u64,
    pub completion_tokens: u64,
    pub stream_error: Option<String>,
    pub cancelled: bool,
}

pub(super) fn is_cancelled(flag: Option<&Arc<AtomicBool>>) -> bool {
    flag.map(|f| f.load(Ordering::SeqCst)).unwrap_or(false)
}

async fn sleep_cancellable(total: Duration, cancel: Option<&Arc<AtomicBool>>) -> bool {
    let deadline = Instant::now() + total;
    while Instant::now() < deadline {
        if is_cancelled(cancel) {
            return true;
        }
        let rem = deadline.saturating_duration_since(Instant::now());
        tokio::time::sleep(rem.min(Duration::from_millis(100))).await;
    }
    is_cancelled(cancel)
}

/// Sends a single HTTP request while racing against a 60s TTFB ceiling and 200ms cancel polling.
async fn send_once_cancellable(
    http_req: reqwest::RequestBuilder,
    cancel: Option<&Arc<AtomicBool>>,
) -> Result<Option<reqwest::Response>, String> {
    let fut = http_req.send();
    tokio::pin!(fut);
    let started = Instant::now();
    loop {
        if is_cancelled(cancel) {
            return Ok(None);
        }
        if started.elapsed() >= Duration::from_secs(HTTP_TTFB_TIMEOUT_SECS) {
            return Err(format!("上游模型首包响应超过 {} 秒超时", HTTP_TTFB_TIMEOUT_SECS));
        }
        tokio::select! {
            res = &mut fut => {
                return res.map(Some).map_err(|e| format!("网络请求失败: {}", e));
            }
            _ = tokio::time::sleep(Duration::from_millis(CANCEL_POLL_MS)) => {}
        }
    }
}

/// Dispatches POST `/chat/completions` with HTTP-400 extension stripping, exponential backoff,
/// 60s TTFB timeout, and responsive cancellation.
pub(super) async fn send_with_retry_and_cancel<FBeat>(
    client: &reqwest::Client,
    endpoint: &str,
    api_key: &str,
    body: &mut Value,
    cancel: Option<&Arc<AtomicBool>>,
    on_heartbeat: &mut FBeat,
) -> Result<Option<reqwest::Response>, String>
where
    FBeat: FnMut(&str),
{
    let backoff_ms = [800u64, 2000, 4000];
    let mut stripped_compat = false;
    let mut attempt = 0usize;

    loop {
        if is_cancelled(cancel) {
            return Ok(None);
        }
        let mut http_req = client.post(endpoint).json(body);
        if !api_key.trim().is_empty() {
            http_req = http_req.bearer_auth(api_key.trim());
        }
        match send_once_cancellable(http_req, cancel).await {
            Ok(None) => return Ok(None),
            Ok(Some(r)) => {
                let st = r.status().as_u16();
                if r.status().is_success() {
                    return Ok(Some(r));
                }
                let err_txt = r.text().await.unwrap_or_default();
                let last_err = format!(
                    "模型接口 HTTP {}: {}",
                    st,
                    err_txt.chars().take(260).collect::<String>()
                );
                if (st == 400 || st == 422) && !stripped_compat {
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
                    if sleep_cancellable(Duration::from_millis(backoff_ms[attempt]), cancel).await {
                        return Ok(None);
                    }
                    attempt += 1;
                    continue;
                }
                return Err(last_err);
            }
            Err(e) => {
                if attempt < backoff_ms.len() {
                    on_heartbeat(&format!(
                        "网络连接抖动，{}ms 后第 {} 次重试...",
                        backoff_ms[attempt],
                        attempt + 1
                    ));
                    if sleep_cancellable(Duration::from_millis(backoff_ms[attempt]), cancel).await {
                        return Ok(None);
                    }
                    attempt += 1;
                    continue;
                }
                return Err(e);
            }
        }
    }
}

/// Converts OpenAI string arguments OR Ollama/Gemini JSON-object arguments into a string fragment.
pub(super) fn value_to_arg_fragment(val: &Value) -> Option<String> {
    match val {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) | Value::Array(_) => serde_json::to_string(val).ok(),
        _ => None,
    }
}

/// Merges a single streaming `tool_calls` delta safely across OpenAI, DeepSeek, Gemini, Anthropic-compat & Ollama:
/// - Handles missing `index` (parallel calls allocate distinct slots by `id` instead of colliding at 0)
/// - Prevents duplicating repeated full `function.name` across chunks while still supporting true name deltas
/// - Accepts both JSON-string and JSON-object `function.arguments`
pub(super) fn merge_tool_call_delta(
    acc: &mut BTreeMap<usize, RawToolAcc>,
    tc: &Value,
    array_pos: usize,
) {
    let incoming_id = tc
        .get("id")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let idx = if let Some(explicit) = tc.get("index").and_then(|x| x.as_u64()) {
        explicit as usize
    } else if let Some(id) = incoming_id {
        if let Some((&existing_idx, _)) = acc.iter().find(|(_, v)| v.id == id) {
            existing_idx
        } else {
            acc.keys().last().map(|k| k + 1).unwrap_or(0)
        }
    } else if acc.contains_key(&array_pos) && tc.pointer("/function/name").and_then(|x| x.as_str()).is_some() {
        acc.keys().last().map(|k| k + 1).unwrap_or(0)
    } else {
        array_pos
    };

    let entry = acc.entry(idx).or_insert_with(|| RawToolAcc {
        id: format!("call_{}_{}", idx, &Uuid::new_v4().to_string()[..6]),
        name: String::new(),
        arguments: String::new(),
    });
    if let Some(id) = incoming_id {
        entry.id = id.to_string();
    }
    if let Some(n) = tc.pointer("/function/name").and_then(|x| x.as_str()) {
        if !n.is_empty() {
            if entry.name.is_empty() {
                entry.name.push_str(n);
            } else if entry.name != n && entry.arguments.is_empty() {
                entry.name.push_str(n);
            }
        }
    }
    if let Some(arg_val) = tc.pointer("/function/arguments") {
        if let Some(frag) = value_to_arg_fragment(arg_val) {
            entry.arguments.push_str(&frag);
        }
    }
}

fn extract_json_error(v: &Value) -> Option<String> {
    v.pointer("/error/message")
        .and_then(|x| x.as_str())
        .or_else(|| v.get("error").and_then(|x| x.as_str()))
        .or_else(|| {
            v.get("error")
                .filter(|x| x.is_object())
                .map(|x| x.to_string())
                .as_deref()
                .map(|_| "")
        })
        .map(|s| {
            if s.is_empty() {
                v.get("error").map(|e| e.to_string()).unwrap_or_default()
            } else {
                s.to_string()
            }
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_sse_data_line<FDelta, FBeat>(
    line: &str,
    model: &str,
    step: usize,
    reasoning_sink: Option<&Arc<Mutex<String>>>,
    final_reasoning: &mut String,
    turn_reasoning: &mut String,
    turn_text: &mut String,
    tool_acc: &mut BTreeMap<usize, RawToolAcc>,
    prompt_tokens: &mut u64,
    cached_tokens: &mut u64,
    completion_tokens: &mut u64,
    on_delta: &mut FDelta,
    on_heartbeat: &mut FBeat,
) -> Option<String>
where
    FDelta: FnMut(&str),
    FBeat: FnMut(&str),
{
    let line = line.trim();
    if !line.starts_with("data:") {
        return None;
    }
    let data = line[5..].trim();
    if data.is_empty() || data == "[DONE]" {
        return None;
    }
    let Ok(v) = serde_json::from_str::<Value>(data) else {
        return None;
    };
    if let Some(err_msg) = extract_json_error(&v) {
        return Some(format!("上游流式返回错误: {}", err_msg));
    }
    if let Some(u) = v.get("usage").filter(|x| !x.is_null()) {
        *prompt_tokens = u.get("prompt_tokens").and_then(|x| x.as_u64()).unwrap_or(*prompt_tokens);
        *cached_tokens = u
            .pointer("/prompt_tokens_details/cached_tokens")
            .or_else(|| u.get("prompt_cache_hit_tokens"))
            .and_then(|x| x.as_u64())
            .unwrap_or(*cached_tokens);
        *completion_tokens = u.get("completion_tokens").and_then(|x| x.as_u64()).unwrap_or(*completion_tokens);
    }
    if let Some(reason_txt) = v
        .pointer("/choices/0/delta/reasoning_content")
        .or_else(|| v.pointer("/choices/0/delta/reasoning"))
        .and_then(|x| x.as_str())
    {
        if !reason_txt.is_empty() {
            turn_reasoning.push_str(reason_txt);
            if final_reasoning.len() < 12_000 {
                final_reasoning.push_str(reason_txt);
            }
            if let Some(sink) = reasoning_sink {
                if let Ok(mut s) = sink.lock() {
                    if s.len() < 12_000 {
                        s.push_str(reason_txt);
                    }
                }
            }
            on_heartbeat(&format!("深度思考中 ({} · Step {})", model, step + 1));
        }
    }
    if let Some(delta_txt) = v.pointer("/choices/0/delta/content").and_then(|x| x.as_str()) {
        turn_text.push_str(delta_txt);
        on_delta(delta_txt);
    }
    if let Some(tcs) = v.pointer("/choices/0/delta/tool_calls").and_then(|x| x.as_array()) {
        for (pos, tc) in tcs.iter().enumerate() {
            merge_tool_call_delta(tool_acc, tc, pos);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn consume_response_stream<FDelta, FBeat>(
    resp: reqwest::Response,
    model: &str,
    step: usize,
    cancel: Option<&Arc<AtomicBool>>,
    reasoning_sink: Option<&Arc<Mutex<String>>>,
    final_reasoning: &mut String,
    on_delta: &mut FDelta,
    on_heartbeat: &mut FBeat,
) -> StepStreamOutcome
where
    FDelta: FnMut(&str),
    FBeat: FnMut(&str),
{
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    let mut out = StepStreamOutcome::default();
    let mut tool_acc: BTreeMap<usize, RawToolAcc> = BTreeMap::new();

    if content_type.contains("application/json") && !content_type.contains("event-stream") {
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if let Some(err_msg) = extract_json_error(&v) {
            out.stream_error = Some(format!("上游返回错误: {}", err_msg));
            return out;
        }
        if let Some(rc) = v
            .pointer("/choices/0/message/reasoning_content")
            .or_else(|| v.pointer("/choices/0/message/reasoning"))
            .and_then(|x| x.as_str())
        {
            if !rc.is_empty() {
                out.turn_reasoning.push_str(rc);
                if final_reasoning.len() < 12_000 {
                    final_reasoning.push_str(rc);
                }
                if let Some(rs) = reasoning_sink {
                    if let Ok(mut s) = rs.lock() {
                        if s.len() < 12_000 {
                            s.push_str(rc);
                        }
                    }
                }
            }
        }
        if let Some(c) = v.pointer("/choices/0/message/content").and_then(|x| x.as_str()) {
            out.turn_text.push_str(c);
            on_delta(c);
        }
        if let Some(arr) = v.pointer("/choices/0/message/tool_calls").and_then(|x| x.as_array()) {
            for (i, tc) in arr.iter().enumerate() {
                let args_str = tc
                    .pointer("/function/arguments")
                    .and_then(value_to_arg_fragment)
                    .unwrap_or_else(|| "{}".into());
                tool_acc.insert(
                    i,
                    RawToolAcc {
                        id: tc
                            .get("id")
                            .and_then(|x| x.as_str())
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                            .unwrap_or_else(|| format!("call_{}", i)),
                        name: tc.pointer("/function/name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        arguments: args_str,
                    },
                );
            }
        }
        out.prompt_tokens = v.pointer("/usage/prompt_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        out.cached_tokens = v
            .pointer("/usage/prompt_tokens_details/cached_tokens")
            .or_else(|| v.pointer("/usage/prompt_cache_hit_tokens"))
            .and_then(|x| x.as_u64())
            .unwrap_or(0);
        out.completion_tokens = v.pointer("/usage/completion_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        out.tool_calls = tool_acc.into_values().filter(|c| !c.name.is_empty()).collect();
        return out;
    }

    // Frame SSE by raw `b'\n'` byte boundaries BEFORE UTF-8 decoding + 200ms cancel polling!
    let mut stream = resp.bytes_stream();
    let mut raw_buf: Vec<u8> = Vec::with_capacity(4096);
    let mut last_activity = Instant::now();

    loop {
        if is_cancelled(cancel) {
            out.cancelled = true;
            break;
        }
        if last_activity.elapsed() >= Duration::from_secs(SSE_IDLE_TIMEOUT_SECS) {
            out.stream_error = Some(format!("SSE 流超过 {} 秒无新数据（空闲超时中断）", SSE_IDLE_TIMEOUT_SECS));
            break;
        }
        tokio::select! {
            chunk = stream.next() => {
                match chunk {
                    Some(Ok(bytes)) => {
                        last_activity = Instant::now();
                        raw_buf.extend_from_slice(&bytes);
                        while let Some(nl) = raw_buf.iter().position(|&b| b == b'\n') {
                            let line_bytes: Vec<u8> = raw_buf.drain(..=nl).collect();
                            let line = String::from_utf8_lossy(&line_bytes);
                            if let Some(err) = process_sse_data_line(
                                &line,
                                model,
                                step,
                                reasoning_sink,
                                final_reasoning,
                                &mut out.turn_reasoning,
                                &mut out.turn_text,
                                &mut tool_acc,
                                &mut out.prompt_tokens,
                                &mut out.cached_tokens,
                                &mut out.completion_tokens,
                                on_delta,
                                on_heartbeat,
                            ) {
                                out.stream_error = Some(err);
                                break;
                            }
                        }
                        if out.stream_error.is_some() {
                            break;
                        }
                    }
                    Some(Err(e)) => {
                        out.stream_error = Some(format!("SSE 流读取中断: {}", e));
                        break;
                    }
                    None => break,
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(CANCEL_POLL_MS)) => {}
        }
    }

    if out.stream_error.is_none() && !out.cancelled && !raw_buf.is_empty() {
        let tail = String::from_utf8_lossy(&raw_buf);
        if let Some(err) = process_sse_data_line(
            &tail,
            model,
            step,
            reasoning_sink,
            final_reasoning,
            &mut out.turn_reasoning,
            &mut out.turn_text,
            &mut tool_acc,
            &mut out.prompt_tokens,
            &mut out.cached_tokens,
            &mut out.completion_tokens,
            on_delta,
            on_heartbeat,
        ) {
            out.stream_error = Some(err);
        }
    }

    out.tool_calls = tool_acc.into_values().filter(|c| !c.name.is_empty()).collect();
    out
}
