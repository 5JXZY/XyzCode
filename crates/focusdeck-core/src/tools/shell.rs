//! Sandboxed Shell Execution Engine with Hard Timeout Termination, Secret Proxy & ACI Dual-Track Compression.

use super::{build_sanitized_shell_env, detect_high_stakes, ToolRunOutcome};
use crate::goldmines::compress_tool_output_aci;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const DEFAULT_SHELL_TIMEOUT_SECS: u64 = 45;

pub fn execute_sandboxed_shell(cwd: &Path, command: &str, enforce_guardrails: bool) -> ToolRunOutcome {
    execute_sandboxed_shell_with_secrets(
        cwd,
        command,
        enforce_guardrails,
        DEFAULT_SHELL_TIMEOUT_SECS,
        &HashMap::new(),
    )
}

pub fn execute_sandboxed_shell_with_timeout(
    cwd: &Path,
    command: &str,
    enforce_guardrails: bool,
    timeout_secs: u64,
) -> ToolRunOutcome {
    execute_sandboxed_shell_with_secrets(
        cwd,
        command,
        enforce_guardrails,
        timeout_secs,
        &HashMap::new(),
    )
}

const MAX_SHELL_PIPE_BYTES: usize = 2 * 1024 * 1024;

/// Kills an entire child process tree on Windows (`taskkill /T /F`) so timed-out shells/browsers never leave zombie children.
pub(crate) fn kill_process_tree(child: &mut std::process::Child) {
    #[cfg(target_os = "windows")]
    {
        let pid = child.id().to_string();
        let _ = Command::new("taskkill")
            .args(["/PID", &pid, "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn read_pipe_bounded<R: Read>(mut reader: R, cap: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chunk = [0u8; 8192];
    let mut truncated = false;
    loop {
        match reader.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if out.len() < cap {
                    let take = n.min(cap - out.len());
                    out.extend_from_slice(&chunk[..take]);
                    if take < n {
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
        }
    }
    if truncated {
        out.extend_from_slice("\n...[输出超过 2MB 保护上限已安全截断]...".as_bytes());
    }
    out
}

/// Drains stdout & stderr concurrently with a bounded memory cap, enforcing a hard wall-clock timeout
/// and killing the entire process tree on timeout (`taskkill /T /F` on Windows).
/// Shared across `tools/shell.rs`, `tools/browser.rs`, and `tools/desktop.rs` (zero duplication!).
pub(crate) fn run_child_bounded_timeout(
    mut child: std::process::Child,
    timeout_secs: u64,
    cap_bytes: usize,
) -> Result<(bool, i32, Vec<u8>, Vec<u8>, bool), String> {
    let out_handle = child
        .stdout
        .take()
        .map(|s| std::thread::spawn(move || read_pipe_bounded(s, cap_bytes)));
    let err_handle = child
        .stderr
        .take()
        .map(|s| std::thread::spawn(move || read_pipe_bounded(s, cap_bytes)));

    let deadline = Instant::now() + Duration::from_secs(timeout_secs.clamp(1, 300));
    let mut timed_out = false;
    let (ok, status_code) = loop {
        match child.try_wait() {
            Ok(Some(st)) => break (st.success(), st.code().unwrap_or(-1)),
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    kill_process_tree(&mut child);
                    break (false, -124);
                }
                std::thread::sleep(Duration::from_millis(35));
            }
            Err(e) => {
                kill_process_tree(&mut child);
                return Err(format!("等待子进程失败: {}", e));
            }
        }
    };

    let stdout_bytes = out_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    let stderr_bytes = err_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok((ok, status_code, stdout_bytes, stderr_bytes, timed_out))
}

/// Executes a sandboxed shell command with static least-privilege `$XYZ_SECRET_*` injection
/// and automatic plaintext secret redaction from stdout/stderr.
pub fn execute_sandboxed_shell_with_secrets(
    cwd: &Path,
    command: &str,
    enforce_guardrails: bool,
    timeout_secs: u64,
    injected_secrets: &HashMap<String, String>,
) -> ToolRunOutcome {
    execute_sandboxed_shell_with_env(
        cwd,
        command,
        enforce_guardrails,
        timeout_secs,
        &HashMap::new(),
        injected_secrets,
    )
}

/// Executes a sandboxed shell command separating non-secret `extra_env` (e.g. `PORT`/`VITE_PORT`/`XYZ_SLOT`)
/// from sensitive `secret_env` (vault secrets) so port numbers in output are NEVER corrupted as `[REDACTED:PORT]`.
pub fn execute_sandboxed_shell_with_env(
    cwd: &Path,
    command: &str,
    enforce_guardrails: bool,
    timeout_secs: u64,
    extra_env: &HashMap<String, String>,
    secret_env: &HashMap<String, String>,
) -> ToolRunOutcome {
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
                attached_images: vec![],
            };
        }
    }

    let mut env_map = build_sanitized_shell_env();
    for (k, v) in extra_env {
        env_map.insert(k.clone(), v.clone());
    }
    for (k, v) in secret_env {
        env_map.insert(k.clone(), v.clone());
    }
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("powershell.exe");
        // Force UTF-8 output encoding on Chinese/non-UTF8 Windows consoles so error diagnostics are never garbled!
        let utf8_wrapped = format!(
            "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); $OutputEncoding = [Console]::OutputEncoding; {}",
            command
        );
        c.args(["-NoProfile", "-NonInteractive", "-Command", &utf8_wrapped]);
        c
    } else {
        let mut c = Command::new("/bin/sh");
        c.args(["-lc", command]);
        c
    };
    cmd.current_dir(cwd)
        .env_clear()
        .envs(env_map)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let msg = format!("命令启动失败: {}", e);
            return ToolRunOutcome {
                ok: false,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: "启动失败".into(),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![],
            };
        }
    };

    let (_, status_code, stdout_bytes, stderr_bytes, timed_out) =
        match run_child_bounded_timeout(child, timeout_secs, MAX_SHELL_PIPE_BYTES) {
            Ok(v) => v,
            Err(e) => {
                return ToolRunOutcome {
                    ok: false,
                    blocked_high_stakes: None,
                    output_for_model: e.clone(),
                    raw_output_for_human: e,
                    summary: "等待失败".into(),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![],
                };
            }
        };

    let mut raw = String::from_utf8_lossy(&stdout_bytes).to_string();
    let stderr = String::from_utf8_lossy(&stderr_bytes);
    if !stderr.is_empty() {
        if !raw.is_empty() {
            raw.push('\n');
        }
        raw.push_str(&stderr);
    }

    // Never echo injected vault secrets back to the LLM or terminal history (non-secret extra_env is NOT redacted)!
    for (k, v) in secret_env {
        if v.len() >= 4 && raw.contains(v) {
            raw = raw.replace(v, &format!("[REDACTED:{}]", k));
        }
    }

    if timed_out {
        let msg = format!(
            "命令执行超时（超过 {} 秒已被安全强杀，防止 Agent 死锁）\n部分输出:\n{}",
            timeout_secs,
            raw.chars().take(1_500).collect::<String>()
        );
        return ToolRunOutcome {
            ok: false,
            blocked_high_stakes: None,
            output_for_model: msg.clone(),
            raw_output_for_human: msg,
            summary: format!("超时强杀 ({}s)", timeout_secs),
            raw_chars: raw.len(),
            compressed_chars: raw.len().min(1_500),
            attached_images: vec![],
        };
    }

    let aci = compress_tool_output_aci(command, status_code, &raw);
    ToolRunOutcome {
        ok: status_code == 0,
        blocked_high_stakes: None,
        output_for_model: aci.for_model,
        raw_output_for_human: raw,
        summary: format!("exit {}", status_code),
        raw_chars: aci.raw_chars,
        compressed_chars: aci.compressed_chars,
        attached_images: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extra_env_ports_not_redacted_while_secrets_are_redacted() {
        let mut extra = HashMap::new();
        extra.insert("PORT".into(), "3000".into());
        extra.insert("VITE_PORT".into(), "5173".into());
        let mut secrets = HashMap::new();
        secrets.insert("XYZ_SECRET_API".into(), "super_secret_token_99".into());

        let cmd = if cfg!(target_os = "windows") {
            "Write-Output \"http://localhost:$env:PORT token=$env:XYZ_SECRET_API\""
        } else {
            "echo \"http://localhost:$PORT token=$XYZ_SECRET_API\""
        };
        let cwd = std::env::temp_dir();
        let out = execute_sandboxed_shell_with_env(&cwd, cmd, true, 10, &extra, &secrets);
        assert!(out.ok, "shell failed: {}", out.raw_output_for_human);
        assert!(
            out.raw_output_for_human.contains("http://localhost:3000"),
            "port 3000 must NOT be redacted: {}",
            out.raw_output_for_human
        );
        assert!(!out.raw_output_for_human.contains("[REDACTED:PORT]"));
        assert!(!out.raw_output_for_human.contains("super_secret_token_99"));
        assert!(out.raw_output_for_human.contains("[REDACTED:XYZ_SECRET_API]"));
    }
}
