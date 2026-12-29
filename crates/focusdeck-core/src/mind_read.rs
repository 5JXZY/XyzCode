//! XyzCode v3.0 Mind-Read & Universal Profession Auxiliary Engine (100% Pure Rust, 0 LLM Tokens):
//! 1. Live 0-Token Intent Sniffer (`infer_intent_from_input`) + Clarity Score + Quick-Answer Capsules
//! 2. Local 0-Token Privacy Shield (`PiiShieldSession`: redact before cloud LLM -> lossless local restore!)
//! 3. Pure-Rust Universal Document Extractor (`.docx` ZIP/OOXML via `flate2`, `.csv/.tsv` table, `.srt/.vtt` subtitles)
//! 4. Word/Paragraph Redline Diff Engine (`compute_redline_lines`)
//! 5. Structured Deliverable Extractor (Storyboard / Decision Matrix) + Publication-Grade HTML/Print Exporter
//! 6. Domain Grounding Guards: Lawyer Statute Citation Scanner + Director Continuity Guard + Personal Mind-Graph

use crate::professions::{resolve_profession, CustomProfessionPack, ProfessionDomain, WorkspaceCanvasKind};
use crate::types::LedgerEntry;
use flate2::read::DeflateDecoder;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

// ============================================================================
// 1. Live 0-Token Intent Sniffer & Mind-Read Oracle 3.0
// ============================================================================

#[derive(Debug, Clone)]
pub struct MindReadSuggestion {
    pub detected_prof_id: String,
    pub detected_prof_name: String,
    pub domain: ProfessionDomain,
    pub canvas_kind: WorkspaceCanvasKind,
    pub confidence_pct: u32,
    pub clarity_pct: u32,
    pub should_suggest_switch: bool,
    pub reason: String,
    pub clarify_chips: Vec<(String, Vec<String>)>,
    pub next_moves: Vec<(String, String)>,
    pub suggest_pii_shield: bool,
}

