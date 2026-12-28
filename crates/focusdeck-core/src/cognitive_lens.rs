//! XyzCode Cognitive Lens & Personal Compound Handbook Engine (100% Pure Rust, 0 LLM Tokens).
//!
//! Organizes 9 timeless engineering & learning principles into 3 collapsible lifecycle stages,
//! performs <1ms L0 intent & repeated-correction detection, enforces Occam's Razor lens capping
//! (max 1 persistent base lens + 1 turn lens), and persists a cross-model Compound Handbook.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 3 lifecycle stages grouping the 9 principles into clean collapsible categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LensStage {
    /// 1-3: See through the problem & keep solutions minimal.
    InsightAndSimplicity,
    /// 4-6: Lower communication, approval & trial-and-error costs.
    LeverageAndFlow,
    /// 7-9: Independent verification, rule subtraction & compounding habits.
    VerifyAndCompound,
}

impl LensStage {
    pub fn all() -> &'static [Self] {
        &[
            Self::InsightAndSimplicity,
            Self::LeverageAndFlow,
            Self::VerifyAndCompound,
        ]
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::InsightAndSimplicity => "一、看透与精简（排查 · 理解 · 瘦身）",
            Self::LeverageAndFlow => "二、降本与拍板（拆解 · 授权 · 试错）",
            Self::VerifyAndCompound => "三、验真与复利（盲审 · 消融 · 沉淀）",
        }
    }

    pub fn short_title(self) -> &'static str {
        match self {
            Self::InsightAndSimplicity => "看透与精简",
            Self::LeverageAndFlow => "降本与拍板",
            Self::VerifyAndCompound => "验真与复利",
        }
    }
}

/// Static definition of a timeless cognitive / troubleshooting / learning principle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveLens {
    pub id: &'static str,
    pub index: u8,
    pub stage: LensStage,
    pub name: &'static str,
    pub slash_alias: &'static str,
    pub motto: &'static str,
    pub when_to_use: &'static str,
    pub prompt_contract: &'static str,
    pub quick_action_prompt: &'static str,
}

/// Persisted active lens selection (Occam's Razor: max 1 base + 1 turn lens).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveLensState {
    pub base_lens: Option<String>,
    pub turn_lens: Option<String>,
    pub auto_suggest: bool,
}

impl Default for ActiveLensState {
    fn default() -> Self {
        Self {
            base_lens: None,
            turn_lens: None,
            auto_suggest: true,
        }
    }
}

/// A real-time L0 recommendation surfaced calmly above the composer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LensSuggestion {
    pub lens_id: String,
    pub lens_name: String,
    pub reason: String,
}

/// Triggered when the user repeats a similar correction >= 2 times.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompoundPromptCandidate {
    pub suggested_title: String,
    pub suggested_rule: String,
    pub trigger_count: usize,
}

/// Combined L0 guidance returned in <1ms on draft/diff updates.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LensGuidance {
    pub category_hint: String,
    pub suggestions: Vec<LensSuggestion>,
    pub compound_candidate: Option<CompoundPromptCandidate>,
}

/// Persisted cross-model rule in the user's Personal Compound Handbook.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompoundRule {
    pub id: String,
    pub title: String,
    pub lens_id: String,
    pub content: String,
    pub enabled: bool,
    pub hit_count: u32,
    pub created_at: String,
}

