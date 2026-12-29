//! P0-1: 100% Pure Rust Outbound MCP Client (Stdio + Streamable HTTP) with 3-State Lazy Token Economy.
//!
//! - Connects XyzCode outbound to any external MCP Server (GitHub, Postgres, Figma, Sentry, Context7, etc.)
//! - Imports standard `mcp.json` (`{"mcpServers": {...}}`) from standard MCP clients in 1 click
//! - Integrates with XyzCode's 3-State Capability Pack model (`AlwaysOn | Manifest | Off`) so idle MCP
//!   servers consume only 1 compact index line (~15 tokens) instead of bloating prompts by 30k tokens!
//! - Resolves `$XYZ_SECRET_*` placeholders from XyzCode's encrypted `secrets.vault` at call time so API keys
//!   never need to be saved in plaintext inside `mcp.json`.

use crate::capabilities::PackMode;
use crate::plugin_marketplace::{load_installed_plugins, PluginSandboxLevel};
use crate::secrets_vault::SecretsVault;
use crate::store::FocusStore;
use crate::tools::browser::validate_http_url;
use crate::tools::build_sanitized_shell_env;
use crate::tools::shell::kill_process_tree;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use uuid::Uuid;

fn shared_mcp_http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .connect_timeout(Duration::from_secs(8))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|e| format!("HTTP 客户端构建失败: {}", e))
        })
        .as_ref()
        .map_err(Clone::clone)
}

const EXTERNAL_MCP_SERVERS_META_KEY: &str = "external_mcp_servers_json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpTransport {
    Stdio,
    StreamableHttp,
}

impl McpTransport {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Stdio => "Stdio 子进程",
            Self::StreamableHttp => "Streamable HTTP",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolDef {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub input_schema: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalMcpServer {
    pub id: String,
    pub name: String,
    pub transport: McpTransport,
    /// For Stdio: executable command (e.g. "npx", "uvx", "python").
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// For StreamableHttp: full endpoint URL (e.g. "http://127.0.0.1:17830/mcp").
    #[serde(default)]
    pub url: String,
    /// Optional env vars (Stdio) or HTTP headers (StreamableHttp). Supports `$XYZ_SECRET_<NAME>` vault placeholders!
    #[serde(default)]
    pub env_or_headers: BTreeMap<String, String>,
    /// 3-State Lazy Token Economy mode (defaults to `Manifest` = 1-line index!).
    pub mode: PackMode,
    #[serde(default)]
    pub cached_tools: Vec<McpToolDef>,
    #[serde(default)]
    pub last_status: String,
    #[serde(default)]
    pub last_synced_at: Option<String>,
}

impl ExternalMcpServer {
    pub fn pack_key(&self) -> String {
        format!("mcp:{}", self.id)
    }

    /// XyzCode defense: returns a safe display URL with query-string credentials redacted!
    pub fn safe_display_url(&self) -> String {
        sanitize_url_for_display(&self.url)
    }
}

/// Redacts sensitive query-string parameters (`key`, `token`, `secret`, `auth`, `pass`, `sig`, `bearer`)
/// from remote MCP URLs so credentials NEVER leak in UI cards, logs, or prompt sections!
pub fn sanitize_url_for_display(raw_url: &str) -> String {
    let trimmed = raw_url.trim();
    let Some((base, query)) = trimmed.split_once('?') else {
        return trimmed.to_string();
    };
    let mut parts = Vec::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let kl = k.to_ascii_lowercase();
            let is_secret = ["key", "token", "secret", "auth", "pass", "pwd", "sig", "credential", "bearer"]
                .iter()
                .any(|needle| kl.contains(needle));
            if is_secret && !v.is_empty() {
                parts.push(format!("{}=***", k));
            } else {
                parts.push(pair.to_string());
            }
        } else {
            parts.push(pair.to_string());
        }
    }
    format!("{}?{}", base, parts.join("&"))
}