/// Deterministically guesses user intent in <1ms from partial text + dropped filenames!
pub fn infer_intent_from_input(
    text: &str,
    dropped_files: &[String],
    active_prof_id: &str,
    customs: &[CustomProfessionPack],
) -> MindReadSuggestion {
    let low = text.to_lowercase();
    let files_low = dropped_files.join(" ").to_lowercase();
    let combined = format!("{} {}", low, files_low);

    let rules: &[(&str, &[&str], &str, bool)] = &[
        ("director", &["分镜", "剧本", "拍片", "短剧", "运镜", "镜头", "通告单", "三幕", "导演", "场次", "片场"], "检测到影视分镜/剧本创作意图", false),
        ("video_creator", &["短视频", "抖音", "小红书", "b站", "口播", "完播率", "黄金3秒", "切片", "vlog", "脚本"], "检测到短视频/自媒体脚本意图", false),
        ("podcaster_editor", &[".srt", ".vtt", "字幕", "播客", "shownotes", "逐字稿", "粗剪", "精剪"], "检测到字幕/播客后期精剪意图", false),
        ("game_designer", &["游戏策划", "核心循环", "数值平衡", "roguelike", "关卡设计", "世界观", "卡池"], "检测到游戏策划与数值系统意图", false),
        ("legal", &["合同", "协议", "违约金", "甲方", "乙方", "保密协议", "nda", "条款", "律师", "法务", "仲裁", "管辖权", "免责", "合规"], "检测到合同审查/法律合规意图（建议开启脱敏盾）", true),
        ("litigation_lawyer", &["起诉状", "答辩状", "质证", "证据链", "庭审", "案号", "胜诉", "诉讼", "仲裁申请"], "检测到诉讼争议/证据质证意图（建议开启脱敏盾）", true),
        ("ip_bidding", &["招标", "投标", "标书", "废标", "专利", "权利要求", "交底书", "软著"], "检测到招投标/知识产权意图", true),
        ("finance", &["财报", "现金流", "毛利", "roi", "敏感度", "预算", "盈亏平衡", "利润率", "资产负债", "成本核算", ".csv"], "检测到财务经营/数据测算意图（建议开启脱敏盾）", true),
        ("medical_research", &["临床", "患者", "队列", "p值", "sci", "meta分析", "病例", "循证", "纳排标准", "pmid"], "检测到医学临床科研意图（建议开启脱敏盾）", true),
        ("cross_border", &["跨境", "amazon", "亚马逊", "tiktok", "shopify", "独立站", "listing", "acos", "fba", "选品", "出海"], "检测到跨境电商/出海操盘意图", false),
        ("hrbp_recruit", &["招聘", "面试", "jd", "star", "候选人", "绩效", "hrbp", "薪酬", "劳动法", "简历"], "检测到招聘与组织管理意图（建议开启脱敏盾）", true),
        ("ui_brand_design", &["ui", "ux", "配色", "排版", "logo", "品牌视觉", "情绪板", "moodboard", "海报", "字体"], "检测到视觉与品牌设计意图", false),
        ("architect_spatial", &["户型", "动线", "装修", "室内设计", "建筑", "平面图", "软装", "灯光色温"], "检测到建筑与空间设计意图", false),
        ("product", &["prd", "需求文档", "竞品分析", "mvp", "产品规划", "用户画像", "留存", "功能拆解"], "检测到产品规划与 PRD 意图", false),
        ("educator", &["教案", "讲义", "出题", "题库", "学生", "课件", "备课", "知识点", "教学"], "检测到教研与课程设计意图", false),
        ("academic", &["论文", "消融实验", "abstract", "reviewer", "审稿", "文献综述", "实验对照"], "检测到学术科研写作意图", false),
        ("content", &["公众号", "长文", "文案", "专栏", "爆款标题", "推文", "文章润色"], "检测到深度内容写作意图", false),
        ("security", &["渗透", "漏洞", "ssrf", "注入", "越权", "安全审计", "脱敏", "cve"], "检测到安全审计与红队攻防意图", false),
        ("devops", &["docker", "k8s", "ci/cd", "流水线", "nginx", "部署", "监控", "回滚", "linux"], "检测到 DevOps/运维部署意图", false),
        ("fullstack", &[".rs", ".ts", ".py", ".go", ".java", "cargo", "bug", "报错", "panic", "重构", "接口", "数据库", "sql", "代码", "函数"], "检测到研发编码/排障意图", false),
    ];

    let mut best_id = active_prof_id.to_string();
    let mut best_score = 0u32;
    let mut best_reason = String::new();
    let mut suggest_pii = false;

    for (pid, kws, reason, pii) in rules {
        let hits: u32 = kws.iter().filter(|kw| combined.contains(*kw)).count() as u32;
        if hits > best_score {
            best_score = hits;
            best_id = (*pid).to_string();
            best_reason = (*reason).to_string();
            suggest_pii = *pii;
        }
    }

    // Check custom user professions by name match!
    for cp in customs {
        let cname = cp.name.to_lowercase();
        if !cname.is_empty() && combined.contains(&cname) {
            best_id = cp.id.clone();
            best_score = best_score.max(3);
            best_reason = format!("命中自定义职业工作台「{}」", cp.name);
        }
    }

    // If `.docx` is dropped without strong other keywords, lean Legal/Writing
    if best_score == 0 && files_low.contains(".docx") {
        best_id = "legal".into();
        best_score = 1;
        best_reason = "检测到 Word 文档 (.docx)，推荐红蓝文档修订视图".into();
        suggest_pii = true;
    }

    let resolved = resolve_profession(&best_id, customs);
    let confidence_pct = if best_score == 0 {
        50
    } else {
        (64 + best_score.min(4) * 8).min(96)
    };

    // Clarity Score (0..=100%): short ambiguous prompts trigger 3-second Quick-Answer Capsules!
    let char_cnt = text.trim().chars().count();
    let mut clarity = match char_cnt {
        0 => 0u32,
        1..=12 => 36,
        13..=28 => 54,
        29..=60 => 72,
        _ => 86,
    };
    if !dropped_files.is_empty() {
        clarity = (clarity + 18).min(96);
    }
    if text.contains('\n') || text.contains('：') || text.contains(':') || text.contains('@') || text.contains('#') {
        clarity = (clarity + 12).min(98);
    }

    MindReadSuggestion {
        detected_prof_id: resolved.id.clone(),
        detected_prof_name: resolved.name.clone(),
        domain: resolved.domain,
        canvas_kind: resolved.canvas_kind,
        confidence_pct,
        clarity_pct: clarity,
        should_suggest_switch: best_score >= 1 && resolved.id != active_prof_id,
        reason: if best_reason.is_empty() {
            format!("当前工作台：{}", resolved.name)
        } else {
            best_reason
        },
        clarify_chips: resolved.clarify_chips,
        next_moves: resolved.next_moves,
        suggest_pii_shield: suggest_pii
            || matches!(
                resolved.domain,
                ProfessionDomain::LegalCompliance | ProfessionDomain::FinanceAnalysis
            ),
    }
}