/// Returns all 9 built-in timeless principles in canonical 3-stage order.
pub fn builtin_cognitive_lenses() -> &'static [CognitiveLens] {
    static LENSES: &[CognitiveLens] = &[
        CognitiveLens {
            id: "first_principles",
            index: 1,
            stage: LensStage::InsightAndSimplicity,
            name: "第一性原理",
            slash_alias: "/第一性",
            motto: "回到事物的本质",
            when_to_use: "修 Bug、排查报错、定位隐蔽根因时，拒绝顺着报错表象瞎猜",
            prompt_contract: "【思维透镜·第一性原理】严禁顺着报错表象猜测。必须先在原环境复现问题、定位真实根因、拿实测运行结果验证修复；回复严格区分「已核实事实」与「待验证推断」。",
            quick_action_prompt: "请按【第一性原理】重新排查：先给出最小复现步骤与真实根因，再提供修复，并严格分开写出「已核实事实」与「待验证推断」。",
        },
        CognitiveLens {
            id: "feynman",
            index: 2,
            stage: LensStage::InsightAndSimplicity,
            name: "费曼学习法",
            slash_alias: "/费曼",
            motto: "讲不明白，就是没想明白",
            when_to_use: "学习新技术、读懂复杂代码、合入前检查方案是否存在逻辑漏洞",
            prompt_contract: "【思维透镜·费曼学习法】禁用晦涩术语堆砌，用外行也能听懂的大白话与直观类比讲清核心逻辑与改动链路；主动标出逻辑中可能绕不圆的脆弱点，并在文末给出 1 个检验理解的小问题。",
            quick_action_prompt: "请按【费曼学习法】把上面的方案/改动用大白话重新讲一遍：不堆术语，讲清输入→处理→结果，并诚实指出最容易藏坑的一处。",
        },
        CognitiveLens {
            id: "occams_razor",
            index: 3,
            stage: LensStage::InsightAndSimplicity,
            name: "奥卡姆剃刀",
            slash_alias: "/奥卡姆",
            motto: "如无必要，勿增实体",
            when_to_use: "重构、代码瘦身、合入前自检，防止 AI 多包一层无用抽象或假想兼容",
            prompt_contract: "【思维透镜·奥卡姆剃刀】如无必要，勿增实体。改动前先检查仓库是否有现成实现可直接复用；尽量少引入新概念、少包装抽象层、少改文件，能复用不新写，能删除不保留冗余分支。",
            quick_action_prompt: "请拿【奥卡姆剃刀】审视刚才的改动：哪些抽象层、分支或文件可以删掉或直接复用现有实现？给出最简最小改动方案。",
        },
        CognitiveLens {
            id: "pyramid",
            index: 4,
            stage: LensStage::LeverageAndFlow,
            name: "金字塔原理",
            slash_alias: "/金字塔",
            motto: "先说结论，再讲依据",
            when_to_use: "派发复杂需求、做架构拆解、要求高效进度汇报时避免过程流水账",
            prompt_contract: "【思维透镜·金字塔原理】先定顶层原则再逐层拆解；汇报第一句必须直接给出核心结论，随后只回答三件事：1) 做了什么 2) 还剩什么 3) 整体计划，严禁流水账。",
            quick_action_prompt: "请按【金字塔原理】重整方案：首句给核心结论，随后分三段简述「做了什么 / 还剩什么 / 整体计划」。",
        },
        CognitiveLens {
            id: "pareto",
            index: 5,
            stage: LensStage::LeverageAndFlow,
            name: "二八法则",
            slash_alias: "/二八",
            motto: "关键少数决定大部分结果",
            when_to_use: "长任务推进时减少反复确认，只把不可逆高风险动作留给人工拍板",
            prompt_contract: "【思维透镜·二八法则】聚焦 20% 关键不可逆风险（合主干、删数据、对外发送、破坏性变更）提前停下请我拍板；其余 80% 可回滚的常规改动与测试按推荐方案直接推进，不必反复请示。",
            quick_action_prompt: "请按【二八法则】推进：可回滚常规项按推荐直接完成，仅列出需要我拍板的不可逆关键决策项。",
        },
        CognitiveLens {
            id: "mvp",
            index: 6,
            stage: LensStage::LeverageAndFlow,
            name: "最小可行原则",
            slash_alias: "/mvp",
            motto: "先用最小代价验证方向",
            when_to_use: "批量修改、批量生成、重型重构或长评测前，先抽样看效果再放量",
            prompt_contract: "【思维透镜·最小可行原则】面对批量或高成本任务，严禁一次性全量铺开。先用最小代价跑出 2–3 个代表性小样并输出一页清晰预览，等我确认方向无误后再批量放量。",
            quick_action_prompt: "请按【最小可行原则】先只做 2 个代表性小样给我看一页预览，确认方向对路后再全量推进。",
        },
        CognitiveLens {
            id: "cross_validation",
            index: 7,
            stage: LensStage::VerifyAndCompound,
            name: "交叉验证",
            slash_alias: "/盲审",
            motto: "不能既当裁判员又当运动员",
            when_to_use: "关键改动合入前、高风险修复验收时，要求完全独立视角盲审",
            prompt_contract: "【思维透镜·交叉验证】切换为完全独立的盲审裁判视角：严禁盲信先前的自证结论，直接对照原始需求、边界用例与实际 Diff/运行输出逐条验真，重点挑出隐藏缺陷与放水测试。",
            quick_action_prompt: "请切换【交叉验证·独立盲审】视角：不要参考之前的乐观结论，完全独立地从需求、边界条件和真实 Diff 重新核验隐患。",
        },
        CognitiveLens {
            id: "ablation",
            index: 8,
            stage: LensStage::VerifyAndCompound,
            name: "消融实验",
            slash_alias: "/消融",
            motto: "拿掉一个部分，看它到底有没有用",
            when_to_use: "清理膨胀的规则/提示词/配置，或判断某项复杂机制是否真的带来收益",
            prompt_contract: "【思维透镜·消融实验】对现有规则、依赖或配置做减法评估：逐项假设拿掉它后的真实影响——拿掉后效果不变的果断删除；文字反复强调仍管不住的，建议升级为确定性脚本或代码硬锁。",
            quick_action_prompt: "请做一次【消融实验】审计：列出当前方案/规则中拿掉也不影响效果的冗余项，以及必须转为代码硬约束的项。",
        },
        CognitiveLens {
            id: "compound",
            index: 9,
            stage: LensStage::VerifyAndCompound,
            name: "复利效应",
            slash_alias: "/复利",
            motto: "同一纠正说两次就沉淀成规则",
            when_to_use: "踩完坑、纠偏完成后，提炼一条跨模型永久复用的简短原则",
            prompt_contract: "【思维透镜·复利效应】在解决当前问题后，额外提炼 1 条不超过 40 字、跨模型通用的个人复利原则（触发条件 + 动作准则），方便我一键存入个人复利手册。",
            quick_action_prompt: "请按【复利效应】总结本次排障/纠偏：提炼 1 条 40 字以内、以后换任何模型都能直接生效的通用原则。",
        },
    ];
    LENSES
}

