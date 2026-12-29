//! Pure-Rust Lightweight Browser Operations Engine (Zero Electron / Zero Node / Zero Playwright):
//! - `browser_fetch`: Fast pure-Rust HTTP GET + HTML-to-text, `<title>` & links extractor
//! - `browser_inspect`: Native local Chromium/Edge `--headless=new --dump-dom` JS-rendered DOM + optional PNG screenshot -> Vision!
//! - `browser_open`: Opens URL in user's visible system browser

use super::shell::run_child_bounded_timeout;
use super::vision::load_image_attachment;
use super::{err_outcome, ToolRunOutcome};
use futures_util::StreamExt;
use regex::Regex;
use serde_json::Value;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;
use uuid::Uuid;

fn is_blocked_ssrf_ipv4(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    // Block cloud IMDS / link-local 169.254.0.0/16 and unspecified 0.0.0.0/8 (allow 127.0.0.0/8 localhost dev servers)
    (o[0] == 169 && o[1] == 254) || o[0] == 0
}

fn parse_obfuscated_ipv4(host: &str) -> Option<Ipv4Addr> {
    if let Ok(v4) = host.parse::<Ipv4Addr>() {
        return Some(v4);
    }
    // Single 32-bit decimal or hex IPv4 (e.g. `2852039166` or `0xa9fea9fe` -> 169.254.169.254)
    if let Some(hex) = host.strip_prefix("0x") {
        if let Ok(n) = u32::from_str_radix(hex, 16) {
            return Some(Ipv4Addr::from(n));
        }
    } else if host.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(n) = host.parse::<u32>() {
            return Some(Ipv4Addr::from(n));
        }
    }
    // Dotted octal/hex octets (e.g. `0251.0376.0251.0376` or `0xa9.0xfe.0xa9.0xfe`)
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() == 4 {
        let mut octs = [0u8; 4];
        for (i, p) in parts.iter().enumerate() {
            let val = if let Some(h) = p.strip_prefix("0x") {
                u32::from_str_radix(h, 16).ok()?
            } else if p.len() > 1 && p.starts_with('0') {
                u32::from_str_radix(p, 8).ok()?
            } else {
                p.parse::<u32>().ok()?
            };
            if val > 255 {
                return None;
            }
            octs[i] = val as u8;
        }
        return Some(Ipv4Addr::from(octs));
    }
    None
}

pub fn validate_http_url(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("仅允许 http:// 或 https:// 协议 URL".into());
    }
    if u.len() > 2048 || u.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL 格式非法或包含控制字符".into());
    }
    let after_scheme = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
        .unwrap_or("");
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host_low = if host_port.starts_with('[') {
        host_port.split(']').next().unwrap_or("").trim_start_matches('[').to_ascii_lowercase()
    } else {
        host_port.split(':').next().unwrap_or("").to_ascii_lowercase()
    };
    if host_low.is_empty() {
        return Err("URL 缺少合法主机名".into());
    }
    // Block cloud IMDS / link-local metadata SSRF endpoints (including decimal/hex/octal & IPv6-mapped IPv4)
    if host_low == "169.254.169.254"
        || host_low == "metadata.google.internal"
        || host_low == "metadata.goog"
        || host_low.contains("169.254.169.254")
        || host_low == "fd00:ec2::254"
    {
        return Err(format!("SSRF 安全拦截：禁止访问云元数据内网地址 ({})", host_low));
    }
    if let Some(v4) = parse_obfuscated_ipv4(&host_low) {
        if is_blocked_ssrf_ipv4(v4) {
            return Err(format!("SSRF 安全拦截：禁止访问保留/云元数据 IPv4 ({})", v4));
        }
    }
    if let Ok(IpAddr::V6(v6)) = host_low.parse::<IpAddr>() {
        if let Some(mapped_v4) = v6.to_ipv4_mapped() {
            if is_blocked_ssrf_ipv4(mapped_v4) {
                return Err(format!("SSRF 安全拦截：禁止访问 IPv6 映射元数据地址 ({})", host_low));
            }
        }
        let seg0 = v6.segments()[0];
        if (seg0 & 0xffc0) == 0xfe80 || v6.is_unspecified() {
            return Err(format!("SSRF 安全拦截：禁止访问链路本地/未指定 IPv6 ({})", host_low));
        }
    }
    Ok(u.to_string())
}