// ============================================================================
// 2. Local 0-Token Privacy Shield (PII Vault: Redact Outbound -> Restore Inbound)
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PiiShieldSession {
    pub enabled: bool,
    /// User-supplied custom confidential terms (company names, client names, project codenames)
    pub custom_terms: Vec<String>,
    /// Deterministic local mapping: placeholder -> original secret text (NEVER leaves device!)
    pub placeholder_to_real: HashMap<String, String>,
    pub real_to_placeholder: HashMap<String, String>,
    pub next_seq: u32,
}

impl PiiShieldSession {
    fn intern(&mut self, tag: &str, real: &str) -> String {
        if let Some(existing) = self.real_to_placeholder.get(real) {
            return existing.clone();
        }
        self.next_seq += 1;
        let ph = format!("[{}{}]", tag, self.next_seq);
        self.real_to_placeholder.insert(real.to_string(), ph.clone());
        self.placeholder_to_real.insert(ph.clone(), real.to_string());
        ph
    }

    /// Redacts PII & custom confidential entities locally BEFORE sending to any cloud LLM.
    /// Returns `(sanitized_text, redacted_count)`.
    pub fn redact(&mut self, text: &str) -> (String, usize) {
        if !self.enabled || text.is_empty() {
            return (text.to_string(), 0);
        }
        let mut out = text.to_string();
        let mut count = 0usize;

        // 1. User-specified custom confidential entities (longest first to avoid partial shadowing)
        let mut terms: Vec<String> = self
            .custom_terms
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| s.chars().count() >= 2)
            .collect();
        terms.sort_by(|a, b| b.len().cmp(&a.len()));
        for term in terms {
            if out.contains(&term) {
                let ph = self.intern("机密实体", &term);
                let hits = out.matches(&term).count();
                out = out.replace(&term, &ph);
                count += hits;
            }
        }

        // 2. Built-in high-precision PII patterns
        static PATTERNS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
        let pats = PATTERNS.get_or_init(|| {
            vec![
                // 18-digit Chinese Citizen ID (ASCII word boundary so CJK chars adjacent to digits still match)
                (Regex::new(r"(?-u:\b)[1-9]\d{5}(?:19|20)\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\d|3[01])\d{3}[\dXx](?-u:\b)").unwrap(), "证件"),
                // Bank card (16-19 consecutive ASCII digits)
                (Regex::new(r"(?-u:\b)\d{16,19}(?-u:\b)").unwrap(), "银行卡"),
                // Mainland China mobile number
                (Regex::new(r"(?-u:\b)1[3-9]\d{9}(?-u:\b)").unwrap(), "手机"),
                // Email address
                (Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap(), "邮箱"),
                // Explicit monetary amounts (e.g. ¥500,000 / 人民币120万元 / USD 85,000)
                (Regex::new(r"(?:¥|￥|人民币|RMB|USD|\$)\s*\d[\d,]*(?:\.\d+)?(?:\s*[万亿元美元])?").unwrap(), "金额"),
            ]
        });

        for (re, tag) in pats {
            let matches: Vec<String> = re
                .find_iter(&out)
                .map(|m| m.as_str().to_string())
                .collect();
            for m in matches {
                if m.starts_with('[') && m.ends_with(']') {
                    continue;
                }
                let ph = self.intern(tag, &m);
                out = out.replacen(&m, &ph, 1);
                count += 1;
            }
        }

