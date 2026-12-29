//! Shared CLI argument parsing, validation, exit helpers & vault passphrase resolution.

use focusdeck_core::local_gateway::DEFAULT_GATEWAY_PORT;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

pub const ENV_VAULT_PASSPHRASE: &str = "XYZCODE_VAULT_PASSPHRASE";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalOpts {
    pub state_dir: Option<PathBuf>,
    pub workspace_dir: Option<PathBuf>,
    pub cmd_args: Vec<String>,
}

pub fn is_help_flag(s: &str) -> bool {
    matches!(s, "--help" | "-h" | "help")
}

pub fn check_subcmd_help(args: &[String], usage: &str) -> bool {
    if args.get(1).is_some_and(|s| is_help_flag(s)) {
        println!("{}", usage);
        true
    } else {
        false
    }
}

pub fn fail_usage(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(2);
}

pub fn fail_err(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(1);
}

pub fn require_non_empty<'a>(val: Option<&'a String>, usage: &str) -> &'a str {
    match val.map(|s| s.trim()) {
        Some(s) if !s.is_empty() => s,
        _ => fail_usage(usage),
    }
}

pub fn require_joined(slice: &[String], usage: &str) -> String {
    let joined = slice.join(" ");
    if joined.trim().is_empty() {
        fail_usage(usage);
    }
    joined
}

/// Parses leading global flags (`--state-dir <DIR>`, `--workspace <DIR>`, `-C <DIR>`)
/// before the subcommand, preserving remaining tokens verbatim as `cmd_args`.
pub fn parse_global_opts(raw_args: &[String]) -> Result<GlobalOpts, String> {
    let mut state_dir = None;
    let mut workspace_dir = None;
    let mut i = 0;

    while i < raw_args.len() {
        let arg = raw_args[i].as_str();
        if arg == "--" {
            i += 1;
            break;
        }
        if arg == "--state-dir" {
            let val = raw_args
                .get(i + 1)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "选项 `--state-dir` 缺少目录参数".to_string())?;
            state_dir = Some(PathBuf::from(val));
            i += 2;
        } else if let Some(val) = arg.strip_prefix("--state-dir=") {
            if val.trim().is_empty() {
                return Err("选项 `--state-dir=` 不能为空".into());
            }
            state_dir = Some(PathBuf::from(val.trim()));
            i += 1;
        } else if matches!(arg, "--workspace" | "-C") {
            let val = raw_args
                .get(i + 1)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("选项 `{}` 缺少目录参数", arg))?;
            workspace_dir = Some(PathBuf::from(val));
            i += 2;
        } else if let Some(val) = arg.strip_prefix("--workspace=").or_else(|| arg.strip_prefix("-C=")) {
            if val.trim().is_empty() {
                return Err("选项 `--workspace=` / `-C=` 不能为空".into());
            }
            workspace_dir = Some(PathBuf::from(val.trim()));
            i += 1;
        } else if arg.starts_with('-') && !matches!(arg, "--help" | "-h" | "--version" | "-V") {
            return Err(format!(
                "未知全局选项 `{}`（支持 `--state-dir <DIR>`、`--workspace <DIR>` / `-C <DIR>`）",
                arg
            ));
        } else {
            break;
        }
    }

    Ok(GlobalOpts {
        state_dir,
        workspace_dir,
        cmd_args: raw_args[i..].to_vec(),
    })
}

/// Normalizes a workspace directory path, verifying it exists and is a directory.
pub fn resolve_existing_dir(raw: &Path) -> Result<PathBuf, String> {
    if !raw.exists() {
        return Err(format!("工作区目录不存在: {}", raw.display()));
    }
    if !raw.is_dir() {
        return Err(format!("指定路径不是目录: {}", raw.display()));
    }
    let abs = std::fs::canonicalize(raw).unwrap_or_else(|_| raw.to_path_buf());
    let s = abs.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        Ok(PathBuf::from(stripped))
    } else {
        Ok(abs)
    }
}

