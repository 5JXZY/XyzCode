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

/// Guarded computer input action (`click` / `type` / `hotkey` + `dry_run` verification mode).
pub fn run_desktop_action(args: &Value, enforce_guardrails: bool) -> ToolRunOutcome {
    if !cfg!(target_os = "windows") {
        return err_outcome("desktop_action 当前优先支持 Windows".into());
    }
    let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("");
    let dry_run = args.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(false);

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