        (out, count)
    }

    /// Losslessly restores local placeholders back into original confidential text after LLM replies!
    pub fn restore(&self, text: &str) -> (String, usize) {
        if self.placeholder_to_real.is_empty() || text.is_empty() {
            return (text.to_string(), 0);
        }
        let mut out = text.to_string();
        let mut restored = 0usize;
        for (ph, real) in &self.placeholder_to_real {
            if out.contains(ph) {
                let hits = out.matches(ph).count();
                out = out.replace(ph, real);
                restored += hits;
            }
        }
        (out, restored)
    }
}

// ============================================================================
// 3. 100% Pure-Rust Universal Document Parser (.docx / .csv / .tsv / .srt / .vtt)
// ============================================================================

#[derive(Debug, Clone)]
pub struct ExtractedDocument {
    pub filename: String,
    pub format_label: String,
    pub summary: String,
    pub content: String,
}

/// Extracts clean text from `.docx`, `.csv`, `.tsv`, `.srt`, `.vtt`, `.md`, `.txt` using 100% Pure Rust.
pub fn extract_document_text(path: &Path, max_chars: usize) -> Result<ExtractedDocument, String> {
    let fname = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "document".into());
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let meta = std::fs::metadata(path).map_err(|e| format!("无法访问文件: {}", e))?;
    if meta.len() > 12 * 1024 * 1024 {
        return Err("文件超过 12MB 保护上限".into());
    }

    match ext.as_str() {
        "docx" => {
            let bytes = std::fs::read(path).map_err(|e| format!("读取 DOCX 失败: {}", e))?;
            let xml = extract_zip_entry_bytes(&bytes, "word/document.xml")
                .ok_or_else(|| "DOCX 中未找到 word/document.xml（请确认未加密损坏）".to_string())?;
            let xml_str = String::from_utf8_lossy(&xml);
            let body = extract_docx_xml_paragraphs(&xml_str);
            let clipped: String = body.chars().take(max_chars).collect();
            let paras = clipped.lines().filter(|l| !l.trim().is_empty()).count();
            Ok(ExtractedDocument {
                filename: fname,
                format_label: "Word DOCX".into(),
                summary: format!("已纯 Rust 解析 Word 文档（{} 段 · {} 字）", paras, clipped.chars().count()),
                content: clipped,
            })
        }
        "csv" | "tsv" => {
            let raw = std::fs::read_to_string(path).map_err(|e| format!("读取表格失败: {}", e))?;
            let delim = if ext == "tsv" { '\t' } else { ',' };
            let (md_table, rows_total, cols_n) = csv_to_markdown_preview(&raw, delim, 60);
            let clipped: String = md_table.chars().take(max_chars).collect();
            Ok(ExtractedDocument {
                filename: fname,
                format_label: ext.to_ascii_uppercase(),
                summary: format!("已解析结构化表格（{} 行 × {} 列）", rows_total, cols_n),
                content: clipped,
            })
        }
        "srt" | "vtt" => {
            let raw = std::fs::read_to_string(path).map_err(|e| format!("读取字幕失败: {}", e))?;
            let parsed = parse_subtitle_timeline(&raw);
            let cues = parsed.lines().count();
            let clipped: String = parsed.chars().take(max_chars).collect();
            Ok(ExtractedDocument {
                filename: fname,
                format_label: format!("字幕 {}", ext.to_ascii_uppercase()),
                summary: format!("已解析字幕时间轴（{} 条字幕）", cues),
                content: clipped,
            })
        }
        _ => {
            let raw_bytes = std::fs::read(path).map_err(|e| format!("读取文件失败: {}", e))?;
            if raw_bytes.iter().take(4096).any(|&b| b == 0) {
                return Err("该文件为二进制格式，暂不支持纯文本提取".into());
            }
            let text = String::from_utf8_lossy(&raw_bytes);
            let clipped: String = text.chars().take(max_chars).collect();
            Ok(ExtractedDocument {
                filename: fname,
                format_label: if ext.is_empty() { "TEXT".into() } else { ext.to_ascii_uppercase() },
                summary: format!("已读取文本文档（{} 字）", clipped.chars().count()),
                content: clipped,
            })
        }
    }
}

