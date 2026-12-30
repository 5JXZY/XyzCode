//! Pure-Rust Cross-Platform Native Desktop / Computer Operations (Windows / macOS / Linux):
//! - `desktop_windows`: List visible desktop windows (`PID | Process | Title`)
//! - `desktop_screenshot`: Capture live desktop screen as PNG and attach directly to Vision model!
//! - `desktop_clipboard`: Safe read/write OS clipboard
//! - `desktop_action`: Guarded mouse click / keyboard input / hotkey (blocks Alt+F4, Win+R, Ctrl+Alt+Del)

#[cfg(target_os = "windows")]
use super::shell::run_child_bounded_timeout;
use super::vision::load_image_attachment;
use super::{err_outcome, ToolRunOutcome};
#[cfg(target_os = "windows")]
use base64::Engine;
use serde_json::Value;
#[cfg(not(target_os = "windows"))]
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use uuid::Uuid;

/// Runs a Windows PowerShell snippet with forced UTF-8 output encoding and a strict wall-clock timeout
/// (reuses shared `run_child_bounded_timeout` helper to eliminate duplicate pipe/timeout boilerplate).
#[cfg(target_os = "windows")]
fn run_ps_utf8_bounded(script: &str, sta: bool, timeout_secs: u64) -> Result<(bool, String, String), String> {
    let wrapped = format!(
        "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); $OutputEncoding = [Console]::OutputEncoding; {}",
        script
    );
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive"]);
    if sta {
        cmd.arg("-STA");
    }
    cmd.args(["-Command", &wrapped])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = cmd.spawn().map_err(|e| format!("启动 PowerShell 失败: {}", e))?;
    let (ok, _, stdout_b, stderr_b, timed_out) =
        run_child_bounded_timeout(child, timeout_secs.clamp(2, 60), 2 * 1024 * 1024)?;
    if timed_out {
        return Err(format!("桌面操作超时（超过 {} 秒已安全终止）", timeout_secs));
    }
    let stdout = String::from_utf8_lossy(&stdout_b).to_string();
    let stderr = String::from_utf8_lossy(&stderr_b).to_string();
    Ok((ok, stdout, stderr))
}

/// Translates LLM-friendly hotkey strings (`ctrl+c`, `ctrl+shift+p`, `alt+tab`, `enter`) into Windows SendKeys syntax.
pub fn translate_hotkey_to_sendkeys(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.contains('+') && (trimmed.starts_with('^') || trimmed.starts_with('%') || trimmed.starts_with('{')) {
        return trimmed.to_string();
    }
    let parts: Vec<String> = trimmed
        .split('+')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return trimmed.to_string();
    }
    let mut out = String::new();
    for p in parts {
        match p.as_str() {
            "ctrl" | "control" => out.push('^'),
            "alt" | "option" => out.push('%'),
            "shift" => out.push('+'),
            "enter" | "return" => out.push_str("{ENTER}"),
            "esc" | "escape" => out.push_str("{ESC}"),
            "tab" => out.push_str("{TAB}"),
            "backspace" | "bs" => out.push_str("{BACKSPACE}"),
            "del" | "delete" => out.push_str("{DELETE}"),
            "up" => out.push_str("{UP}"),
            "down" => out.push_str("{DOWN}"),
            "left" => out.push_str("{LEFT}"),
            "right" => out.push_str("{RIGHT}"),
            "home" => out.push_str("{HOME}"),
            "end" => out.push_str("{END}"),
            "pgup" | "pageup" => out.push_str("{PGUP}"),
            "pgdn" | "pagedown" => out.push_str("{PGDN}"),
            "space" => out.push(' '),
            f if f.starts_with('f') && f.len() <= 3 && f[1..].chars().all(|c| c.is_ascii_digit()) => {
                out.push_str(&format!("{{{}}}", f.to_ascii_uppercase()));
            }
            other => out.push_str(other),
        }
    }
    out
}