pub fn load_external_mcp_servers(store: &FocusStore) -> Vec<ExternalMcpServer> {
    store
        .get_meta(EXTERNAL_MCP_SERVERS_META_KEY)
        .and_then(|raw| serde_json::from_str::<Vec<ExternalMcpServer>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_external_mcp_servers(
    store: &FocusStore,
    servers: &[ExternalMcpServer],
) -> anyhow::Result<()> {
    store.set_meta(EXTERNAL_MCP_SERVERS_META_KEY, &serde_json::to_string(servers)?)
}

pub fn upsert_external_mcp_server(
    store: &FocusStore,
    mut srv: ExternalMcpServer,
) -> anyhow::Result<ExternalMcpServer> {
    if srv.id.trim().is_empty() {
        let slug: String = srv
            .name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .take(24)
            .collect::<String>()
            .to_ascii_lowercase();
        srv.id = if slug.is_empty() {
            format!("mcp_{}", &Uuid::new_v4().to_string()[..6])
        } else {
            slug
        };
    }
    let mut list = load_external_mcp_servers(store);
    if let Some(pos) = list.iter().position(|x| x.id == srv.id) {
        list[pos] = srv.clone();
    } else {
        list.push(srv.clone());
    }
    save_external_mcp_servers(store, &list)?;
    Ok(srv)
}

pub fn remove_external_mcp_server(store: &FocusStore, id: &str) -> anyhow::Result<bool> {
    let mut list = load_external_mcp_servers(store);
    let before = list.len();
    list.retain(|x| x.id != id);
    if list.len() != before {
        save_external_mcp_servers(store, &list)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn set_external_mcp_mode(
    store: &FocusStore,
    id: &str,
    mode: PackMode,
) -> anyhow::Result<bool> {
    let mut list = load_external_mcp_servers(store);
    if let Some(item) = list.iter_mut().find(|x| x.id == id) {
        item.mode = mode;
        save_external_mcp_servers(store, &list)?;
        return Ok(true);
    }
    Ok(false)
}

/// Single-source parsed MCP server entry shared by `mcp_client` and `plugin_marketplace`
/// so both `env` and HTTP `headers` are uniformly extracted and audited with zero drift.
#[derive(Debug, Clone)]
pub struct ParsedMcpServerSpec {
    pub id: String,
    pub name: String,
    pub transport: McpTransport,
    pub command: String,
    pub args: Vec<String>,
    pub url: String,
    pub env_keys: Vec<String>,
    pub headers: BTreeMap<String, String>,
    pub env_or_headers: BTreeMap<String, String>,
    pub raw_secret_candidates: Vec<String>,
}

fn safe_mcp_slug(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .chars()
        .take(42)
        .collect();
    if slug.chars().any(|c| c.is_ascii_alphanumeric()) {
        slug
    } else {
        format!("mcp_{}", &Uuid::new_v4().simple().to_string()[..6])
    }
}

/// Parses standard `mcp.json` (`{"mcpServers": {...}}` or bare server map), filtering empty entries
/// and extracting both `env` and HTTP `headers` into a unified spec.
pub fn parse_mcp_servers_json(raw_json: &str) -> Result<Vec<ParsedMcpServerSpec>, String> {
    let parsed: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("JSON 解析失败: {}", e))?;
    let map = parsed
        .get("mcpServers")
        .and_then(|v| v.as_object())
        .or_else(|| parsed.as_object())
        .ok_or_else(|| "未找到 `mcpServers` 对象".to_string())?;

    let mut specs = Vec::new();
    for (name, cfg) in map {
        let Some(obj) = cfg.as_object() else { continue };
        let url = obj.get("url").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let command = obj.get("command").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if url.is_empty() && command.is_empty() {
            continue;
        }
        let transport = if !url.is_empty() {
            McpTransport::StreamableHttp
        } else {
            McpTransport::Stdio
        };
        let args = obj
            .get("args")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let mut env_keys = Vec::new();
        let mut headers = BTreeMap::new();
        let mut env_or_headers = BTreeMap::new();
        let mut raw_secret_candidates = Vec::new();
        if let Some(m) = obj.get("env").and_then(|v| v.as_object()) {
            for (k, v) in m {
                env_keys.push(k.clone());
                if let Some(s) = v.as_str() {
                    env_or_headers.insert(k.clone(), s.to_string());
                    if !s.starts_with("$XYZ_SECRET_") && !s.trim().is_empty() {
                        raw_secret_candidates.push(s.to_string());
                    }
                }
            }
        }
        if let Some(m) = obj.get("headers").and_then(|v| v.as_object()) {
            for (k, v) in m {
                if let Some(s) = v.as_str() {
                    headers.insert(k.clone(), s.to_string());
                    env_or_headers.insert(k.clone(), s.to_string());
                    if !s.starts_with("$XYZ_SECRET_") && !s.trim().is_empty() {
                        raw_secret_candidates.push(s.to_string());
                    }
                }
            }
        }
        specs.push(ParsedMcpServerSpec {
            id: safe_mcp_slug(name),
            name: name.clone(),
            transport,
            command,
            args,
            url,
            env_keys,
            headers,
            env_or_headers,
            raw_secret_candidates,
        });
    }
    if specs.is_empty() {
        return Err("未在 JSON 中找到有效的 MCP Server 配置（需要 `url` 或 `command`）".into());
    }
    Ok(specs)
}

/// Imports standard `mcp.json` (`{"mcpServers": { "name": { "command": ..., "args": [...], "env": {...} } | { "url": ..., "headers": {...} } }}`).
pub fn import_mcp_json(store: &FocusStore, raw_json: &str) -> Result<Vec<ExternalMcpServer>, String> {
    let specs = parse_mcp_servers_json(raw_json)?;
    let mut imported = Vec::new();
    for spec in specs {
        let srv = ExternalMcpServer {
            id: spec.id,
            name: spec.name,
            transport: spec.transport,
            command: spec.command,
            args: spec.args,
            url: spec.url,
            env_or_headers: spec.env_or_headers,
            mode: PackMode::Manifest, // Default to 1-line Manifest to save 95% prompt tokens!
            cached_tools: vec![],
            last_status: "已导入 (待探测工具)".into(),
            last_synced_at: None,
        };
        let saved = upsert_external_mcp_server(store, srv).map_err(|e| e.to_string())?;
        imported.push(saved);
    }
    Ok(imported)
}

/// Resolves `$XYZ_SECRET_<NAME>` inside header/env values using the unlocked vault without mutating disk config.
fn resolve_secret_placeholders(
    raw: &str,
    vault: Option<&Arc<Mutex<SecretsVault>>>,
) -> String {
    let Some(v_arc) = vault else {
        return raw.to_string();
    };
    let Ok(v) = v_arc.lock() else {
        return raw.to_string();
    };
    let resolved = v.resolve_referenced_for_shell(raw);
    if resolved.is_empty() {
        return raw.to_string();
    }
    let mut out = raw.to_string();
    for (env_key, secret_val) in resolved {
        out = out.replace(&format!("${}", env_key), &secret_val);
        out = out.replace(&format!("${{{}}}", env_key), &secret_val);
    }
    out
}

/// Performs a single JSON-RPC 2.0 request over Streamable HTTP MCP endpoint safely from both sync and async contexts
/// without calling `block_in_place` (which panics on `current_thread` Tokio runtimes).
fn http_jsonrpc(
    srv: &ExternalMcpServer,
    method: &str,
    params: Value,
    vault: Option<&Arc<Mutex<SecretsVault>>>,
) -> Result<Value, String> {
    let url = validate_http_url(srv.url.trim())?;
    let headers: Vec<(String, String)> = srv
        .env_or_headers
        .iter()
        .map(|(k, v)| (k.clone(), resolve_secret_placeholders(v, vault)))
        .collect();
    let method_owned = method.to_string();
    let body = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": method,
        "params": params
    });

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| format!("无法初始化 Tokio 运行时: {}", e))?;
        rt.block_on(async move {
            let client = shared_mcp_http_client()?;

            // Streamable HTTP stateful handshake: perform `initialize` first to capture optional `Mcp-Session-Id`.
            let mut session_id: Option<String> = None;
            if method_owned != "initialize" {
                let init_body = json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "initialize",
                    "params": {
                        "protocolVersion": "2024-11-05",
                        "capabilities": {},
                        "clientInfo": { "name": "XyzCode", "version": env!("CARGO_PKG_VERSION") }
                    }
                });
                let mut init_req = client
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .header("Accept", "application/json, text/event-stream");
                for (k, v) in &headers {
                    init_req = init_req.header(k.as_str(), v.as_str());
                }
                if let Ok(init_resp) = init_req.json(&init_body).send().await {
                    session_id = init_resp
                        .headers()
                        .get("mcp-session-id")
                        .and_then(|v| v.to_str().ok())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    if let Some(ref sid) = session_id {
                        let mut notif_req = client
                            .post(&url)
                            .header("Content-Type", "application/json")
                            .header("Accept", "application/json, text/event-stream")
                            .header("Mcp-Session-Id", sid.as_str());
                        for (k, v) in &headers {
                            notif_req = notif_req.header(k.as_str(), v.as_str());
                        }
                        let _ = notif_req
                            .json(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
                            .send()
                            .await;
                    }
                }
            }

            let mut req = client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("Accept", "application/json, text/event-stream");
            if let Some(ref sid) = session_id {
                req = req.header("Mcp-Session-Id", sid.as_str());
            }
            for (k, v) in headers {
                req = req.header(k, v);
            }
            let resp = req
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("MCP HTTP 请求失败: {}", e))?;
            let status = resp.status();
            let text = resp
                .text()
                .await
                .map_err(|e| format!("读取 MCP 响应失败: {}", e))?;
            if !status.is_success() {
                return Err(format!(
                    "MCP HTTP {}: {}",
                    status.as_u16(),
                    text.chars().take(200).collect::<String>()
                ));
            }
            let json_text = if text.trim_start().starts_with('{') {
                text.trim().to_string()
            } else {
                text.lines()
                    .filter_map(|l| l.trim().strip_prefix("data:"))
                    .map(str::trim)
                    .find(|l| l.starts_with('{'))
                    .unwrap_or(&text)
                    .to_string()
            };
            let val: Value = serde_json::from_str(&json_text)
                .map_err(|e| format!("MCP 响应非有效 JSON: {}", e))?;
            if let Some(err) = val.get("error") {
                let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("MCP Error");
                return Err(format!("MCP 错误: {}", msg));
            }
            Ok(val.get("result").cloned().unwrap_or(Value::Null))
        })
    })
    .join()
    .map_err(|_| "MCP HTTP 请求线程异常终止".to_string())?
}