fn shared_browser_http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            let redirect_policy = reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 {
                    return attempt.error("重定向次数超过 5 次上限");
                }
                if let Err(reason) = validate_http_url(attempt.url().as_str()) {
                    return attempt.error(reason);
                }
                attempt.follow()
            });
            reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .connect_timeout(Duration::from_secs(8))
                .redirect(redirect_policy)
                .tcp_nodelay(true)
                .user_agent(concat!("XyzCode/", env!("CARGO_PKG_VERSION"), " (Pure-Rust)"))
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Locates an already-installed system Chromium/Edge/Chrome binary (0 MB bundled overhead!).
pub fn find_local_chromium() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(target_os = "windows") {
        &[
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ]
    } else {
        &[
            "/usr/bin/google-chrome",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/microsoft-edge",
        ]
    };
    candidates.iter().map(PathBuf::from).find(|p| p.exists())
}

/// Strips `<script>`, `<style>`, HTML tags and normalizes whitespace into crisp readable text + `<title>`.
pub fn html_to_clean_text(html: &str) -> (String, String, Vec<String>) {
    static TITLE_RE: OnceLock<Regex> = OnceLock::new();
    static STRIP_BLK_RE: OnceLock<Regex> = OnceLock::new();
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    static HREF_RE: OnceLock<Regex> = OnceLock::new();

    let title = TITLE_RE
        .get_or_init(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap())
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| decode_basic_entities(m.as_str()).trim().to_string())
        .unwrap_or_default();

    let links: Vec<String> = HREF_RE
        .get_or_init(|| Regex::new(r#"(?i)href=["'](https?://[^"'\s>]+)["']"#).unwrap())
        .captures_iter(html)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .take(20)
        .collect();

    let no_scripts = STRIP_BLK_RE
        .get_or_init(|| Regex::new(r"(?is)<(script|style|noscript|svg)[^>]*>.*?</(script|style|noscript|svg)>").unwrap())
        .replace_all(html, " ");
    let no_tags = TAG_RE
        .get_or_init(|| Regex::new(r"(?is)<[^>]+>").unwrap())
        .replace_all(&no_scripts, "\n");

    let decoded = decode_basic_entities(&no_tags);
    let cleaned: String = decoded
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    (title, cleaned, links)
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

/// Fast pure-Rust HTTP page fetch (`browser_fetch`), returning status, title, clean text & links.
pub fn run_browser_fetch(args: &Value) -> ToolRunOutcome {
    let raw_url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
    let url = match validate_http_url(raw_url) {
        Ok(u) => u,
        Err(e) => return err_outcome(e),
    };

    // Execute reqwest on a dedicated short-lived thread/runtime so this works inside OR outside tokio!
    let fetch_res: Result<(u16, String, String), String> = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        rt.block_on(async move {
            let client = shared_browser_http_client()?;
            let resp = client.get(&url).send().await.map_err(|e| format!("HTTP 请求失败: {}", e))?;
            let status = resp.status().as_u16();
            let ct = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            // Stream with strict 2MB memory ceiling so huge pages/downloads never OOM!
            let mut stream = resp.bytes_stream();
            let mut buf = Vec::new();
            const MAX_FETCH_BYTES: usize = 2 * 1024 * 1024;
            while let Some(chunk) = stream.next().await {
                let bytes = chunk.map_err(|e| format!("读取响应体失败: {}", e))?;
                let remain = MAX_FETCH_BYTES.saturating_sub(buf.len());
                if remain == 0 {
                    break;
                }
                buf.extend_from_slice(&bytes[..bytes.len().min(remain)]);
            }
            let body = String::from_utf8_lossy(&buf).to_string();
            Ok((status, ct, body))
        })
    })
    .join()
    .map_err(|_| "HTTP 抓取线程异常".to_string())
    .and_then(|r| r);

    match fetch_res {
        Ok((status, ct, body)) => {
            let raw_len = body.len();
            let out = if ct.to_lowercase().contains("html") || body.trim_start().starts_with('<') {
                let (title, text, links) = html_to_clean_text(&body);
                let mut buf = format!("HTTP {} | 标题: {}\n\n", status, if title.is_empty() { "(无标题)" } else { &title });
                buf.push_str(&text.chars().take(12_000).collect::<String>());
                if !links.is_empty() {
                    buf.push_str("\n\n[页面外链节选]\n");
                    for l in links.iter().take(10) {
                        buf.push_str(&format!("- {}\n", l));
                    }
                }
                buf
            } else {
                format!("HTTP {} ({})\n\n{}", status, ct, body.chars().take(12_000).collect::<String>())
            };
            let comp_len = out.len();
            ToolRunOutcome {
                ok: (200..400).contains(&status),
                blocked_high_stakes: None,
                output_for_model: out.clone(),
                raw_output_for_human: out,
                summary: format!("抓取 HTTP {}", status),
                raw_chars: raw_len,
                compressed_chars: comp_len,
                attached_images: vec![],
            }
        }
        Err(e) => err_outcome(e),
    }
}