/// Enumerates visible top-level desktop windows (`PID | Process | Window Title`).
pub fn run_desktop_windows() -> ToolRunOutcome {
    #[cfg(target_os = "windows")]
    {
        let script = r#"Get-Process | Where-Object { $_.MainWindowTitle -and $_.MainWindowTitle.Trim().Length -gt 0 } | Select-Object -First 40 Id, ProcessName, MainWindowTitle | ForEach-Object { "$($_.Id) | $($_.ProcessName) | $($_.MainWindowTitle)" }"#;
        match run_ps_utf8_bounded(script, false, 12) {
            Ok((_, stdout, _)) => {
                let txt = stdout.trim().to_string();
                let count = txt.lines().filter(|l| !l.trim().is_empty()).count();
                let out = if txt.is_empty() {
                    "当前无可见桌面顶层窗口（可能处于无桌面会话）。".into()
                } else {
                    format!("当前可见桌面窗口 ({} 个):\n{}", count, txt)
                };
                let len = out.len();
                ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: out.clone(),
                    raw_output_for_human: out,
                    summary: format!("{} 个窗口", count),
                    raw_chars: len,
                    compressed_chars: len,
                    attached_images: vec![],
                }
            }
            Err(e) => err_outcome(format!("获取桌面窗口失败: {}", e)),
        }
    }
    #[cfg(target_os = "macos")]
    {
        let script = r#"tell application "System Events" to get {unix id, name} of every process whose background only is false"#;
        match Command::new("osascript").args(["-e", script]).output() {
            Ok(o) if o.status.success() => {
                let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
                let out = format!("当前可见 macOS 窗口/应用:\n{}", txt);
                let len = out.len();
                ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: out.clone(),
                    raw_output_for_human: out,
                    summary: "macOS 窗口列表".into(),
                    raw_chars: len,
                    compressed_chars: len,
                    attached_images: vec![],
                }
            }
            Ok(o) => err_outcome(format!("获取 macOS 窗口失败: {}", String::from_utf8_lossy(&o.stderr).trim())),
            Err(e) => err_outcome(format!("启动 osascript 失败: {}", e)),
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let res = Command::new("wmctrl").arg("-lp").output();
        match res {
            Ok(o) if o.status.success() => {
                let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
                let count = txt.lines().filter(|l| !l.trim().is_empty()).count();
                let out = format!("当前可见 Linux 窗口 ({} 个):\n{}", count, txt);
                let len = out.len();
                ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: out.clone(),
                    raw_output_for_human: out,
                    summary: format!("{} 个窗口", count),
                    raw_chars: len,
                    compressed_chars: len,
                    attached_images: vec![],
                }
            }
            _ => err_outcome("获取 Linux 窗口列表需要安装 wmctrl（例如 sudo apt install wmctrl）".into()),
        }
    }
}