pub fn find_lens_by_id(id: &str) -> Option<&'static CognitiveLens> {
    let key = id.trim().to_lowercase();
    builtin_cognitive_lenses()
        .iter()
        .find(|l| l.id == key || l.name == id.trim() || l.slash_alias == key)
}

pub fn lenses_by_stage(stage: LensStage) -> Vec<&'static CognitiveLens> {
    builtin_cognitive_lenses()
        .iter()
        .filter(|l| l.stage == stage)
        .collect()
}

/// L0 <1ms zero-token intent & repeated-correction analyzer.
/// Returns at most 2 calm, high-precision suggestions (Occam's Razor: never spam).
pub fn analyze_lens_guidance(
    draft: &str,
    changed_files: usize,
    changed_lines: usize,
    recent_user_messages: &[String],
) -> LensGuidance {
    let trimmed = draft.trim();
    let lower = trimmed.to_lowercase();
    let mut suggestions: Vec<LensSuggestion> = Vec::new();
    let mut category_hint = String::new();

    let push_unique = |list: &mut Vec<LensSuggestion>, id: &str, reason: &str| {
        if list.len() >= 2 || list.iter().any(|s| s.lens_id == id) {
            return;
        }
        if let Some(l) = find_lens_by_id(id) {
            list.push(LensSuggestion {
                lens_id: l.id.to_string(),
                lens_name: l.name.to_string(),
                reason: reason.to_string(),
            });
        }
    };

    if !trimmed.is_empty() {
        // 1. Debugging / Bug / Error hunting
        let is_debug = [
            "报错", "bug", "error", "panic", "失败", "崩溃", "排查", "为什么不", "修复", "不生效", "异常", "timeout", "failed",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_debug {
            category_hint = "排查建议".into();
            push_unique(&mut suggestions, "first_principles", "先复现找根因，事实与推断分离");
            push_unique(&mut suggestions, "feynman", "用大白话讲清链路，揪出隐蔽逻辑坑");
        }

        // 2. Learning / Explanation / Understanding
        let is_learn = [
            "学习", "解释", "原理", "看不懂", "怎么理解", "没理解", "为什么这样", "教程", "入门", "概念", "explain", "learn",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_learn {
            if category_hint.is_empty() {
                category_hint = "学习建议".into();
            }
            push_unique(&mut suggestions, "feynman", "禁用术语，大白话+类比真正吃透");
            push_unique(&mut suggestions, "pyramid", "结论先行，按层次拆解脉络");
        }

        // 3. Batch / Heavy / Refactor / Architecture
        let is_batch_or_refactor = [
            "批量", "全部修改", "全部生成", "重构", "架构", "设计方案", "精简", "臃肿", "太复杂", "优化", "refactor", "batch",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_batch_or_refactor {
            if category_hint.is_empty() {
                category_hint = "提效建议".into();
            }
            if lower.contains("批量") || lower.contains("全部") || lower.contains("batch") {
                push_unique(&mut suggestions, "mvp", "先跑 2–3 个小样预览，对了再放量");
            }
            push_unique(&mut suggestions, "occams_razor", "先查复用、少引抽象，能删不增");
            push_unique(&mut suggestions, "pyramid", "先定顶层原则再逐层拆解");
        }

        // 4. Review / Merge / Rules cleanup
        let is_verify = [
            "合入", "合并", "验收", "审阅", "review", "merge", "pr", "提交",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_verify {
            if category_hint.is_empty() {
                category_hint = "验收建议".into();
            }
            push_unique(&mut suggestions, "cross_validation", "隔离盲审，不看原结论独立验真");
            push_unique(&mut suggestions, "occams_razor", "合入前做减法，清理多余包装");
        }

        let is_rules = [
            "agents.md", "规则", "提示词", "prompt", "skill", "太长", "失效",
        ]
        .iter()
        .any(|kw| lower.contains(kw));
        if is_rules {
            if category_hint.is_empty() {
                category_hint = "治理建议".into();
            }
            push_unique(&mut suggestions, "ablation", "逐条抽空重测，没用就删、漏拦改硬锁");
            push_unique(&mut suggestions, "compound", "沉淀为跨模型复用的简短原则");
        }
    } else if changed_files >= 3 || changed_lines >= 120 {
        // Idle composer with a non-trivial uncommitted diff -> subtle verification suggestion
        category_hint = "合入前建议".into();
        push_unique(&mut suggestions, "cross_validation", "变更较多，建议独立盲审验真");
        push_unique(&mut suggestions, "occams_razor", "自检能否复用现成实现并做减法");
    }

    // Repeated-correction detector -> Compound Handbook moment (>= 2 correction turns)
    let correction_markers = [
        "不要再", "别再", "又忘了", "已经说过", "我说过", "讲不明白", "没理解", "再解释一遍", "还是错", "沉淀下来", "记住以后",
    ];
    let mut corr_hits = 0usize;
    let mut latest_corr: Option<String> = None;
    for msg in recent_user_messages.iter().rev().take(8) {
        if correction_markers.iter().any(|m| msg.contains(m)) {
            corr_hits += 1;
            if latest_corr.is_none() {
                latest_corr = Some(msg.trim().to_string());
            }
        }
    }
    if !trimmed.is_empty() && correction_markers.iter().any(|m| trimmed.contains(m)) {
        corr_hits += 1;
        latest_corr = Some(trimmed.to_string());
    }

    let compound_candidate = if corr_hits >= 2 {
        latest_corr.map(|sample| {
            let short: String = sample.chars().take(48).collect();
            CompoundPromptCandidate {
                suggested_title: "高频纠偏沉淀".into(),
                suggested_rule: short,
                trigger_count: corr_hits,
            }
        })
    } else {
        None
    };

    LensGuidance {
        category_hint,
        suggestions,
        compound_candidate,
    }
}

/// Formats active lenses (max 2) + enabled Compound Handbook rules for system prompt injection.
/// Returns empty string when neither is active (0 extra token tax!).
pub fn format_cognitive_prompt_section(
    state: &ActiveLensState,
    compound_rules: &[CompoundRule],
) -> String {
    let mut blocks: Vec<String> = Vec::new();
    let mut injected_ids: Vec<&str> = Vec::new();

    if let Some(base_id) = state.base_lens.as_deref() {
        if let Some(lens) = find_lens_by_id(base_id) {
            blocks.push(lens.prompt_contract.to_string());
            injected_ids.push(lens.id);
        }
    }
    if let Some(turn_id) = state.turn_lens.as_deref() {
        if let Some(lens) = find_lens_by_id(turn_id) {
            if !injected_ids.contains(&lens.id) {
                blocks.push(lens.prompt_contract.to_string());
            }
        }
    }

    let enabled_rules: Vec<&CompoundRule> = compound_rules
        .iter()
        .filter(|r| r.enabled && !r.content.trim().is_empty())
        .take(8)
        .collect();
    if !enabled_rules.is_empty() {
        let lines: Vec<String> = enabled_rules
            .iter()
            .map(|r| format!("- [{}] {}", r.title, r.content.trim()))
            .collect();
        blocks.push(format!(
            "【XyzCode 个人复利手册（跨模型永久生效，严格遵守）】\n{}",
            lines.join("\n")
        ));
    }

    blocks.join("\n\n")
}

/// Creates a new persisted Compound Handbook rule.
pub fn new_compound_rule(title: impl Into<String>, lens_id: impl Into<String>, content: impl Into<String>) -> CompoundRule {
    let t = title.into().trim().to_string();
    let c = content.into().trim().to_string();
    CompoundRule {
        id: format!("cmp_{}", &Uuid::new_v4().to_string()[..8]),
        title: if t.is_empty() { "个人复利原则".into() } else { t },
        lens_id: lens_id.into(),
        content: c,
        enabled: true,
        hit_count: 0,
        created_at: Utc::now().to_rfc3339(),
    }
}

/// Renders the Personal Compound Handbook as a clean `.xyzcode/rules/compound-handbook.md` file.
pub fn render_compound_handbook_markdown(rules: &[CompoundRule]) -> String {
    let mut out = String::from(
        "---\ndescription: XyzCode 个人复利手册（跨模型通用原则）\nalwaysApply: true\n---\n\n# XyzCode 个人复利手册\n\n",
    );
    if rules.is_empty() {
        out.push_str("> 暂无沉淀条目。同一纠正出现两次时，提炼一条简短原则追加于此。\n");
        return out;
    }
    for (idx, r) in rules.iter().filter(|r| r.enabled).enumerate() {
        let lens_lbl = find_lens_by_id(&r.lens_id)
            .map(|l| l.name)
            .unwrap_or("复利效应");
        out.push_str(&format!(
            "{}. **[{} · {}]** {}\n",
            idx + 1,
            r.title,
            lens_lbl,
            r.content.trim()
        ));
    }
    out
}