/// JS-rendered headless Chromium/Edge DOM dump + optional screenshot directly piped into Vision!
pub fn run_browser_inspect(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let raw_url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
    let url = match validate_http_url(raw_url) {
        Ok(u) => u,
        Err(e) => return err_outcome(e),
    };
    let take_screenshot = args.get("screenshot").and_then(|v| v.as_bool()).unwrap_or(false);
    let Some(chrome_bin) = find_local_chromium() else {
        return err_outcome("未检测到本机 Edge/Chrome，可先改用 `browser_fetch` 抓取静态内容".into());
    };

    let tmp_profile = std::env::temp_dir().join(format!("focusdeck-chrome-{}", &Uuid::new_v4().to_string()[..8]));
    let _ = std::fs::create_dir_all(&tmp_profile);
    let user_data_arg = format!("--user-data-dir={}", tmp_profile.display());

    // 1. Dump JS-rendered DOM with rock-solid zero-hang headless flags + 1 cold-start retry
    let dom_args = [
        "--headless=new",
        "--disable-gpu",
        "--no-sandbox",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--disable-default-apps",
        "--mute-audio",
        "--virtual-time-budget=2500",
        &user_data_arg,
        "--dump-dom",
        &url,
    ];
    let mut dom_html = run_chromium_cmd(&chrome_bin, &dom_args, 25);
    if dom_html.is_err() {
        dom_html = run_chromium_cmd(&chrome_bin, &dom_args, 25);
    }

    let mut attached = Vec::new();
    let mut shot_note = String::new();
    if take_screenshot && dom_html.is_ok() {
        let shot_dir = cwd.join(".focusdeck-captures");
        let _ = std::fs::create_dir_all(&shot_dir);
        let shot_path = shot_dir.join(format!("web_{}.png", &Uuid::new_v4().to_string()[..8]));
        let tmp_profile_shot = std::env::temp_dir().join(format!("focusdeck-chrome-shot-{}", &Uuid::new_v4().to_string()[..8]));
        let _ = std::fs::create_dir_all(&tmp_profile_shot);
        let shot_user_data = format!("--user-data-dir={}", tmp_profile_shot.display());
        let shot_arg = format!("--screenshot={}", shot_path.display());
        let _ = run_chromium_cmd(
            &chrome_bin,
            &[
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-sync",
                "--disable-default-apps",
                "--mute-audio",
                "--window-size=1280,800",
                "--virtual-time-budget=2500",
                &shot_user_data,
                &shot_arg,
                &url,
            ],
            25,
        );
        let _ = std::fs::remove_dir_all(&tmp_profile_shot);
        if let Ok(att) = load_image_attachment(&shot_path, Some(&format!("browser:{}", url))) {
            shot_note = format!("\n[已捕获网页视觉截图 {}x{} -> {}]", att.width, att.height, shot_path.display());
            attached.push(att);
        }
    }
    let _ = std::fs::remove_dir_all(&tmp_profile);

    match dom_html {
        Ok(html) => {
            let raw_len = html.len();
            let (title, text, links) = html_to_clean_text(&html);
            let mut out = format!(
                "JS 渲染 DOM 抓取成功 | 标题: {}{}\n\n{}",
                if title.is_empty() { "(无标题)" } else { &title },
                shot_note,
                text.chars().take(12_000).collect::<String>()
            );
            if !links.is_empty() {
                out.push_str("\n\n[链接节选]\n");
                for l in links.iter().take(8) {
                    out.push_str(&format!("- {}\n", l));
                }
            }
            let comp_len = out.len();
            ToolRunOutcome {
                ok: true,
                blocked_high_stakes: None,
                output_for_model: out.clone(),
                raw_output_for_human: out,
                summary: format!(
                    "浏览器渲染{}",
                    if attached.is_empty() { "" } else { " + 截图" }
                ),
                raw_chars: raw_len,
                compressed_chars: comp_len,
                attached_images: attached,
            }
        }
        Err(e) => err_outcome(e),
    }
}