/// Captures the live desktop screen to a PNG file and attaches it to the Vision pipeline.
pub fn run_desktop_screenshot(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let cap_dir = cwd.join(".focusdeck-captures");
    let _ = std::fs::create_dir_all(&cap_dir);
    let fname = args
        .get("filename")
        .and_then(|v| v.as_str())
        .map(|s| s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')).collect::<String>())
        .filter(|s| s.ends_with(".png") && s.len() > 4)
        .unwrap_or_else(|| format!("screen_{}.png", &Uuid::new_v4().to_string()[..8]));
    let out_path = cap_dir.join(&fname);

    #[cfg(target_os = "windows")]
    let capture_res: Result<(), String> = {
        let escaped_path = out_path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Add-Type -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware();' -Name XyzDpi -Namespace Win32; \
             [Win32.XyzDpi]::SetProcessDPIAware() | Out-Null; \
             Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
             $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; \
             if ($b.Width -le 0 -or $b.Height -le 0) {{ Write-Error 'NO_DESKTOP_SURFACE'; exit 2 }}; \
             $bmp = New-Object System.Drawing.Bitmap($b.Width, $b.Height); \
             $g = [System.Drawing.Graphics]::FromImage($bmp); \
             $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); \
             $bmp.Save('{}', [System.Drawing.Imaging.ImageFormat]::Png); \
             $g.Dispose(); $bmp.Dispose(); \
             Write-Output \"$($b.Width)x$($b.Height)\"",
            escaped_path
        );
        match run_ps_utf8_bounded(&script, false, 15) {
            Ok((true, _, _)) if out_path.exists() => Ok(()),
            Ok((_, _, stderr)) => Err(format!(
                "截屏失败（若运行在锁屏或非交互式后台会话中，Windows 会禁止 GDI CopyFromScreen）: {}",
                stderr.trim().chars().take(180).collect::<String>()
            )),
            Err(e) => Err(format!("启动截屏失败: {}", e)),
        }
    };
    #[cfg(target_os = "macos")]
    let capture_res: Result<(), String> = match Command::new("screencapture")
        .args(["-x", &out_path.to_string_lossy()])
        .output()
    {
        Ok(o) if o.status.success() && out_path.exists() => Ok(()),
        Ok(o) => Err(format!("macOS screencapture 失败（请在系统设置→隐私中授予屏幕录制权限）: {}", String::from_utf8_lossy(&o.stderr).trim())),
        Err(e) => Err(format!("启动 screencapture 失败: {}", e)),
    };
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let capture_res: Result<(), String> = {
        let p_str = out_path.to_string_lossy().to_string();
        let ok = Command::new("grim").arg(&p_str).status().map(|s| s.success()).unwrap_or(false)
            || Command::new("scrot").arg(&p_str).status().map(|s| s.success()).unwrap_or(false)
            || Command::new("import").args(["-window", "root", &p_str]).status().map(|s| s.success()).unwrap_or(false);
        if ok && out_path.exists() {
            Ok(())
        } else {
            Err("Linux 截屏需要安装 grim (Wayland) 或 scrot / ImageMagick (X11)".into())
        }
    };

    match capture_res {
        Ok(()) => match load_image_attachment(&out_path, Some(&fname)) {
            Ok(att) => {
                let msg = format!(
                    "已截取实时桌面画面 ({}x{} · {:.1} KB -> {})，并已自动附加到视觉识图上下文。",
                    att.width,
                    att.height,
                    att.bytes_len as f64 / 1024.0,
                    out_path.display()
                );
                ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: msg.clone(),
                    raw_output_for_human: msg,
                    summary: format!("截屏 {}x{}", att.width, att.height),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![att],
                }
            }
            Err(e) => err_outcome(e),
        },
        Err(e) => err_outcome(e),
    }
}

