//! Pure-Rust Multimodal Vision Pipeline (`inspect_image`, MIME/dimension validation & base64 data URI encoder).
//! Zero extra binary bloat: parses PNG/JPEG/GIF/WebP headers natively and encodes OpenAI-compatible `image_url` blocks.

use super::{confine_path, err_outcome, ToolRunOutcome};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;

pub const MAX_VISION_IMAGE_BYTES: usize = 4 * 1024 * 1024; // 4 MB guardrail

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAttachment {
    pub label: String,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub bytes_len: usize,
    pub data_uri: String,
}

/// Validates image magic bytes, extracts `(mime, width, height)` natively in pure Rust, and returns an `ImageAttachment`.
pub fn load_image_attachment(path: &Path, label: Option<&str>) -> Result<ImageAttachment, String> {
    let data = fs::read(path).map_err(|e| format!("无法读取图片 {}: {}", path.display(), e))?;
    if data.is_empty() {
        return Err("图片文件为空".into());
    }
    if data.len() > MAX_VISION_IMAGE_BYTES {
        return Err(format!(
            "图片过大 ({:.2} MB > 4 MB 上限)，请压缩或裁剪后再发送给视觉模型",
            data.len() as f64 / (1024.0 * 1024.0)
        ));
    }

    let (mime, width, height) = detect_image_meta(&data)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
    let data_uri = format!("data:{};base64,{}", mime, b64);
    let lbl = label
        .map(String::from)
        .unwrap_or_else(|| {
            path.file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "image".into())
        });

    Ok(ImageAttachment {
        label: lbl,
        mime: mime.to_string(),
        width,
        height,
        bytes_len: data.len(),
        data_uri,
    })
}

pub fn detect_image_meta(data: &[u8]) -> Result<(&'static str, u32, u32), String> {
    // PNG: 8-byte signature + IHDR width/height at offsets 16..24
    if data.len() >= 24 && data[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        return Ok(("image/png", w, h));
    }
    // JPEG: SOI 0xFF 0xD8, scan SOF0/SOF2 marker for dimensions
    if data.len() >= 4 && data[0] == 0xFF && data[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            if matches!(marker, 0xC0 | 0xC1 | 0xC2) {
                let h = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
                let w = u16::from_be_bytes([data[i + 7], data[i + 8]]) as u32;
                return Ok(("image/jpeg", w, h));
            }
            let seg_len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            if seg_len < 2 {
                break;
            }
            i += 2 + seg_len;
        }
        return Ok(("image/jpeg", 0, 0));
    }
    // WebP: RIFF....WEBP
    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return Ok(("image/webp", 0, 0));
    }
    // GIF: GIF87a / GIF89a
    if data.len() >= 10 && (&data[0..6] == b"GIF87a" || &data[0..6] == b"GIF89a") {
        let w = u16::from_le_bytes([data[6], data[7]]) as u32;
        let h = u16::from_le_bytes([data[8], data[9]]) as u32;
        return Ok(("image/gif", w, h));
    }
    Err("不支持的图片格式（仅支持 PNG / JPEG / WebP / GIF）".into())
}

/// Workspace tool `inspect_image`: loads a local workspace image and attaches it to the next Vision model turn.
pub fn run_inspect_image(cwd: &Path, args: &Value) -> ToolRunOutcome {
    let raw_path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let (full, rel) = match confine_path(cwd, raw_path) {
        Ok(v) => v,
        Err(e) => return err_outcome(e),
    };
    match load_image_attachment(&full, Some(&rel)) {
        Ok(att) => {
            let msg = format!(
                "已加载图片 {} ({} · {}x{} · {:.1} KB)，已附加到多模态视觉上下文供直接识图分析。",
                rel,
                att.mime,
                att.width,
                att.height,
                att.bytes_len as f64 / 1024.0
            );
            ToolRunOutcome {
                ok: true,
                blocked_high_stakes: None,
                output_for_model: msg.clone(),
                raw_output_for_human: msg,
                summary: format!("识图 {} ({}x{})", rel, att.width, att.height),
                raw_chars: 0,
                compressed_chars: 0,
                attached_images: vec![att],
            }
        }
        Err(e) => err_outcome(e),
    }
}