/// Pure-Rust ZIP Central Directory reader (handles Stored=0 & Deflate=8, including Data-Descriptor DOCX from Word/WPS!).
fn extract_zip_entry_bytes(zip: &[u8], target_name: &str) -> Option<Vec<u8>> {
    // 1. Locate End of Central Directory (PK\x05\x06) scanning backwards
    let min_eocd = 22usize;
    if zip.len() < min_eocd {
        return None;
    }
    let search_start = zip.len().saturating_sub(65_557);
    let mut eocd_pos = None;
    for pos in (search_start..=zip.len() - min_eocd).rev() {
        if &zip[pos..pos + 4] == b"PK\x05\x06" {
            eocd_pos = Some(pos);
            break;
        }
    }
    let eocd = eocd_pos?;
    let cd_size = u32::from_le_bytes(zip[eocd + 12..eocd + 16].try_into().ok()?) as usize;
    let cd_offset = u32::from_le_bytes(zip[eocd + 16..eocd + 20].try_into().ok()?) as usize;
    if cd_offset + cd_size > zip.len() {
        return None;
    }

    // 2. Walk Central Directory entries (PK\x01\x02)
    let mut cur = cd_offset;
    let cd_end = cd_offset + cd_size;
    while cur + 46 <= cd_end {
        if &zip[cur..cur + 4] != b"PK\x01\x02" {
            break;
        }
        let method = u16::from_le_bytes(zip[cur + 10..cur + 12].try_into().ok()?);
        let comp_size = u32::from_le_bytes(zip[cur + 20..cur + 24].try_into().ok()?) as usize;
        let name_len = u16::from_le_bytes(zip[cur + 28..cur + 30].try_into().ok()?) as usize;
        let extra_len = u16::from_le_bytes(zip[cur + 30..cur + 32].try_into().ok()?) as usize;
        let comment_len = u16::from_le_bytes(zip[cur + 32..cur + 34].try_into().ok()?) as usize;
        let local_off = u32::from_le_bytes(zip[cur + 42..cur + 46].try_into().ok()?) as usize;

        if cur + 46 + name_len > cd_end {
            break;
        }
        let name = std::str::from_utf8(&zip[cur + 46..cur + 46 + name_len]).unwrap_or("");
        if name.eq_ignore_ascii_case(target_name) {
            if local_off + 30 > zip.len() || &zip[local_off..local_off + 4] != b"PK\x03\x04" {
                return None;
            }
            let l_name_len = u16::from_le_bytes(zip[local_off + 26..local_off + 28].try_into().ok()?) as usize;
            let l_extra_len = u16::from_le_bytes(zip[local_off + 28..local_off + 30].try_into().ok()?) as usize;
            let data_start = local_off + 30 + l_name_len + l_extra_len;
            let data_end = data_start.checked_add(comp_size)?;
            if data_end > zip.len() {
                return None;
            }
            const MAX_DOCX_ENTRY_BYTES: usize = 16 * 1024 * 1024;
            let raw = &zip[data_start..data_end];
            return match method {
                0 => {
                    if raw.len() > MAX_DOCX_ENTRY_BYTES {
                        None
                    } else {
                        Some(raw.to_vec())
                    }
                }
                8 => {
                    let mut dec = DeflateDecoder::new(raw).take((MAX_DOCX_ENTRY_BYTES + 1) as u64);
                    let mut out = Vec::new();
                    dec.read_to_end(&mut out).ok()?;
                    if out.len() > MAX_DOCX_ENTRY_BYTES {
                        return None;
                    }
                    Some(out)
                }
                _ => None,
            };
        }
        cur += 46 + name_len + extra_len + comment_len;
    }
    None
}