/// XyzCode clipboard upgrade: reads an image directly from OS clipboard (Windows / macOS / Linux)
/// and converts it into a Vision `ImageAttachment` for instant 1-click / `Ctrl+Shift+V` multimodal paste!
pub fn paste_clipboard_image_attachment(cwd: &Path) -> Result<super::vision::ImageAttachment, String> {
    let cap_dir = cwd.join(".focusdeck-captures");
    let _ = std::fs::create_dir_all(&cap_dir);
    let fname = format!("clip_{}.png", &Uuid::new_v4().to_string()[..8]);
    let out_path = cap_dir.join(&fname);

    #[cfg(target_os = "windows")]
    {
        let escaped = out_path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
             $img = [System.Windows.Forms.Clipboard]::GetImage(); \
             if ($null -eq $img) {{ Write-Output 'NO_CLIPBOARD_IMAGE'; exit 3 }}; \
             $img.Save('{}', [System.Drawing.Imaging.ImageFormat]::Png); \
             $img.Dispose(); Write-Output 'OK'",
            escaped
        );
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", &script])
            .output()
            .map_err(|e| format!("读取剪贴板图片失败: {}", e))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        if stdout.contains("NO_CLIPBOARD_IMAGE") || !out_path.exists() {
            return Err("剪贴板中当前没有图片（请先截图或复制一张图片）".into());
        }
    }
    #[cfg(target_os = "macos")]
    {
        let p_str = out_path.to_string_lossy().to_string();
        let ok_pngpaste = Command::new("pngpaste").arg(&p_str).status().map(|s| s.success()).unwrap_or(false);
        if !ok_pngpaste {
            let esc = p_str.replace('\\', "\\\\").replace('"', "\\\"");
            let osa = format!(
                "set f to open for access POSIX file \"{}\" with write permission\n\
                 try\nset img to the clipboard as «class PNGf»\nwrite img to f\nclose access f\n\
                 on error\nclose access f\nerror \"NO_IMG\"\nend try",
                esc
            );
            let _ = Command::new("osascript").args(["-e", &osa]).output();
        }
        if !out_path.exists() || std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0) == 0 {
            let _ = std::fs::remove_file(&out_path);
            return Err("剪贴板中当前没有 PNG 图片（请先截图或复制一张图片）".into());
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let bytes = Command::new("wl-paste")
            .args(["-t", "image/png"])
            .output()
            .ok()
            .filter(|o| o.status.success() && !o.stdout.is_empty())
            .or_else(|| {
                Command::new("xclip")
                    .args(["-selection", "clipboard", "-t", "image/png", "-o"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success() && !o.stdout.is_empty())
            })
            .map(|o| o.stdout)
            .ok_or_else(|| "剪贴板中当前没有图片（Linux 需 wl-paste 或 xclip）".to_string())?;
        std::fs::write(&out_path, bytes).map_err(|e| format!("保存剪贴板图片失败: {}", e))?;
    }
    load_image_attachment(&out_path, Some(&fname))
}

/// Opens native OS file manager selecting `target_path`,
/// NEVER hiding the Explorer window and cleanly handling non-ASCII / Chinese file paths!
pub fn reveal_in_file_manager(target_path: &Path) -> Result<String, String> {
    if !target_path.exists() {
        return Err(format!("路径不存在: {}", target_path.display()));
    }
    #[cfg(target_os = "windows")]
    {
        let p_str = target_path.to_string_lossy().replace('/', "\\");
        let mut cmd = Command::new("explorer.exe");
        if target_path.is_file() {
            cmd.arg(format!("/select,{}", p_str));
        } else {
            cmd.arg(&p_str);
        }
        cmd.spawn()
            .map_err(|e| format!("打开资源管理器失败: {}", e))?;
        Ok(format!("已在文件资源管理器中定位：{}", target_path.display()))
    }
    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("open");
        if target_path.is_file() {
            cmd.arg("-R").arg(target_path);
        } else {
            cmd.arg(target_path);
        }
        cmd.spawn().map_err(|e| format!("打开 Finder 失败: {}", e))?;
        Ok(format!("已在 Finder 中打开：{}", target_path.display()))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let dir = if target_path.is_file() {
            target_path.parent().unwrap_or(target_path)
        } else {
            target_path
        };
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
        Ok(format!("已在文件管理器中打开：{}", dir.display()))
    }
}