/// Opens a URL in the user's visible default browser.
pub fn run_browser_open(args: &Value) -> ToolRunOutcome {
    let raw_url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
    let url = match validate_http_url(raw_url) {
        Ok(u) => u,
        Err(e) => return err_outcome(e),
    };
    let res = if cfg!(target_os = "windows") {
        // Avoid `cmd /C start` so `&` in query strings can NEVER cause shell command injection!
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &url])
            .spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(&url).spawn()
    } else {
        Command::new("xdg-open").arg(&url).spawn()
    };
    match res {
        Ok(_) => {
            let msg = format!("已在系统默认浏览器打开: {}", url);
            ToolRunOutcome {
                ok: true,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: "打开浏览器".into(),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![],
            }
        }
        Err(e) => err_outcome(format!("打开系统浏览器失败: {}", e)),
    }
}

fn run_chromium_cmd(bin: &Path, args: &[&str], timeout_secs: u64) -> Result<String, String> {
    let child = Command::new(bin)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("启动无头浏览器失败: {}", e))?;

    let (_, _, stdout, stderr, timed_out) =
        run_child_bounded_timeout(child, timeout_secs, 4 * 1024 * 1024)?;
    if timed_out {
        return Err(format!("无头浏览器执行超过 {} 秒已超时终止", timeout_secs));
    }
    let html = String::from_utf8_lossy(&stdout).to_string();
    if html.trim().is_empty() && !stderr.is_empty() {
        let err_s = String::from_utf8_lossy(&stderr).chars().take(240).collect::<String>();
        return Err(format!("无头浏览器未返回 DOM: {}", err_s));
    }
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::validate_http_url;

    #[test]
    fn test_ssrf_blocks_obfuscated_and_ipv6_mapped_metadata_ips() {
        for bad in [
            "http://169.254.169.254/latest/meta-data",
            "http://2852039166/latest/meta-data",
            "http://0xa9fea9fe/latest/meta-data",
            "http://0251.0376.0251.0376/latest/meta-data",
            "http://[::ffff:169.254.169.254]/latest/meta-data",
            "http://[fe80::1]/",
            "http://0.0.0.0:8080/",
        ] {
            assert!(validate_http_url(bad).is_err(), "must block SSRF URL: {}", bad);
        }
        assert!(validate_http_url("http://127.0.0.1:3000/api").is_ok());
        assert!(validate_http_url("https://example.com/docs").is_ok());
    }
}
