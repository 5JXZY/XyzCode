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
    /// <= 12-char everyday plain Chinese subtitle so anyone understands at a glance.
    pub plain_tagline: &'static str,
    /// Concrete 1-sentence real-world example shown dynamically on hover.
    pub example_zh: &'static str,
    pub when_to_use: &'static str,
    pub prompt_contract: &'static str,
    pub quick_action_prompt: &'static str,
}

/// Plain-language scenario filter ("我现在想做什么？") highlighting matching lenses.
#[derive(Debug, Clone, Copy)]
pub struct LensScenarioPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub recommended_ids: &'static [&'static str],
}

/// Curated 2-lens golden combo (1 base + 1 turn) for zero-friction beginners.
#[derive(Debug, Clone, Copy)]
pub struct LensComboPreset {
    pub label: &'static str,
    pub base_id: &'static str,
    pub turn_id: &'static str,
    pub desc: &'static str,
}

pub fn lens_scenario_presets() -> &'static [LensScenarioPreset] {
    static SCENARIOS: &[LensScenarioPreset] = &[
        LensScenarioPreset {
            id: "debug",
            label: "修报错",
            recommended_ids: &["first_principles", "feynman"],
        },
        LensScenarioPreset {
            id: "learn",
            label: "学懂它",
            recommended_ids: &["feynman", "pyramid"],
        },
        LensScenarioPreset {
            id: "refactor",
            label: "精简重构",
            recommended_ids: &["occams_razor", "cross_validation"],
        },
        LensScenarioPreset {
            id: "batch",
            label: "批量活",
            recommended_ids: &["mvp", "pareto"],
        },
        LensScenarioPreset {
            id: "verify",
            label: "验收把关",
            recommended_ids: &["cross_validation", "ablation", "compound"],
        },
    ];
    SCENARIOS
}

pub fn lens_combo_presets() -> &'static [LensComboPreset] {
    static COMBOS: &[LensComboPreset] = &[
        LensComboPreset {
            label: "修Bug搭档",
            base_id: "pyramid",
            turn_id: "first_principles",
            desc: "常驻金字塔（先给结论）+ 本轮第一性（先复现抓根因）",
        },
        LensComboPreset {
            label: "深学搭档",
            base_id: "feynman",
            turn_id: "pyramid",
            desc: "常驻费曼（大白话讲透）+ 本轮金字塔（按层次理脉络）",
        },
        LensComboPreset {
            label: "合入搭档",
            base_id: "occams_razor",
            turn_id: "cross_validation",
            desc: "常驻奥卡姆（删冗余抽象）+ 本轮交叉验证（独立盲审）",
        },
    ];
    COMBOS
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
            plain_tagline: "先复现找真根因，不瞎猜",
            example_zh: "修 Bug 时不让 AI 看一眼报错就乱改；要求它先跑出复现、抓到真正原因、拿实测结果说话。",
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
            plain_tagline: "大白话讲透，绕不圆有坑",
            example_zh: "把复杂代码或新知识当成讲给外行朋友听，不用专业黑话；哪里绕不圆，往往就藏着 Bug。",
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
            plain_tagline: "能复用能删，绝不乱加层",
            example_zh: "AI 天生爱加代码不爱删；开启后它会先找仓库现成实现复用，能删就删、绝不多包无用抽象。",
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
            plain_tagline: "先说结论，再讲 3 件事",
            example_zh: "告别一大段过程流水账：第一句直接给结论，后面只讲「做了什么 / 还剩什么 / 下步计划」。",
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
            plain_tagline: "只问大风险，小事直通",
            example_zh: "不用一遍遍回「按推荐」：只让 AI 在合主干、删数据、对外发送前停下问你，其余可回滚操作直接做。",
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
            plain_tagline: "先出 2 个小样，对路再放量",
            example_zh: "批量改几十个文件、生图或跑评测前，先让它只做 2–3 个小样给你看一页预览，确认对路再全量干。",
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
            plain_tagline: "另开视角盲审，不信自夸",
            example_zh: "写代码的窗口自己验收常会放水；开启后强制独立挑刺，不参考原结论，对照需求和 Diff 重新验真。",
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
            plain_tagline: "拿掉旧规测真假，没用删",
            example_zh: "规则写太长不知哪条管用？逐条假设拿掉：拿掉后效果不变的直接删，文字管不住的改成脚本硬锁。",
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
            plain_tagline: "纠正两次，写进永久手册",
            example_zh: "同一个毛病提醒 AI 两次就提炼成一句 40 字原则存进复利手册；以后换任何模型都自动遵守，不用重教。",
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