/// Safe OS clipboard read/write (`action: "read" | "write"` — Windows / macOS / Linux).
pub fn run_desktop_clipboard(args: &Value) -> ToolRunOutcome {
    let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("read");
    #[cfg(target_os = "windows")]
    match action {
        "read" => match run_ps_utf8_bounded("Get-Clipboard -Raw", true, 10) {
            Ok((true, stdout, _)) => {
                let preview: String = stdout.chars().take(4_000).collect();
                let len = preview.len();
                ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: preview.clone(),
                    raw_output_for_human: preview,
                    summary: format!("读取剪贴板 ({} chars)", len),
                    raw_chars: len,
                    compressed_chars: len,
                    attached_images: vec![],
                }
            }
            Ok((false, _, stderr)) => err_outcome(format!("读取剪贴板失败: {}", stderr.trim())),
            Err(e) => err_outcome(format!("读取剪贴板失败: {}", e)),
        },
        "write" => {
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let b64 = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
            let script = format!(
                "$t = [System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String('{}')); Set-Clipboard -Value $t",
                b64
            );
            match run_ps_utf8_bounded(&script, true, 10) {
                Ok((true, _, _)) => {
                    let msg = format!("已写入系统剪贴板 ({} chars)", text.chars().count());
                    ToolRunOutcome {
                        ok: true,
                        blocked_high_stakes: None,
                        output_for_model: msg.clone(),
                        raw_output_for_human: msg,
                        summary: "写入剪贴板".into(),
                        raw_chars: 0,
                        compressed_chars: 0,
                        attached_images: vec![],
                    }
                }
                Ok((false, _, stderr)) => err_outcome(format!("写入剪贴板失败: {}", stderr.trim())),
                Err(e) => err_outcome(format!("写入剪贴板失败: {}", e)),
            }
        }
        _ => err_outcome("action 必须为 read 或 write".into()),
    }
    #[cfg(not(target_os = "windows"))]
    match action {
        "read" => {
            let out = if cfg!(target_os = "macos") {
                Command::new("pbpaste").output()
            } else {
                Command::new("wl-paste")
                    .output()
                    .or_else(|_| Command::new("xclip").args(["-o", "-selection", "clipboard"]).output())
            };
            match out {
                Ok(o) if o.status.success() => {
                    let preview: String = String::from_utf8_lossy(&o.stdout).chars().take(4_000).collect();
                    let len = preview.len();
                    ToolRunOutcome {
                        ok: true,
                        blocked_high_stakes: None,
                        output_for_model: preview.clone(),
                        raw_output_for_human: preview,
                        summary: format!("读取剪贴板 ({} chars)", len),
                        raw_chars: len,
                        compressed_chars: len,
                        attached_images: vec![],
                    }
                }
                _ => err_outcome("读取剪贴板失败（macOS 需 pbpaste，Linux 需 wl-paste 或 xclip）".into()),
            }
        }
        "write" => {
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let child_res = if cfg!(target_os = "macos") {
                Command::new("pbcopy").stdin(Stdio::piped()).spawn()
            } else {
                Command::new("wl-copy")
                    .stdin(Stdio::piped())
                    .spawn()
                    .or_else(|_| Command::new("xclip").args(["-selection", "clipboard"]).stdin(Stdio::piped()).spawn())
            };
            match child_res {
                Ok(mut child) => {
                    if let Some(mut stdin) = child.stdin.take() {
                        let _ = stdin.write_all(text.as_bytes());
                    }
                    let _ = child.wait();
                    let msg = format!("已写入系统剪贴板 ({} chars)", text.chars().count());
                    ToolRunOutcome {
                        ok: true,
                        blocked_high_stakes: None,
                        output_for_model: msg.clone(),
                        raw_output_for_human: msg,
                        summary: "写入剪贴板".into(),
                        raw_chars: 0,
                        compressed_chars: 0,
                        attached_images: vec![],
                    }
                }
                Err(e) => err_outcome(format!("写入剪贴板失败: {}", e)),
            }
        }
        _ => err_outcome("action 必须为 read 或 write".into()),
    }
}

/// Hard sensitive-app blacklist (password managers, OS security/settings, credential dialogs).
pub fn is_sensitive_desktop_window(process_or_title: &str) -> Option<&'static str> {
    let low = process_or_title.to_ascii_lowercase();
    let blocked = [
        ("1password", "1Password 密码管理器"),
        ("keepass", "KeePass 密码库"),
        ("bitwarden", "Bitwarden 密码库"),
        ("lastpass", "LastPass 密码库"),
        ("dashlane", "Dashlane 密码库"),
        ("enpass", "Enpass 密码库"),
        ("credentialuibroker", "Windows 凭据认证窗口"),
        ("sechealthui", "Windows 安全中心"),
        ("windows 安全中心", "Windows 安全中心"),
        ("windows security", "Windows 安全中心"),
        ("systemsettings", "Windows 系统设置"),
        ("regedit", "注册表编辑器"),
        ("taskmgr", "任务管理器"),
        ("consent", "UAC 提权确认框"),
    ];
    for (needle, label) in blocked {
        if low.contains(needle) {
            return Some(label);
        }
    }
    None
}