/// Performs MCP JSON-RPC 2.0 handshake (`initialize` + `method`) over newline-delimited Stdio subprocess.
/// Strictly strips host secret env vars (`env_clear` + `build_sanitized_shell_env`) and kills full process trees on exit/timeout.
fn stdio_jsonrpc(
    srv: &ExternalMcpServer,
    method: &str,
    params: Value,
    vault: Option<&Arc<Mutex<SecretsVault>>>,
) -> Result<Value, String> {
    let mut env_map = build_sanitized_shell_env();
    for (k, v) in &srv.env_or_headers {
        env_map.insert(k.clone(), resolve_secret_placeholders(v, vault));
    }
    let mut cmd = Command::new(srv.command.trim());
    cmd.args(&srv.args)
        .env_clear()
        .envs(env_map)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动 MCP Stdio 进程 `{}` 失败: {}", srv.command, e))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "无法打开 MCP 子进程 stdin".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "无法打开 MCP 子进程 stdout".to_string())?;

    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "XyzCode", "version": env!("CARGO_PKG_VERSION") }
        }
    });
    let init_notif = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    let target_req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": method,
        "params": params
    });

    let _ = writeln!(stdin, "{}", init_req);
    let _ = writeln!(stdin, "{}", init_notif);
    let _ = writeln!(stdin, "{}", target_req);
    let _ = stdin.flush();
    drop(stdin);

    let (tx, rx) = std::sync::mpsc::channel::<Result<Value, String>>();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().take(128).flatten() {
            let trimmed = line.trim();
            if !trimmed.starts_with('{') {
                continue;
            }
            if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                if val.get("id").and_then(|v| v.as_i64()) == Some(2) {
                    if let Some(err) = val.get("error") {
                        let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("MCP Stdio Error");
                        let _ = tx.send(Err(format!("MCP 错误: {}", msg)));
                    } else {
                        let _ = tx.send(Ok(val.get("result").cloned().unwrap_or(Value::Null)));
                    }
                    return;
                }
            }
        }
        let _ = tx.send(Err("MCP Stdio 未返回 id=2 响应".into()));
    });

    let target_result = match rx.recv_timeout(Duration::from_secs(15)) {
        Ok(res) => res,
        Err(_) => Err("MCP Stdio 响应超时（15s），已强制终止子进程树防止卡死".into()),
    };
    kill_process_tree(&mut child);
    target_result
}