// =============================================================================
// Custom User Cognitive Lenses (Extensible Thinking Models)
// =============================================================================

/// User-defined custom thinking / learning / troubleshooting model persisted locally.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLens {
    pub id: String,
    pub name: String,
    pub motto: String,
    pub when_to_use: String,
    pub prompt_contract: String,
    pub created_at: String,
}

/// Curated 1-click extension presets users can add in a single click without typing boilerplate.
pub fn preset_custom_lenses() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        (
            "逆向思维",
            "反过来想，怎样一定会失败",
            "架构评审、上线前排雷、风控设计时，先假设项目失败再倒推规避路径",
            "【思维透镜·逆向思维】先列出导致本方案失败、崩盘或踩坑的 3 个最可能原因，再据此倒推出必须前置的防线与最小改动方案。",
        ),
        (
            "控制变量法",
            "每次只动一个变量，用对比证真",
            "性能调优、偶发 Bug、多因素故障排查时，严禁同时乱改多个条件",
            "【思维透镜·控制变量法】严格固定基线，每次只改变 1 个变量并记录实测对比数据，禁止同时修改多处猜测，直到定位唯一因果因子。",
        ),
        (
            "苏格拉底追问",
            "用连环提问逼近核心真相",
            "需求模糊、学习深水区概念或厘清产品决策时，通过反问帮用户自己想透",
            "【思维透镜·苏格拉底追问】不要急着抛出一大段标准答案。先提炼 2–3 个直击本质的启发式追问帮我澄清前提，再逐步共同收敛结论。",
        ),
    ]
}

pub fn new_custom_lens(
    name: impl Into<String>,
    motto: impl Into<String>,
    when_to_use: impl Into<String>,
    prompt_contract: impl Into<String>,
) -> CustomLens {
    let n = name.into().trim().to_string();
    let m = motto.into().trim().to_string();
    let w = when_to_use.into().trim().to_string();
    let raw_c = prompt_contract.into().trim().to_string();
    let contract = if raw_c.is_empty() {
        format!("【思维透镜·{}】{}。适用场景：{}。", n, m, w)
    } else {
        raw_c
    };
    CustomLens {
        id: format!("custom_{}", &Uuid::new_v4().to_string()[..8]),
        name: if n.is_empty() { "自定义思维法".into() } else { n },
        motto: if m.is_empty() { "保持清晰判断".into() } else { m },
        when_to_use: if w.is_empty() { "通用排查与学习场景".into() } else { w },
        prompt_contract: contract,
        created_at: Utc::now().to_rfc3339(),
    }
}

/// Resolves either a built-in lens or a user custom lens into `(id, name, motto, prompt_contract)`.
pub fn resolve_any_lens<'a>(
    id: &str,
    custom_lenses: &'a [CustomLens],
) -> Option<(String, String, String, String)> {
    if let Some(b) = find_lens_by_id(id) {
        return Some((
            b.id.to_string(),
            b.name.to_string(),
            b.motto.to_string(),
            b.prompt_contract.to_string(),
        ));
    }
    let q = id.trim().to_lowercase();
    custom_lenses
        .iter()
        .find(|c| c.id.to_lowercase() == q || c.name.to_lowercase() == q)
        .map(|c| {
            (
                c.id.clone(),
                c.name.clone(),
                c.motto.clone(),
                c.prompt_contract.clone(),
            )
        })
}