fn extract_docx_xml_paragraphs(xml: &str) -> String {
    let mut paragraphs = Vec::new();
    for p_chunk in xml.split("</w:p>") {
        let mut line = String::new();
        let mut rest = p_chunk;
        while let Some(idx) = rest.find("<w:t") {
            let after_tag = &rest[idx + 4..];
            let Some(&next_b) = after_tag.as_bytes().first() else {
                break;
            };
            // Ensure exact `<w:t>` or `<w:t ...>` tag name (exclude `<w:tab/>`, `<w:tbl>`, `<w:tr>`, `<w:tc>`).
            if next_b != b'>' && !next_b.is_ascii_whitespace() {
                rest = after_tag;
                continue;
            }
            let Some(gt) = after_tag.find('>') else { break };
            if after_tag[..gt].trim_end().ends_with('/') {
                rest = &after_tag[gt + 1..];
                continue;
            }
            let content_start = &after_tag[gt + 1..];
            let Some(end_t) = content_start.find("</w:t>") else { break };
            let seg = &content_start[..end_t];
            line.push_str(
                &seg.replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&quot;", "\"")
                    .replace("&apos;", "'")
                    .replace("&amp;", "&"),
            );
            rest = &content_start[end_t + 6..];
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            paragraphs.push(trimmed.to_string());
        }
    }
    paragraphs.join("\n")
}

fn split_csv_line(line: &str, delim: char) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if ch == delim && !in_quotes {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn csv_to_markdown_preview(raw: &str, delim: char, max_rows: usize) -> (String, usize, usize) {
    let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return (String::new(), 0, 0);
    }
    let header = split_csv_line(lines[0], delim);
    let cols = header.len().max(1);
    let mut out = String::new();
    out.push_str(&format!("| {} |\n", header.join(" | ")));
    out.push_str(&format!("| {} |\n", vec!["---"; cols].join(" | ")));
    for row_line in lines.iter().skip(1).take(max_rows) {
        let mut cells = split_csv_line(row_line, delim);
        cells.resize(cols, String::new());
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
    }
    if lines.len() > max_rows + 1 {
        out.push_str(&format!("\n> （共 {} 行，已展示前 {} 行）\n", lines.len() - 1, max_rows));
    }
    (out, lines.len().saturating_sub(1), cols)
}

fn parse_subtitle_timeline(raw: &str) -> String {
    let mut out = Vec::new();
    let mut cur_time = String::new();
    let mut cur_lines = Vec::new();
    let flush = |time: &mut String, lines: &mut Vec<String>, out: &mut Vec<String>| {
        if !lines.is_empty() {
            let txt = lines.join(" ");
            if !time.is_empty() {
                out.push(format!("[{}] {}", time, txt));
            } else {
                out.push(txt);
            }
            lines.clear();
            time.clear();
        }
    };
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            flush(&mut cur_time, &mut cur_lines, &mut out);
        } else if t == "WEBVTT" || t.chars().all(|c| c.is_ascii_digit()) {
            continue;
        } else if t.contains("-->") {
            cur_time = t.split("-->").next().unwrap_or(t).trim().replace(',', ".");
        } else {
            cur_lines.push(t.to_string());
        }
    }
    flush(&mut cur_time, &mut cur_lines, &mut out);
    out.join("\n")
}