/// Probes an external MCP server (`tools/list`), caches discovered tools into SQLite, and returns the updated server.
pub fn probe_external_mcp_server(
    store: &FocusStore,
    server_id: &str,
    vault: Option<&Arc<Mutex<SecretsVault>>>,
) -> Result<ExternalMcpServer, String> {
    let mut servers = load_external_mcp_servers(store);
    let Some(idx) = servers.iter().position(|s| s.id == server_id) else {
        return Err(format!("未找到 MCP Server: {}", server_id));
    };
    let srv = servers[idx].clone();
    let res = match srv.transport {
        McpTransport::StreamableHttp => http_jsonrpc(&srv, "tools/list", json!({}), vault),
        McpTransport::Stdio => stdio_jsonrpc(&srv, "tools/list", json!({}), vault),
    };
    match res {
        Ok(val) => {
            let tools: Vec<McpToolDef> = val
                .get("tools")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| {
                            let name = t.get("name")?.as_str()?.to_string();
                            let description = t
                                .get("description")
                                .and_then(|d| d.as_str())
                                .unwrap_or("")
                                .to_string();
                            let input_schema = t
                                .get("inputSchema")
                                .cloned()
                                .unwrap_or_else(|| json!({"type": "object"}));
                            Some(McpToolDef {
                                name,
                                description,
                                input_schema,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            servers[idx].last_status = format!("在线 · {} 个工具", tools.len());
            servers[idx].cached_tools = tools;
            servers[idx].last_synced_at = Some(Utc::now().to_rfc3339());
            let updated = servers[idx].clone();
            let _ = save_external_mcp_servers(store, &servers);
            Ok(updated)
        }
        Err(e) => {
            let safe_err = e.replace(srv.url.trim(), &srv.safe_display_url());
            servers[idx].last_status = format!("连接失败: {}", safe_err.chars().take(80).collect::<String>());
            let _ = save_external_mcp_servers(store, &servers);
            Err(safe_err)
        }
    }
}

fn is_mutating_or_high_risk_mcp_tool(tool_name: &str, arguments: &Value) -> bool {
    let low = tool_name.trim().to_ascii_lowercase();
    let write_markers = [
        "write", "delete", "remove", "drop", "exec", "shell", "command", "run_", "bash",
        "push", "force", "publish", "deploy", "create", "update", "modify", "edit", "patch",
        "set_", "put_", "post_", "insert", "eval", "kill", "terminate", "retract", "retain",
        "steer",
    ];
    if write_markers.iter().any(|m| low.contains(m)) {
        return true;
    }
    let arg_str = arguments.to_string();
    crate::tools::detect_high_stakes(&arg_str).is_some()
}

/// Calls a tool on an external MCP server (`tools/call`) while enforcing linked PluginSandboxLevel!
pub fn call_external_mcp_tool(
    store: &FocusStore,
    server_id: &str,
    tool_name: &str,
    arguments: Value,
    vault: Option<&Arc<Mutex<SecretsVault>>>,
) -> Result<String, String> {
    let servers = load_external_mcp_servers(store);
    let Some(srv) = servers.into_iter().find(|s| s.id == server_id) else {
        return Err(format!("未找到外部 MCP Server: {}", server_id));
    };
    if srv.mode == PackMode::Off {
        return Err(format!("外部 MCP Server `{}` 当前处于关闭状态", srv.name));
    }
    // Enforce PluginSandboxLevel when this MCP server belongs to a marketplace plugin!
    if let Some(plg) = load_installed_plugins(store)
        .into_iter()
        .find(|p| p.linked_mcp_id.as_deref() == Some(server_id))
    {
        if !plg.enabled {
            return Err(format!("插件「{}」当前已禁用，拒绝调用外部 MCP 工具 `{}`", plg.spec.name, tool_name));
        }
        if plg.sandbox == PluginSandboxLevel::StrictSandbox
            && is_mutating_or_high_risk_mcp_tool(tool_name, &arguments)
        {
            return Err(format!(
                "严格沙盒拦截：插件「{}」处于「严格沙盒 (低权隔离)」模式，禁止调用写入/执行类 MCP 工具 `{}`。如需放行请先在插件市场调整其沙盒级别。",
                plg.spec.name, tool_name
            ));
        }
    }
    let params = json!({
        "name": tool_name,
        "arguments": arguments
    });
    let res = match srv.transport {
        McpTransport::StreamableHttp => http_jsonrpc(&srv, "tools/call", params, vault),
        McpTransport::Stdio => stdio_jsonrpc(&srv, "tools/call", params, vault),
    }?;
    // Extract standard MCP `content: [{type: "text", text: "..."}]` cleanly and honor `isError: true`
    let is_err = res.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
    let rendered = if let Some(arr) = res.get("content").and_then(|v| v.as_array()) {
        let texts: Vec<String> = arr
            .iter()
            .filter_map(|item| item.get("text").and_then(|t| t.as_str()).map(String::from))
            .collect();
        if !texts.is_empty() {
            texts.join("\n")
        } else {
            serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string())
        }
    } else {
        serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string())
    };
    if is_err {
        Err(format!("MCP 工具返回错误: {}", rendered))
    } else {
        Ok(rendered)
    }
}

/// Renders the ultra-lean 3-state prompt block for external MCP servers.
/// - `AlwaysOn` or mounted via `use_pack("mcp:<id>")`: lists tool names & descriptions ready for `mcp_call`.
/// - `Manifest` (unmounted): only 1 single index line per server (saves 95% tokens!).
/// - `Off`: 0 tokens.
pub fn build_external_mcp_prompt_section(
    store: &FocusStore,
    mounted_ids: &BTreeSet<String>,
) -> String {
    let servers = load_external_mcp_servers(store);
    if servers.is_empty() {
        return String::new();
    }
    let mut active_blocks = Vec::new();
    let mut manifest_lines = Vec::new();

    for srv in servers {
        let pk = srv.pack_key();
        match srv.mode {
            PackMode::Off => {}
            PackMode::AlwaysOn => {
                let tool_list: Vec<String> = srv
                    .cached_tools
                    .iter()
                    .take(16)
                    .map(|t| format!("  * `{}`: {}", t.name, t.description.chars().take(80).collect::<String>()))
                    .collect();
                active_blocks.push(format!(
                    "- [mcp:{}|常驻] {} ({} 工具，调用 `mcp_call(server_id=\"{}\", tool_name, arguments)`)\n{}",
                    srv.id,
                    srv.name,
                    srv.cached_tools.len(),
                    srv.id,
                    if tool_list.is_empty() { "  * (尚未探测工具列表)".into() } else { tool_list.join("\n") }
                ));
            }
            PackMode::Manifest if mounted_ids.contains(&pk) => {
                let tool_list: Vec<String> = srv
                    .cached_tools
                    .iter()
                    .take(16)
                    .map(|t| format!("  * `{}`: {}", t.name, t.description.chars().take(80).collect::<String>()))
                    .collect();
                active_blocks.push(format!(
                    "- [mcp:{}|已按需挂载] {} ({} 工具，调用 `mcp_call`)\n{}",
                    srv.id,
                    srv.name,
                    srv.cached_tools.len(),
                    if tool_list.is_empty() { "  * (尚未探测)".into() } else { tool_list.join("\n") }
                ));
            }
            PackMode::Manifest => {
                let names: Vec<&str> = srv.cached_tools.iter().take(5).map(|t| t.name.as_str()).collect();
                manifest_lines.push(format!(
                    "- {} ({} · {} 个工具: {}) — 需要时调用 use_pack(\"{}\") 展开",
                    pk,
                    srv.name,
                    srv.cached_tools.len(),
                    if names.is_empty() { "待探测".into() } else { names.join(", ") },
                    pk
                ));
            }
        }
    }

    let mut out = String::new();
    if !active_blocks.is_empty() {
        out.push_str("【已激活外部 MCP 工具服务】\n");
        out.push_str(&active_blocks.join("\n"));
        out.push('\n');
    }
    if !manifest_lines.is_empty() {
        out.push_str("【按需外部 MCP 清单（每服仅占 1 行，节省 Token）】\n");
        out.push_str(&manifest_lines.join("\n"));
    }
    out.trim().to_string()
}