/// Extended prompt formatter supporting both built-in 9 lenses + custom user lenses (still capped at 2).
pub fn format_cognitive_prompt_section_with_custom(
    state: &ActiveLensState,
    custom_lenses: &[CustomLens],
    compound_rules: &[CompoundRule],
) -> String {
    let mut blocks: Vec<String> = Vec::new();
    let mut injected_ids: Vec<String> = Vec::new();

    if let Some(base_id) = state.base_lens.as_deref() {
        if let Some((lid, _, _, contract)) = resolve_any_lens(base_id, custom_lenses) {
            blocks.push(contract);
            injected_ids.push(lid);
        }
    }
    if let Some(turn_id) = state.turn_lens.as_deref() {
        if let Some((lid, _, _, contract)) = resolve_any_lens(turn_id, custom_lenses) {
            if !injected_ids.contains(&lid) {
                blocks.push(contract);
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

// =============================================================================
// Rule Ablation Lab (0-Token Subtraction & Hard-Hook Upgrade Engine)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AblationVerdict {
    KeepActive,
    DeleteCandidate,
    UpgradeToHardHook,
}

impl AblationVerdict {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::KeepActive => "精炼有效 · 保留",
            Self::DeleteCandidate => "建议消融删减",
            Self::UpgradeToHardHook => "建议转硬锁/Hook",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleAblationItem {
    pub target_kind: String, // "project_rule" | "ledger_rule" | "compound_rule"
    pub target_id: String,
    pub label: String,
    pub char_count: usize,
    pub hit_count: u32,
    pub verdict: AblationVerdict,
    pub reason: String,
    pub suggested_action: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleAblationReport {
    pub total_audited: usize,
    pub keep_count: usize,
    pub prune_count: usize,
    pub hook_upgrade_count: usize,
    pub estimated_tokens_reclaimable: usize,
    pub items: Vec<RuleAblationItem>,
}

/// Deterministic 0-Token Rule Ablation Analyzer:
/// Identifies verbose/stale prose rules to delete AND hard-prohibition rules that prose
/// alone fails to enforce (recommending deterministic Guardrail / Hook upgrades).
pub fn evaluate_rule_ablation(
    project_rules: &[(String, String, usize)], // (rel_path, content_preview, char_count)
    ledger_rules: &[(String, String, u32, i64)], // (id, text, hit_count, age_days)
    compound_rules: &[CompoundRule],
) -> RuleAblationReport {
    let hard_constraint_cues = [
        "严禁", "禁止", "不得", "不要改", "不准", "不可提交", "密钥", "secret", ".env",
        "既有测试", "push main", "force push", "rm -rf", "drop table", "delete",
    ];
    let mut items: Vec<RuleAblationItem> = Vec::new();
    let mut keep_count = 0usize;
    let mut prune_count = 0usize;
    let mut hook_upgrade_count = 0usize;
    let mut reclaim_chars = 0usize;

    for (rel_path, preview, chars) in project_rules {
        let lower = preview.to_lowercase();
        let has_hard_cue = hard_constraint_cues.iter().any(|c| lower.contains(c));
        let (verdict, reason, action) = if *chars > 1_800 {
            prune_count += 1;
            reclaim_chars += chars.saturating_sub(600);
            (
                AblationVerdict::DeleteCandidate,
                format!("规则文件过长（{} 字），容易稀释模型注意力并拖慢强模型", chars),
                "拆分为按 Glob 触发的小文件，或做消融实验删除不产生差异的旧条款".into(),
            )
        } else if has_hard_cue {
            hook_upgrade_count += 1;
            (
                AblationVerdict::UpgradeToHardHook,
                "包含红线禁止类规则，仅靠自然语言强调在长上下文下仍可能漏防".into(),
                "一键升级为 XyzCode 确定性代码硬锁或 .xyzcode/hooks/ 脚本护栏".into(),
            )
        } else {
            keep_count += 1;
            (
                AblationVerdict::KeepActive,
                format!("篇幅精炼（{} 字），适合继续保留", chars),
                "保持现状".into(),
            )
        };
        items.push(RuleAblationItem {
            target_kind: "project_rule".into(),
            target_id: rel_path.clone(),
            label: rel_path.clone(),
            char_count: *chars,
            hit_count: 1,
            verdict,
            reason,
            suggested_action: action,
        });
    }

    for (id, text, hits, age_days) in ledger_rules {
        let lower = text.to_lowercase();
        let chars = text.chars().count();
        let has_hard_cue = hard_constraint_cues.iter().any(|c| lower.contains(c));
        let (verdict, reason, action) = if *hits == 0 && *age_days >= 14 {
            prune_count += 1;
            reclaim_chars += chars;
            (
                AblationVerdict::DeleteCandidate,
                format!("已沉淀 {} 天但 0 次命中，抽掉不影响当前效果", age_days),
                "执行消融删减（结案归档）".into(),
            )
        } else if has_hard_cue {
            hook_upgrade_count += 1;
            (
                AblationVerdict::UpgradeToHardHook,
                "属于硬约束禁令，靠文字提醒不稳定".into(),
                "升级为确定性护栏/脚本 Hook".into(),
            )
        } else if chars > 240 {
            prune_count += 1;
            reclaim_chars += chars / 2;
            (
                AblationVerdict::DeleteCandidate,
                format!("单条规则偏长（{} 字），建议压缩为 40 字内原则", chars),
                "精简文字或结案".into(),
            )
        } else {
            keep_count += 1;
            (
                AblationVerdict::KeepActive,
                format!("命中 {} 次且简短清晰", hits),
                "继续保留".into(),
            )
        };
        items.push(RuleAblationItem {
            target_kind: "ledger_rule".into(),
            target_id: id.clone(),
            label: text.chars().take(42).collect(),
            char_count: chars,
            hit_count: *hits,
            verdict,
            reason,
            suggested_action: action,
        });
    }

    for r in compound_rules.iter().filter(|r| r.enabled) {
        let lower = r.content.to_lowercase();
        let chars = r.content.chars().count();
        let has_hard_cue = hard_constraint_cues.iter().any(|c| lower.contains(c));
        let (verdict, reason, action) = if has_hard_cue {
            hook_upgrade_count += 1;
            (
                AblationVerdict::UpgradeToHardHook,
                "复利规则涉及强禁令/测试/密钥红线，建议固化为脚本 Hook".into(),
                "生成 .xyzcode/hooks/ 确定性检查脚本".into(),
            )
        } else if chars > 100 {
            prune_count += 1;
            reclaim_chars += chars.saturating_sub(40);
            (
                AblationVerdict::DeleteCandidate,
                format!("复利条款偏长（{} 字），建议提炼到 40 字以内", chars),
                "精简或停用该条目".into(),
            )
        } else {
            keep_count += 1;
            (
                AblationVerdict::KeepActive,
                "简短高信号跨模型原则".into(),
                "保留生效".into(),
            )
        };
        items.push(RuleAblationItem {
            target_kind: "compound_rule".into(),
            target_id: r.id.clone(),
            label: format!("{} · {}", r.title, r.content.chars().take(28).collect::<String>()),
            char_count: chars,
            hit_count: r.hit_count,
            verdict,
            reason,
            suggested_action: action,
        });
    }

    RuleAblationReport {
        total_audited: items.len(),
        keep_count,
        prune_count,
        hook_upgrade_count,
        estimated_tokens_reclaimable: (reclaim_chars / 3).max(if prune_count > 0 { 15 } else { 0 }),
        items,
    }
}

/// Generates a deterministic pre-check PowerShell/shell hook script for a prose rule upgraded via Ablation.
pub fn generate_hard_hook_script(label: &str, rule_text: &str) -> (String, String) {
    let slug: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(24)
        .collect();
    let safe_slug = if slug.is_empty() {
        format!("rule-{}", &Uuid::new_v4().to_string()[..6])
    } else {
        slug
    };
    let filename = format!("guard-{}.ps1", safe_slug);
    let body = format!(
        "# XyzCode Deterministic Hard Hook (Upgraded via Rule Ablation)\n\
         # Source Rule: {}\n\
         # Detail: {}\n\
         $ErrorActionPreference = 'Stop'\n\
         $diff = git diff --cached --name-only 2>$null\n\
         if ($diff -match '\\.env$|secrets\\.vault') {{\n\
             Write-Error 'XyzCode Hard Hook Blocked: Secret file detected in staged changes!'\n\
             exit 1\n\
         }}\n\
         Write-Output 'XyzCode Hard Hook PASS: {}'\n",
        label.replace('\n', " "),
        rule_text.replace('\n', " "),
        safe_slug
    );
    (filename, body)
}