/// Checks the current foreground window on Windows against the hard sensitive-app blacklist.
pub fn check_foreground_sensitive_app() -> Option<String> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let script = r#"Add-Type -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);' -Name XyzFg -Namespace Win32; $h=[Win32.XyzFg]::GetForegroundWindow(); $p=0; [Win32.XyzFg]::GetWindowThreadProcessId($h, [ref]$p) | Out-Null; $proc = Get-Process -Id $p -ErrorAction SilentlyContinue; if ($proc) { "$($proc.ProcessName) | $($proc.MainWindowTitle)" }"#;
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    is_sensitive_desktop_window(&line).map(|label| format!("敏感应用硬屏蔽：当前前台为「{}」（{}），禁止自动桌面交互", label, line))
}

/// Guarded computer input action (`click` / `type` / `hotkey` + `dry_run` verification mode).
#[cfg(not(target_os = "windows"))]
pub fn run_desktop_action(_args: &Value, _enforce_guardrails: bool) -> ToolRunOutcome {
    err_outcome("desktop_action 键鼠模拟当前优先支持 Windows 桌面环境（截屏/剪贴板/窗口枚举已支持三端）".into())
}

#[cfg(target_os = "windows")]
pub fn run_desktop_action(args: &Value, enforce_guardrails: bool) -> ToolRunOutcome {
    let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("");
    let dry_run = args.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(false);

    if enforce_guardrails && !dry_run {
        if let Some(reason) = check_foreground_sensitive_app() {
            return ToolRunOutcome {
                ok: false,
                blocked_high_stakes: Some(reason.clone()),
                output_for_model: format!("BLOCKED: {}", reason),
                raw_output_for_human: reason,
                summary: "敏感应用硬屏蔽".into(),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![],
            };
        }
    }

    match action {
        "click" => {
            let x = args.get("x").and_then(|v| v.as_i64()).unwrap_or(-1);
            let y = args.get("y").and_then(|v| v.as_i64()).unwrap_or(-1);
            if !(0..=15_360).contains(&x) || !(0..=8_640).contains(&y) {
                return err_outcome(format!("坐标 ({}, {}) 超出合法桌面范围", x, y));
            }
            if dry_run {
                let msg = format!("[dry_run] 校验通过：准备左键点击屏幕坐标 ({}, {})", x, y);
                return ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: msg.clone(),
                    raw_output_for_human: msg,
                    summary: format!("dry_run click ({},{})", x, y),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![],
                };
            }
            let script = format!(
                "Add-Type -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware(); [DllImport(\"user32.dll\")] public static extern bool SetCursorPos(int X, int Y); [DllImport(\"user32.dll\")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);' -Name FDWin -Namespace Win32; \
                 [Win32.FDWin]::SetProcessDPIAware() | Out-Null; \
                 [Win32.FDWin]::SetCursorPos({}, {}) | Out-Null; \
                 [Win32.FDWin]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); \
                 [Win32.FDWin]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)",
                x, y
            );
            run_ps_action(&script, format!("已点击桌面坐标 ({}, {})", x, y))
        }
        "type" => {
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let char_len = text.chars().count();
            if char_len == 0 || char_len > 2000 {
                return err_outcome("text 长度需在 1..=2000 字符之间".into());
            }
            if dry_run {
                let msg = format!("[dry_run] 校验通过：准备输入 {} 字符", char_len);
                return ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: msg.clone(),
                    raw_output_for_human: msg,
                    summary: "dry_run type".into(),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![],
                };
            }
            // For non-ASCII (e.g. Chinese) or multi-line text, use atomic clipboard paste (save -> UTF-8 paste -> restore)
            // because SendKeys::SendWait drops CJK characters and fails on newlines!
            if !text.is_ascii() || text.contains('\n') || text.contains('\r') {
                let b64 = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
                let script = format!(
                    "Add-Type -AssemblyName System.Windows.Forms; \
                     $prev = $null; try {{ $prev = Get-Clipboard -Raw -ErrorAction SilentlyContinue }} catch {{}}; \
                     $txt = [System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String('{}')); \
                     Set-Clipboard -Value $txt; Start-Sleep -Milliseconds 40; \
                     [System.Windows.Forms.SendKeys]::SendWait('^v'); Start-Sleep -Milliseconds 60; \
                     if ($null -ne $prev) {{ try {{ Set-Clipboard -Value $prev }} catch {{}} }}",
                    b64
                );
                run_ps_action(&script, format!("已向当前焦点窗口输入 {} 字符 (UTF-8)", char_len))
            } else {
                let mut safe = String::with_capacity(text.len() * 2);
                for ch in text.chars() {
                    if matches!(ch, '+' | '^' | '%' | '~' | '(' | ')' | '{' | '}' | '[' | ']') {
                        safe.push('{');
                        safe.push(ch);
                        safe.push('}');
                    } else if ch == '\'' {
                        safe.push_str("''");
                    } else {
                        safe.push(ch);
                    }
                }
                let script = format!(
                    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')",
                    safe
                );
                run_ps_action(&script, format!("已向当前焦点窗口输入 {} 字符", char_len))
            }
        }
        "hotkey" => {
            let keys = args.get("keys").and_then(|v| v.as_str()).unwrap_or("").trim();
            if keys.is_empty() {
                return err_outcome("keys 不能为空".into());
            }
            let low = keys.to_lowercase();
            if enforce_guardrails
                && (low.contains("alt+f4")
                    || low.contains("%{f4}")
                    || low.contains("win+r")
                    || low.contains("ctrl+alt+del")
                    || low.contains("win+l"))
            {
                let msg = format!("高危桌面组合键拦截：禁止自动触发系统级破坏/锁屏热键 ({})", keys);
                return ToolRunOutcome {
                    ok: false,
                    blocked_high_stakes: Some(msg.clone()),
                    output_for_model: format!("BLOCKED: {}", msg),
                    raw_output_for_human: msg,
                    summary: "热键红线拦截".into(),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![],
                };
            }
            let sendkeys_seq = translate_hotkey_to_sendkeys(keys);
            if dry_run {
                let msg = format!("[dry_run] 校验通过：准备发送快捷键 {} (SendKeys: {})", keys, sendkeys_seq);
                return ToolRunOutcome {
                    ok: true,
                    blocked_high_stakes: None,
                    output_for_model: msg.clone(),
                    raw_output_for_human: msg,
                    summary: format!("dry_run hotkey {}", keys),
                    raw_chars: 0,
                    compressed_chars: 0,
                    attached_images: vec![],
                };
            }
            let escaped = sendkeys_seq.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')",
                escaped
            );
            run_ps_action(&script, format!("已发送快捷键 {}", keys))
        }
        _ => err_outcome("desktop_action 的 action 必须为 click / type / hotkey".into()),
    }
}

#[cfg(target_os = "windows")]
fn run_ps_action(script: &str, ok_msg: String) -> ToolRunOutcome {
    match run_ps_utf8_bounded(script, true, 12) {
        Ok((true, _, _)) => ToolRunOutcome {
            ok: true,
            blocked_high_stakes: None,
            output_for_model: ok_msg.clone(),
            raw_output_for_human: ok_msg,
            summary: "桌面操作成功".into(),
            raw_chars: 0,
            compressed_chars: 0,
            attached_images: vec![],
        },
        Ok((false, _, stderr)) => err_outcome(format!(
            "桌面操作执行失败: {}",
            stderr.trim().chars().take(180).collect::<String>()
        )),
        Err(e) => err_outcome(format!("桌面操作启动失败: {}", e)),
    }
}
