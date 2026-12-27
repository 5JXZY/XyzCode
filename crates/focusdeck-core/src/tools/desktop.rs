//! Pure-Rust Native Desktop / Computer Operations (Windows-native with strict high-stakes guardrails):
//! - `desktop_windows`: List visible desktop windows (`PID | Process | Title`)
//! - `desktop_screenshot`: Capture live desktop screen as PNG and attach directly to Vision model!
//! - `desktop_clipboard`: Safe read/write OS clipboard
//! - `desktop_action`: Guarded mouse click / keyboard input / hotkey (blocks Alt+F4, Win+R, Ctrl+Alt+Del)

use super::vision::load_image_attachment;
use super::{err_outcome, ToolRunOutcome};
use serde_json::Value;
use std::path::Path;
use std::process::Command;
use uuid::Uuid;

/// Enumerates visible top-level desktop windows (`PID | Process | Window Title`).
pub fn run_desktop_windows() -> ToolRunOutcome {
    if !cfg!(target_os = "windows") {
        return err_outcome("desktop_windows 当前优先支持 Windows 桌面环境".into());
    }
    let script = r#"Get-Process | Where-Object { $_.MainWindowTitle -and $_.MainWindowTitle.Trim().Length -gt 0 } | Select-Object -First 40 Id, ProcessName, MainWindowTitle | ForEach-Object { "$($_.Id) | $($_.ProcessName) | $($_.MainWindowTitle)" }"#;
    match Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
    {
        Ok(o) => {
            let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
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

/// Captures the live desktop screen to a PNG file and attaches it to the Vision pipeline.
pub fn run_desktop_screenshot(cwd: &Path, args: &Value) -> ToolRunOutcome {
    if !cfg!(target_os = "windows") {
        return err_outcome("desktop_screenshot 当前优先支持 Windows 桌面环境".into());
    }
    let cap_dir = cwd.join(".focusdeck-captures");
    let _ = std::fs::create_dir_all(&cap_dir);
    let fname = args
        .get("filename")
        .and_then(|v| v.as_str())
        .map(|s| s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')).collect::<String>())
        .filter(|s| s.ends_with(".png") && s.len() > 4)
        .unwrap_or_else(|| format!("screen_{}.png", &Uuid::new_v4().to_string()[..8]));
    let out_path = cap_dir.join(&fname);
    let escaped_path = out_path.to_string_lossy().replace('\'', "''");

    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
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

    match Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
    {
        Ok(o) if o.status.success() && out_path.exists() => {
            match load_image_attachment(&out_path, Some(&fname)) {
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
            }
        }
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            err_outcome(format!(
                "截屏失败（若运行在锁屏或非交互式后台会话中，Windows 会禁止 GDI CopyFromScreen）: {}",
                err.chars().take(180).collect::<String>()
            ))
        }
        Err(e) => err_outcome(format!("启动截屏失败: {}", e)),
    }
}

/// T3 Code `#67114` upgrade: reads an image directly from OS clipboard (Windows `Clipboard::GetImage()`)
/// and converts it into a Vision `ImageAttachment` for instant 1-click / `Ctrl+V` multimodal paste!
pub fn paste_clipboard_image_attachment(cwd: &Path) -> Result<super::vision::ImageAttachment, String> {
    if !cfg!(target_os = "windows") {
        return Err("剪贴板贴图当前优先支持 Windows 桌面环境".into());
    }
    let cap_dir = cwd.join(".focusdeck-captures");
    let _ = std::fs::create_dir_all(&cap_dir);
    let fname = format!("clip_{}.png", &Uuid::new_v4().to_string()[..8]);
    let out_path = cap_dir.join(&fname);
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
    load_image_attachment(&out_path, Some(&fname))
}

/// DSH Desktop `#1003` defense: opens native OS file manager selecting `target_path`,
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

/// Safe OS clipboard read/write (`action: "read" | "write"`).
pub fn run_desktop_clipboard(args: &Value) -> ToolRunOutcome {
    if !cfg!(target_os = "windows") {
        return err_outcome("desktop_clipboard 当前优先支持 Windows".into());
    }
    let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("read");
    match action {
        "read" => match Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard -Raw"])
            .output()
        {
            Ok(o) if o.status.success() => {
                let txt = String::from_utf8_lossy(&o.stdout).to_string();
                let preview: String = txt.chars().take(4_000).collect();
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
            Ok(o) => err_outcome(format!("读取剪贴板失败: {}", String::from_utf8_lossy(&o.stderr))),
            Err(e) => err_outcome(format!("读取剪贴板失败: {}", e)),
        },
        "write" => {
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let escaped = text.replace('\'', "''");
            let script = format!("Set-Clipboard -Value '{}'", escaped);
            match Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .output()
            {
                Ok(o) if o.status.success() => {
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
                Ok(o) => err_outcome(format!("写入剪贴板失败: {}", String::from_utf8_lossy(&o.stderr))),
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
        ("secHealthUI", "Windows 安全中心"),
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
pub fn run_desktop_action(args: &Value, enforce_guardrails: bool) -> ToolRunOutcome {
    if !cfg!(target_os = "windows") {
        return err_outcome("desktop_action 当前优先支持 Windows".into());
    }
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
                "Add-Type -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool SetCursorPos(int X, int Y); [DllImport(\"user32.dll\")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);' -Name FDWin -Namespace Win32; \
                 [Win32.FDWin]::SetCursorPos({}, {}) | Out-Null; \
                 [Win32.FDWin]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); \
                 [Win32.FDWin]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)",
                x, y
            );
            run_ps_action(&script, format!("已点击桌面坐标 ({}, {})", x, y))
        }
        "type" => {
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            if text.is_empty() || text.len() > 2000 {
                return err_outcome("text 长度需在 1..=2000 字符之间".into());
            }
            if dry_run {
                let msg = format!("[dry_run] 校验通过：准备输入 {} 字符", text.chars().count());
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
            // Escape SendKeys special chars safely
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
            run_ps_action(&script, format!("已向当前焦点窗口输入 {} 字符", text.chars().count()))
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
            if dry_run {
                let msg = format!("[dry_run] 校验通过：准备发送快捷键 {}", keys);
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
            let escaped = keys.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')",
                escaped
            );
            run_ps_action(&script, format!("已发送快捷键 {}", keys))
        }
        _ => err_outcome("desktop_action 的 action 必须为 click / type / hotkey".into()),
    }
}

fn run_ps_action(script: &str, ok_msg: String) -> ToolRunOutcome {
    match Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
    {
        Ok(o) if o.status.success() => ToolRunOutcome {
            ok: true,
            blocked_high_stakes: None,
            output_for_model: ok_msg.clone(),
            raw_output_for_human: ok_msg,
            summary: "桌面操作成功".into(),
            raw_chars: 0,
            compressed_chars: 0,
            attached_images: vec![],
        },
        Ok(o) => err_outcome(format!(
            "桌面操作执行失败: {}",
            String::from_utf8_lossy(&o.stderr).chars().take(180).collect::<String>()
        )),
        Err(e) => err_outcome(format!("桌面操作启动失败: {}", e)),
    }
}