/// Parses `xyzcode gateway start` bind options:
/// supports default, `<port>`, `<host:port>`, `--port <N>`, `-p <N>`, `--port=<N>`, `--bind <addr>`.
pub fn parse_gateway_bind_args(args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        return Ok(format!("127.0.0.1:{}", DEFAULT_GATEWAY_PORT));
    }
    let first = args[0].as_str();
    if matches!(first, "--port" | "-p") {
        let port_s = args
            .get(1)
            .ok_or_else(|| format!("选项 `{}` 缺少端口号（1-65535）", first))?;
        if args.len() > 2 {
            return Err(format!("多余参数: {}", args[2..].join(" ")));
        }
        return parse_port_to_loopback(port_s);
    }
    if let Some(port_s) = first
        .strip_prefix("--port=")
        .or_else(|| first.strip_prefix("-p="))
    {
        if args.len() > 1 {
            return Err(format!("多余参数: {}", args[1..].join(" ")));
        }
        return parse_port_to_loopback(port_s);
    }
    if matches!(first, "--bind" | "-b") {
        let addr_s = args
            .get(1)
            .ok_or_else(|| format!("选项 `{}` 缺少监听地址（如 127.0.0.1:17830）", first))?;
        if args.len() > 2 {
            return Err(format!("多余参数: {}", args[2..].join(" ")));
        }
        return validate_bind_addr(addr_s);
    }
    if let Some(addr_s) = first.strip_prefix("--bind=") {
        if args.len() > 1 {
            return Err(format!("多余参数: {}", args[1..].join(" ")));
        }
        return validate_bind_addr(addr_s);
    }
    if first.starts_with('-') {
        return Err(format!(
            "未知选项 `{}`（用法: xyzcode gateway start [--port <N> | --bind <host:port> | <port>]）",
            first
        ));
    }
    if args.len() > 1 {
        return Err(format!("多余参数: {}", args[1..].join(" ")));
    }
    if first.chars().all(|c| c.is_ascii_digit()) {
        parse_port_to_loopback(first)
    } else {
        validate_bind_addr(first)
    }
}

fn parse_port_to_loopback(raw: &str) -> Result<String, String> {
    let port: u16 = raw
        .trim()
        .parse()
        .ok()
        .filter(|&p| p > 0)
        .ok_or_else(|| format!("无效端口号 `{}`（需为 1-65535 的整数）", raw))?;
    Ok(format!("127.0.0.1:{}", port))
}

fn validate_bind_addr(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    trimmed
        .parse::<SocketAddr>()
        .map(|a| a.to_string())
        .map_err(|_| format!("无效监听地址 `{}`（示例: 127.0.0.1:17830）", raw))
}

pub fn parse_positive_u32(raw: &str, label: &str) -> Result<u32, String> {
    raw.trim()
        .parse::<u32>()
        .ok()
        .filter(|&v| v > 0)
        .ok_or_else(|| format!("无效的{} `{}`（必须为正整数）", label, raw))
}

pub fn parse_positive_usize(raw: &str, label: &str) -> Result<usize, String> {
    raw.trim()
        .parse::<usize>()
        .ok()
        .filter(|&v| v > 0)
        .ok_or_else(|| format!("无效的{} `{}`（必须为正整数）", label, raw))
}

pub fn parse_positive_i64(raw: &str, label: &str) -> Result<i64, String> {
    raw.trim()
        .parse::<i64>()
        .ok()
        .filter(|&v| v > 0)
        .ok_or_else(|| format!("无效的{} `{}`（必须为正整数）", label, raw))
}

/// Parses snooze duration like `24h`, `7d`, or plain hours `12` into positive hours.
pub fn parse_snooze_hours(raw: &str) -> Result<i64, String> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(days_s) = s.strip_suffix('d') {
        let days = parse_positive_i64(days_s, "延后天数")?;
        days.checked_mul(24)
            .ok_or_else(|| format!("延后时长溢出: {}", raw))
    } else if let Some(hours_s) = s.strip_suffix('h') {
        parse_positive_i64(hours_s, "延后小时数")
    } else {
        parse_positive_i64(&s, "延后时长(如 24h / 7d)")
    }
}

/// Reads vault master passphrase from `XYZCODE_VAULT_PASSPHRASE` env var if available.
pub fn env_vault_passphrase() -> Option<String> {
    std::env::var(ENV_VAULT_PASSPHRASE)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