// ============================================================================
// 4. Redline Document Diff Engine & Structured Storyboard/Matrix Extractor
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedlineKind {
    Keep,
    Del,
    Add,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedlineLine {
    pub kind: RedlineKind,
    pub text: String,
}

/// Clean LCS line-level Redline Diff for comparing contract/script/PRD drafts (V1 vs V2).
pub fn compute_redline_lines(old_text: &str, new_text: &str) -> Vec<RedlineLine> {
    let a: Vec<&str> = old_text.lines().take(260).collect();
    let b: Vec<&str> = new_text.lines().take(260).collect();
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0u16; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            if a[i] == b[j] {
                dp[i][j] = dp[i + 1][j + 1].saturating_add(1);
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < m && j < n {
        if a[i] == b[j] {
            out.push(RedlineLine { kind: RedlineKind::Keep, text: a[i].to_string() });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(RedlineLine { kind: RedlineKind::Del, text: a[i].to_string() });
            i += 1;
        } else {
            out.push(RedlineLine { kind: RedlineKind::Add, text: b[j].to_string() });
            j += 1;
        }
    }
    while i < m {
        out.push(RedlineLine { kind: RedlineKind::Del, text: a[i].to_string() });
        i += 1;
    }
    while j < n {
        out.push(RedlineLine { kind: RedlineKind::Add, text: b[j].to_string() });
        j += 1;
    }
    out
}

/// Extracts the first Markdown table from an AI reply into `(headers, rows)` for Storyboard / Matrix views!
pub fn extract_markdown_table(md: &str) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let lines: Vec<&str> = md.lines().collect();
    for i in 0..lines.len().saturating_sub(1) {
        let h = lines[i].trim();
        let sep = lines[i + 1].trim();
        if h.contains('|') && sep.contains('|') && sep.contains("---") {
            let split = |s: &str| -> Vec<String> {
                s.trim()
                    .trim_matches('|')
                    .split('|')
                    .map(|c| c.trim().to_string())
                    .collect()
            };
            let headers = split(h);
            if headers.len() < 2 {
                continue;
            }
            let mut rows = Vec::new();
            for row_l in lines.iter().skip(i + 2) {
                let rt = row_l.trim();
                if !rt.contains('|') || rt.is_empty() {
                    break;
                }
                let mut cells = split(rt);
                cells.resize(headers.len(), String::new());
                rows.push(cells);
            }
            if !rows.is_empty() {
                return Some((headers, rows));
            }
        }
    }
    None
}

// ============================================================================
// 5. Publication-Grade Standalone HTML5 / Print-to-PDF Deliverable Exporter
// ============================================================================

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Exports any Markdown Artifact or Redline review into a clean, print-ready standalone HTML5 document.
pub fn export_deliverable_html(title: &str, prof_name: &str, markdown: &str, out_path: &Path) -> Result<String, String> {
    let mut body = String::new();
    let mut in_code = false;
    for line in markdown.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            if in_code {
                body.push_str("</code></pre>\n");
                in_code = false;
            } else {
                body.push_str("<pre><code>");
                in_code = true;
            }
            continue;
        }
        if in_code {
            body.push_str(&escape_html(line));
            body.push('\n');
            continue;
        }
        if let Some(h3) = t.strip_prefix("### ") {
            body.push_str(&format!("<h3>{}</h3>\n", escape_html(h3)));
        } else if let Some(h2) = t.strip_prefix("## ") {
            body.push_str(&format!("<h2>{}</h2>\n", escape_html(h2)));
        } else if let Some(h1) = t.strip_prefix("# ") {
            body.push_str(&format!("<h1>{}</h1>\n", escape_html(h1)));
        } else if let Some(q) = t.strip_prefix("> ") {
            body.push_str(&format!("<blockquote>{}</blockquote>\n", escape_html(q)));
        } else if let Some(li) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            body.push_str(&format!("<li>{}</li>\n", escape_html(li)));
        } else if t.is_empty() {
            body.push_str("<div class=\"sp\"></div>\n");
        } else {
            body.push_str(&format!("<p>{}</p>\n", escape_html(t)));
        }
    }
    if in_code {
        body.push_str("</code></pre>\n");
    }

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Microsoft YaHei", sans-serif; background: #F8FAFC; color: #0F172A; margin: 0; padding: 36px 20px; line-height: 1.72; }}
  .sheet {{ max-width: 860px; margin: 0 auto; background: #FFFFFF; border: 1px solid #E2E8F0; border-radius: 14px; padding: 36px 44px; box-shadow: 0 8px 30px rgba(15,23,42,0.06); }}
  .meta {{ font-size: 12px; color: #0F6E65; background: #E6F7F5; display: inline-block; padding: 4px 10px; border-radius: 999px; font-weight: 600; margin-bottom: 12px; }}
  h1 {{ font-size: 24px; margin: 6px 0 18px; border-bottom: 1px solid #E2E8F0; padding-bottom: 10px; }}
  h2 {{ font-size: 18px; margin-top: 24px; color: #0F172A; }}
  h3 {{ font-size: 15px; margin-top: 18px; color: #334155; }}
  blockquote {{ border-left: 3px solid #0D9488; background: #F0FDFA; margin: 12px 0; padding: 10px 14px; border-radius: 6px; color: #115E59; }}
  pre {{ background: #0F172A; color: #F1F5F9; padding: 14px; border-radius: 10px; overflow-x: auto; font-size: 12.5px; }}
  li {{ margin: 4px 0 4px 18px; }}
  .sp {{ height: 8px; }}
  .foot {{ margin-top: 28px; padding-top: 12px; border-top: 1px solid #E2E8F0; font-size: 11.5px; color: #64748B; }}
  @media print {{ body {{ background: #FFF; padding: 0; }} .sheet {{ box-shadow: none; border: none; padding: 12px; }} }}
</style>
</head>
<body>
  <article class="sheet">
    <div class="meta">XyzCode v{ver} · {prof}</div>
    <h1>{title}</h1>
    {body}
    <div class="foot">由 XyzCode 100% Pure Rust 工作台生成 · 按 Ctrl+P 可直接存为高清 PDF</div>
  </article>
</body>
</html>"#,
        ver = env!("CARGO_PKG_VERSION"),
        title = escape_html(title),
        prof = escape_html(prof_name),
        body = body
    );

    if let Some(parent) = out_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out_path, html).map_err(|e| format!("写入 HTML 导出文件失败: {}", e))?;
    Ok(out_path.to_string_lossy().to_string())
}

// ============================================================================
// 6. Phase 2 Domain Grounding Guards & Personal Mind-Graph
// ============================================================================

/// Scans an AI reply for Chinese statutes (`《...法/条例》第...条`) & case numbers for Lawyer verification badges!
pub fn scan_legal_citations(text: &str) -> Vec<String> {
    static STATUTE_RE: OnceLock<Regex> = OnceLock::new();
    let re = STATUTE_RE.get_or_init(|| {
        Regex::new(r"《[^》]{2,28}》(?:第[一二三四五六七八九十百千零\d]+条(?:之[一二三四五六七八九十\d]+)?)?").unwrap()
    });
    let mut hits = Vec::new();
    for m in re.find_iter(text) {
        let s = m.as_str().to_string();
        if !hits.contains(&s) {
            hits.push(s);
            if hits.len() >= 6 {
                break;
            }
        }
    }
    hits
}

/// Director Continuity Guard: checks whether a newly written scene references tracked character/prop/timeline rules
/// in Ledger using CJK 2-gram + ASCII token overlap (works accurately on unspaced Chinese prose!).
pub fn check_story_continuity(scene_text: &str, ledger: &[LedgerEntry]) -> Vec<String> {
    let scene_chars: Vec<char> = scene_text
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '，' | '。' | '：' | ':' | '、' | ',' | '!' | '！' | '?' | '？'))
        .collect();
    let scene_bigrams: std::collections::HashSet<(char, char)> =
        scene_chars.windows(2).map(|w| (w[0], w[1])).collect();

    let mut reminders = Vec::new();
    for rule in ledger.iter().filter(|l| l.status == "active").take(12) {
        let rchars: Vec<char> = rule
            .content
            .chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '，' | '。' | '：' | ':' | '、' | ','))
            .collect();
        let hit_bigrams = rchars
            .windows(2)
            .filter(|w| scene_bigrams.contains(&(w[0], w[1])))
            .count();
        if hit_bigrams >= 1 {
            reminders.push(rule.content.clone());
        }
    }
    reminders
}

/// Personal Mind-Graph: silently tracks user's most frequent professions & favorite follow-up moves across sessions.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PersonalMindGraph {
    pub profession_uses: HashMap<String, u32>,
    pub recent_intents: Vec<String>,
    pub favorite_next_moves: HashMap<String, u32>,
}

impl PersonalMindGraph {
    pub fn record_profession(&mut self, prof_id: &str) {
        *self.profession_uses.entry(prof_id.to_string()).or_insert(0) += 1;
        self.recent_intents.retain(|x| x != prof_id);
        self.recent_intents.insert(0, prof_id.to_string());
        self.recent_intents.truncate(6);
    }

    pub fn record_next_move(&mut self, label: &str) {
        *self.favorite_next_moves.entry(label.to_string()).or_insert(0) += 1;
    }

    pub fn top_professions(&self, limit: usize) -> Vec<(String, u32)> {
        let mut pairs: Vec<(String, u32)> = self
            .profession_uses
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
        pairs.truncate(limit);
        pairs
    }
}
