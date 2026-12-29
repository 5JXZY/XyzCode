//! Universal Cross-Industry Deliverable Engine (100% Pure Rust, 0-Token):
//! - Layer 1: Pinned Anchor Bible metadata & prompt block (prevents drift across turns:
//!   character/style DNA for AI Video, Design Tokens for Frontend, party stance for Legal, etc.)
//! - Layer 2: 0-Token Domain Quality Linter (<0.5ms deterministic guardrails per profession)
//! - Layer 3: Deterministic Deliverable Exporters (`.srt` subtitles, UTF-8 BOM `.csv` sheets,
//!   and per-shot / batch AI-video engine prompt compiler).

use crate::professions::ProfessionDomain;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct AnchorBibleMeta {
    pub title: &'static str,
    pub placeholder: &'static str,
    pub example: &'static str,
}

pub fn anchor_bible_meta(profession_id: &str, domain: ProfessionDomain) -> AnchorBibleMeta {
    let pid = profession_id.to_ascii_lowercase();
    if pid.contains("ai_video") || matches!(domain, ProfessionDomain::VideoCreative) {
        return AnchorBibleMeta {
            title: "角色 / 场景 / 画风 DNA 锁",
            placeholder: "例：主角24岁亚洲女生，齐肩微卷黑发，米白长款风衣；雨夜霓虹街景，35mm柯达胶片青橙色调",
            example: "24yo East Asian woman, shoulder-length black wavy hair, beige trench coat, rain-slick neon alley, 35mm Kodak film look, warm-cool contrast",
        };
    }
    if matches!(domain, ProfessionDomain::DesignVisual) || pid.contains("frontend") || pid.contains("ui") || pid.contains("design") {
        return AnchorBibleMeta {
            title: "Design Token & 技术栈锁",
            placeholder: "例：React 19 + Tailwind v4；瓷白底 #F8FAFC / 主色 #0F766E；圆角 12px；必须兼容 Light/Dark",
            example: "React + Tailwind, Porcelain Light / Obsidian Dark semantic tokens, 12px radius, tabular-nums",
        };
    }
    match domain {
        ProfessionDomain::LegalCompliance => AnchorBibleMeta {
            title: "我方主体立场与底线锁",
            placeholder: "例：我方=买方/甲方；违约金上限20%且排除间接损失；争议提交上海国际仲裁中心；适用中国法",
            example: "我方为甲方（服务采购方），责任上限=合同已付总额100%，不承担间接损失，上海仲裁",
        },
        ProfessionDomain::FinanceAnalysis => AnchorBibleMeta {
            title: "币种 / 口径与基准假设锁",
            placeholder: "例：人民币百万元；Non-GAAP 经营利润口径；WACC=9.5%，永续增长率 2.5%",
            example: "CNY Millions, Non-GAAP Operating Margin, WACC 9.5%, Terminal Growth 2.5%",
        },
        ProfessionDomain::GrowthOps => AnchorBibleMeta {
            title: "品牌人设与合规禁词锁",
            placeholder: "例：客群25-35岁职场女性；真诚朋友分享口吻；严禁「第一/绝对/100%」等极限词",
            example: "受众：一线都市白领；人设：踩过坑的真实评测好友；禁用极限违禁词",
        },
        ProfessionDomain::Engineering => AnchorBibleMeta {
            title: "架构约束与代码红线锁",
            placeholder: "例：Rust 1.80 零外部服务依赖；禁止生产 unwrap()；API 严格向后兼容",
            example: "Pure Rust, zero external DB, zero unwrap() in prod, backward-compatible JSON",
        },
        _ => AnchorBibleMeta {
            title: "项目核心设定锁 (Anchor Bible)",
            placeholder: "钉住本项目绝不可漂移的背景设定、受众、风格或硬约束，每轮对话自动携带...",
            example: "目标受众：技术决策者；文风：结论先行、数据说话、拒绝空洞套话",
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LintSeverity {
    High,
    Warn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainLintHit {
    pub severity: LintSeverity,
    pub code: &'static str,
    pub title: String,
    pub fix_hint: String,
}

/// 0-Token (<0.5ms) deterministic domain quality linter for AI outputs & drafts across all professions.
pub fn lint_domain_output(profession_id: &str, domain: ProfessionDomain, text: &str) -> Vec<DomainLintHit> {
    let trimmed = text.trim();
    if trimmed.chars().count() < 12 {
        return Vec::new();
    }
    let low = trimmed.to_ascii_lowercase();
    let pid = profession_id.to_ascii_lowercase();
    let mut hits = Vec::new();

    if pid.contains("ai_video") || matches!(domain, ProfessionDomain::VideoCreative) {
        // 1. Check single-shot duration > 10s (AI video models morph/drift past 10s!)
        if let Some(over_sec) = detect_shot_duration_over_limit(trimmed, 10) {
            hits.push(DomainLintHit {
                severity: LintSeverity::High,
                code: "VIDEO_SHOT_TOO_LONG",
                title: format!("检测到单镜时长 {}s（超过 AI 视频 10s 稳定上限）", over_sec),
                fix_hint: "建议拆成 2 个 4–5s 连续镜头或使用「首尾帧衔接」，防止抽卡崩脸变形".into(),
            });
        }
        // 2. Check missing anti-morphing negative guardrail for AI video prompts
        if pid.contains("ai_video")
            && (trimmed.contains("提示词") || low.contains("prompt") || trimmed.contains("|"))
            && !low.contains("negative")
            && !low.contains("no morph")
            && !trimmed.contains("负面")
            && !trimmed.contains("防畸变")
        {
            hits.push(DomainLintHit {
                severity: LintSeverity::Warn,
                code: "AI_VIDEO_MISSING_NEGATIVE",
                title: "未附带防畸变负面约束（Negative Prompt）".into(),
                fix_hint: "建议补充 `no morphing, no extra fingers, consistent face & outfit` 防抽卡穿帮".into(),
            });
        }
    }

    if matches!(domain, ProfessionDomain::LegalCompliance) {
        for vague in ["尽快", "合理期限", "酌情处理", "视情况而定"] {
            if trimmed.contains(vague) {
                hits.push(DomainLintHit {
                    severity: LintSeverity::Warn,
                    code: "LEGAL_VAGUE_TERM",
                    title: format!("条款含模糊履约词「{}」", vague),
                    fix_hint: "建议替换为明确工作日/自然日数字及逾期违约后果，消除解释灰区".into(),
                });
                break;
            }
        }
        for uncapped in ["全部间接损失", "无限连带", "赔偿一切损失"] {
            if trimmed.contains(uncapped) {
                hits.push(DomainLintHit {
                    severity: LintSeverity::High,
                    code: "LEGAL_UNCAPPED_LIABILITY",
                    title: format!("检测到高危敞口「{}」", uncapped),
                    fix_hint: "建议设定赔偿上限（如已付合同额 100%）并显式排除间接及预期利润损失".into(),
                });
                break;
            }
        }
    }

    if matches!(domain, ProfessionDomain::GrowthOps) {
        let banned: Vec<&str> = ["全网第一", "绝对有效", "100%有效", "国家级", "最顶级", "史无前例"]
            .into_iter()
            .filter(|w| trimmed.contains(w))
            .collect();
        if !banned.is_empty() {
            hits.push(DomainLintHit {
                severity: LintSeverity::High,
                code: "GROWTH_AD_LAW_SUPERLATIVE",
                title: format!("命中广告法/平台限流极限词：{}", banned.join("、")),
                fix_hint: "替换为可核验的对比场景或真实体验数据，避免审核拒审或限流".into(),
            });
        }
    }

    if matches!(domain, ProfessionDomain::Engineering) {
        let def = crate::epistemic_memory::screen_memory_defense(
            trimmed,
            &crate::epistemic_memory::MemoryDefensePolicy::default(),
        );
        if def.hit_count > 0 {
            hits.push(DomainLintHit {
                severity: LintSeverity::High,
                code: "ENG_HARDCODED_SECRET",
                title: format!("检测到硬编码密钥/敏感凭证（{:?}）", def.matched_types),
                fix_hint: "严禁在代码或回复中写死明文密钥，请改用环境变量或 `$XYZ_SECRET_*` 加密保险箱引用".into(),
            });
        }
        if trimmed.contains("panic!(")
            || trimmed.contains("unimplemented!(")
            || trimmed.contains("todo!(")
        {
            hits.push(DomainLintHit {
                severity: LintSeverity::High,
                code: "ENG_EXPLICIT_PANIC",
                title: "检测到显式 `panic!` / `todo!` / `unimplemented!`".into(),
                fix_hint: "生产路径请改用 `Result` 错误传播与清晰上下文提示，避免拖垮宿主进程".into(),
            });
        }
        if trimmed.contains(".unwrap()")
            && !trimmed.contains("OnceLock")
            && !trimmed.contains("Regex::new(")
            && !trimmed.contains("#[test]")
        {
            hits.push(DomainLintHit {
                severity: LintSeverity::Warn,
                code: "ENG_UNSAFE_UNWRAP",
                title: "生产代码片段出现无兜底 `.unwrap()`".into(),
                fix_hint: "建议改用 `?`、`ok_or_else(...)` 或 `.unwrap_or_else(...)` 显式处理错误分支".into(),
            });
        }
        if (trimmed.contains("SELECT ") || trimmed.contains("DELETE FROM ") || trimmed.contains("UPDATE "))
            && (trimmed.contains("format!(") || trimmed.contains("${"))
            && !trimmed.contains("?1")
        {
            hits.push(DomainLintHit {
                severity: LintSeverity::High,
                code: "ENG_SQL_INJECTION",
                title: "疑似 SQL 字符串拼接注入风险".into(),
                fix_hint: "请改用参数化绑定 (`params![]` / prepared statement) 替代字符串拼接".into(),
            });
        }
    }

    if matches!(domain, ProfessionDomain::DesignVisual) || pid.contains("frontend") || pid.contains("ui") {
        if (trimmed.contains("组件") || trimmed.contains("页面") || low.contains("tsx") || low.contains("vue"))
            && !low.contains("loading")
            && !trimmed.contains("骨架")
            && !trimmed.contains("加载态")
            && !trimmed.contains("空态")
        {
            hits.push(DomainLintHit {
                severity: LintSeverity::Warn,
                code: "UI_MISSING_STATES",
                title: "界面方案未提及 Loading / Empty / Error 三态".into(),
                fix_hint: "补齐骨架屏加载态、引导空态与可重试错误态，避免上线出现白屏".into(),
            });
        }
    }

    hits
}

fn detect_shot_duration_over_limit(text: &str, max_sec: u32) -> Option<u32> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < chars.len() && matches!(chars[i], 's' | 'S' | '秒') {
                // Skip range expressions like "0-15s" or timestamps like ":15s"
                let prev_is_sep = start > 0 && matches!(chars[start - 1], ':' | '-' | '~' | '—');
                if !prev_is_sep {
                    let num_str: String = chars[start..i].iter().collect();
                    if let Ok(sec) = num_str.parse::<u32>() {
                        if sec > max_sec && sec <= 120 {
                            return Some(sec);
                        }
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

/// Compiles a single Storyboard row + Pinned Anchor Bible into a target AI video engine prompt.
pub fn compile_shot_prompt(
    headers: &[String],
    row: &[String],
    target_id: Option<&str>,
    anchor_bible: &str,
) -> String {
    let mut body_parts = Vec::new();
    for (i, cell) in row.iter().enumerate() {
        let c = cell.trim();
        if c.is_empty() {
            continue;
        }
        let h = headers.get(i).map(String::as_str).unwrap_or("");
        if h.is_empty() {
            body_parts.push(c.to_string());
        } else {
            body_parts.push(format!("{}: {}", h, c));
        }
    }
    let core = body_parts.join(" | ");
    let bible = anchor_bible.trim();
    let dna_prefix = if bible.is_empty() {
        String::new()
    } else {
        format!("[Consistency DNA] {}\n", bible)
    };

    match target_id.unwrap_or("kling_i2v") {
        "mj_keyframe" => format!(
            "{}[Midjourney 首帧静帧]\n{} --ar 16:9 --v 6.1 --stylize 250 --no blurry, extra fingers, distorted face, watermark",
            dna_prefix, core
        ),
        "veo_sora" => format!(
            "{}[Veo / Sora 电影级文生视频]\nCinematic single-take shot (5s): {}. Natural physics lighting, coherent subject motion, film grain. Negative: morphing, face drift, extra limbs, jitter.",
            dna_prefix, core
        ),
        "keyframe_pair" => format!(
            "{}[首尾帧衔接双词]\n- Start Frame (0s): {}\n- End Frame (5s): 保持同一主角服饰与光影锚点，完成镜头动作收尾并定格情绪特写\n- I2V Motion Bridge: Smooth camera motion, natural cloth & hair physics, no morphing, no face swap",
            dna_prefix, core
        ),
        "suno_audio" => format!(
            "[Suno / 音效氛围词]\nScene context: {}. Instrumental cinematic underscore, clean spatial ambience, dynamic emotional swell.",
            core
        ),
        _ => format!(
            "{}[可灵 / 即梦 I2V 成品提示词]\n主体与运镜：{}\n物理质感与画质：电影级自然光影，连贯流畅运动，焦点清晰稳定。\n负面防崩词：no morphing, no extra fingers, no face drift, no text watermark, no abrupt jump cut",
            dna_prefix, core
        ),
    }
}

fn parse_row_duration_secs(headers: &[String], row: &[String]) -> u32 {
    let dur_idx = headers
        .iter()
        .position(|h| h.contains("时长") || h.to_ascii_lowercase().contains("dur") || h.contains("秒"));
    let candidates: Vec<&str> = match dur_idx {
        Some(idx) => row.get(idx).map(|s| vec![s.as_str()]).unwrap_or_default(),
        None => row.iter().map(String::as_str).collect(),
    };
    for cell in candidates {
        let digits: String = cell.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(v) = digits.parse::<u32>() {
            if (1..=60).contains(&v) {
                return v;
            }
        }
    }
    5
}

fn format_srt_time(total_secs: u32) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{:02}:{:02}:{:02},000", h, m, s)
}

/// Deterministic 0-Token `.srt` subtitle timeline exporter (directly importable into Jianying / Premiere).
pub fn export_storyboard_srt(headers: &[String], rows: &[Vec<String>]) -> String {
    let line_idx = headers
        .iter()
        .position(|h| h.contains("台词") || h.contains("旁白") || h.contains("字幕") || h.contains("口播") || h.contains("音效"))
        .unwrap_or_else(|| headers.len().saturating_sub(2).min(row_fallback_idx(headers.len())));
    let mut out = String::new();
    let mut cursor = 0u32;
    for (idx, row) in rows.iter().enumerate() {
        let dur = parse_row_duration_secs(headers, row);
        let text = row
            .get(line_idx)
            .or_else(|| row.get(1))
            .or_else(|| row.first())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("（画面推进）");
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_srt_time(cursor),
            format_srt_time(cursor + dur),
            text
        ));
        cursor += dur;
    }
    out
}

fn row_fallback_idx(header_len: usize) -> usize {
    if header_len >= 3 { 2 } else { header_len.saturating_sub(1) }
}

/// RFC-4180 UTF-8-with-BOM CSV exporter (opens cleanly in Excel with Chinese intact!).
pub fn export_table_csv(headers: &[String], rows: &[Vec<String>]) -> String {
    fn esc(s: &str) -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    }
    let mut out = String::from("\u{FEFF}");
    out.push_str(&headers.iter().map(|h| esc(h)).collect::<Vec<_>>().join(","));
    out.push('\n');
    for row in rows {
        out.push_str(&row.iter().map(|c| esc(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    out
}

/// Exports a full batch prompt pack for all shots in the storyboard.
pub fn export_batch_prompts_markdown(
    headers: &[String],
    rows: &[Vec<String>],
    target_id: Option<&str>,
    anchor_bible: &str,
) -> String {
    let mut out = String::from("# XyzCode 批量 AI 视频分镜提示词包\n\n");
    if !anchor_bible.trim().is_empty() {
        out.push_str(&format!("> **锁定圣经 (Anchor Bible)**：{}\n\n", anchor_bible.trim()));
    }
    for (idx, row) in rows.iter().enumerate() {
        out.push_str(&format!("## Shot #{:02}\n\n```text\n{}\n```\n\n", idx + 1, compile_shot_prompt(headers, row, target_id, anchor_bible)));
    }
    out
}
