//! XyzCode v3.0 Universal Profession Engine (100% Pure Rust, Zero External Files):
//! - 8 Super-Categories covering 95% of knowledge work
//! - 24 Curated High-Value Profession Archetypes (Engineering, Video/Director, Legal, Finance, Writing/Product, Design, Growth/Ops, Medical/Edu)
//! - Adaptive Workspace Morphing Schema (5-slot segmented roles, native canvas primitive, clarity quick-answer chips, Oracle 3.0 next-3-moves, Red-Blue Adversarial Roundtable pair & Companion Persona)
//! - Infinite Meta-Profession Synthesizer (`synthesize_custom_profession`) for ANY niche profession in the world!

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfessionDomain {
    Engineering,
    VideoCreative,
    LegalCompliance,
    FinanceAnalysis,
    WritingProduct,
    DesignVisual,
    GrowthOps,
    Custom,
}

impl ProfessionDomain {
    pub const ALL: [ProfessionDomain; 8] = [
        ProfessionDomain::Engineering,
        ProfessionDomain::VideoCreative,
        ProfessionDomain::LegalCompliance,
        ProfessionDomain::FinanceAnalysis,
        ProfessionDomain::WritingProduct,
        ProfessionDomain::DesignVisual,
        ProfessionDomain::GrowthOps,
        ProfessionDomain::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProfessionDomain::Engineering => "写代码 / 排障架构",
            ProfessionDomain::VideoCreative => "做视频 / 剧本分镜",
            ProfessionDomain::LegalCompliance => "审合同 / 法律合规",
            ProfessionDomain::FinanceAnalysis => "做分析 / 财务研报",
            ProfessionDomain::WritingProduct => "写方案 / 文档长文",
            ProfessionDomain::DesignVisual => "做设计 / 视觉评审",
            ProfessionDomain::GrowthOps => "搞增长 / 运营出海",
            ProfessionDomain::Custom => "自定义任意职业",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            ProfessionDomain::Engineering => "研发",
            ProfessionDomain::VideoCreative => "影视",
            ProfessionDomain::LegalCompliance => "法务",
            ProfessionDomain::FinanceAnalysis => "财投",
            ProfessionDomain::WritingProduct => "方案",
            ProfessionDomain::DesignVisual => "设计",
            ProfessionDomain::GrowthOps => "增长",
            ProfessionDomain::Custom => "自创",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            ProfessionDomain::Engineering => "全栈 / 前端 / 运维 / 安全 / 测试 / 独立开发",
            ProfessionDomain::VideoCreative => "影视导演 / 短剧编剧 / 剪辑 / 游戏策划",
            ProfessionDomain::LegalCompliance => "执业律师 / 企业法务 / 知识产权 / 招投标",
            ProfessionDomain::FinanceAnalysis => "财务 CFO / 投研分析 / 数据 AI / 临床科研",
            ProfessionDomain::WritingProduct => "产品经理 PRD / 深度写作 / 学术论文 / 教研",
            ProfessionDomain::DesignVisual => "UI 交互 / 品牌视觉 / 建筑空间设计",
            ProfessionDomain::GrowthOps => "增长运营 / 跨境出海 / 客户成功 / HRBP",
            ProfessionDomain::Custom => "一句话克隆全世界任意细分职业工作台",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceCanvasKind {
    CodeDiff,
    RedlineDoc,
    Storyboard,
    DecisionMatrix,
    ChecklistBoard,
}

impl WorkspaceCanvasKind {
    pub fn label(self) -> &'static str {
        match self {
            WorkspaceCanvasKind::CodeDiff => "代码 Diff",
            WorkspaceCanvasKind::RedlineDoc => "红蓝修订",
            WorkspaceCanvasKind::Storyboard => "分镜·参考墙",
            WorkspaceCanvasKind::DecisionMatrix => "决策矩阵",
            WorkspaceCanvasKind::ChecklistBoard => "交付看板",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProfessionTemplate {
    pub title: &'static str,
    pub prompt: &'static str,
    pub criteria: &'static str,
}

#[derive(Debug, Clone)]
pub struct ProfessionPack {
    pub id: &'static str,
    pub name: &'static str,
    pub domain: ProfessionDomain,
    pub canvas_kind: WorkspaceCanvasKind,
    pub tagline: &'static str,
    pub hard_constraints: &'static [&'static str],
    pub role_slots: [(&'static str, &'static str); 5],
    pub clarify_chips: &'static [(&'static str, &'static [&'static str])],
    pub next_moves: &'static [(&'static str, &'static str)],
    pub adversarial_pair: (&'static str, &'static str, &'static str, &'static str),
    pub companion_persona: (&'static str, &'static str),
    pub templates: &'static [ProfessionTemplate],
}

/// User-synthesized custom profession stored in SQLite `meta` (supports sharing via JSON!).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomProfessionPack {
    pub id: String,
    pub name: String,
    pub domain: ProfessionDomain,
    pub canvas_kind: WorkspaceCanvasKind,
    pub tagline: String,
    pub hard_constraints: Vec<String>,
    pub role_slots: Vec<(String, String)>,
    pub clarify_chips: Vec<(String, Vec<String>)>,
    pub next_moves: Vec<(String, String)>,
    pub adversarial_pair: (String, String, String, String),
    pub companion_persona: (String, String),
}

/// Unified owned view over either a built-in 24 ProfessionPack or a user-synthesized CustomProfessionPack.
#[derive(Debug, Clone)]
pub struct ResolvedProfession {
    pub id: String,
    pub name: String,
    pub domain: ProfessionDomain,
    pub canvas_kind: WorkspaceCanvasKind,
    pub tagline: String,
    pub hard_constraints: Vec<String>,
    pub role_slots: Vec<(String, String)>,
    pub clarify_chips: Vec<(String, Vec<String>)>,
    pub next_moves: Vec<(String, String)>,
    pub adversarial_pair: (String, String, String, String),
    pub companion_persona: (String, String),
    pub is_custom: bool,
}

impl From<&ProfessionPack> for ResolvedProfession {
    fn from(p: &ProfessionPack) -> Self {
        Self {
            id: p.id.to_string(),
            name: p.name.to_string(),
            domain: p.domain,
            canvas_kind: p.canvas_kind,
            tagline: p.tagline.to_string(),
            hard_constraints: p.hard_constraints.iter().map(|s| (*s).to_string()).collect(),
            role_slots: p
                .role_slots
                .iter()
                .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
                .collect(),
            clarify_chips: p
                .clarify_chips
                .iter()
                .map(|(k, vals)| {
                    (
                        (*k).to_string(),
                        vals.iter().map(|v| (*v).to_string()).collect(),
                    )
                })
                .collect(),
            next_moves: p
                .next_moves
                .iter()
                .map(|(l, pr)| ((*l).to_string(), (*pr).to_string()))
                .collect(),
            adversarial_pair: (
                p.adversarial_pair.0.to_string(),
                p.adversarial_pair.1.to_string(),
                p.adversarial_pair.2.to_string(),
                p.adversarial_pair.3.to_string(),
            ),
            companion_persona: (
                p.companion_persona.0.to_string(),
                p.companion_persona.1.to_string(),
            ),
            is_custom: false,
        }
    }
}

impl From<&CustomProfessionPack> for ResolvedProfession {
    fn from(c: &CustomProfessionPack) -> Self {
        Self {
            id: c.id.clone(),
            name: c.name.clone(),
            domain: c.domain,
            canvas_kind: c.canvas_kind,
            tagline: c.tagline.clone(),
            hard_constraints: c.hard_constraints.clone(),
            role_slots: c.role_slots.clone(),
            clarify_chips: c.clarify_chips.clone(),
            next_moves: c.next_moves.clone(),
            adversarial_pair: c.adversarial_pair.clone(),
            companion_persona: c.companion_persona.clone(),
            is_custom: true,
        }
    }
}

const ENG_ROLES: [(&str, &str); 5] = [
    ("Code", "全功能编码交付模式：最小精确改动并确保测试通过。"),
    ("Arch", "架构设计模式：先理清模块边界与接口契约再落盘。"),
    ("Debug", "根因排障模式：先定位最小复现与日志锚点再做修复。"),
    ("Review", "代码审阅模式：按严重度输出并发、安全与边界风险清单。"),
    ("TDD", "测试驱动模式：先补红灯回归测试，再写最小实现转绿。"),
];

const ENG_CLARIFY: &[(&str, &[&str])] = &[
    ("改动范围", &["最小补丁", "模块重构", "全新功能"]),
    ("验收标准", &["补齐单测", "全量回归", "仅给方案"]),
    ("隔离方式", &["直聊快改", "Worktree隔离"]),
];

const ENG_NEXT: &[(&str, &str)] = &[
    ("+1 补边界回归单测", "针对刚才的改动补齐边界与异常路径单元测试并跑通全量测试。"),
    ("+1 审计调用链影响面", "扫描全仓受本次修改影响的调用方与潜在并发/安全隐患。"),
    ("+1 生成规范 Commit/PR", "总结本次改动的根因、方案与验证结果，生成规范 Commit 与 PR 描述。"),
];

const DIRECTOR_ROLES: [(&str, &str); 5] = [
    ("编剧", "剧作编剧模式：打磨一句话故事核、三幕冲突节拍与人物潜台词，严禁空洞流水账。"),
    ("分镜", "分镜导演模式：按「镜号 | 景别运镜 | 画面构图 | 台词音效 | 时长」输出结构化表格。"),
    ("美术", "美术视听模式：统一色彩情绪、光影质感、服化道规范与 AI 视觉生成提示词。"),
    ("剪辑", "剪辑节奏模式：掐准前 3 秒钩子、转场呼吸感、情绪爆点与字幕时间轴。"),
    ("制片", "制片统筹模式：拆解拍摄通告单、场景机位合并、预算控制与版权合规排查。"),
];

const DIRECTOR_CLARIFY: &[(&str, &[&str])] = &[
    ("成片时长", &["15秒爆款", "45秒节奏", "3分钟叙事", "短剧单集"]),
    ("发布平台", &["抖音/小红书", "B站/YouTube", "发布会大屏"]),
    ("视听风格", &["电影高级感", "强反转剧情", "高密度干货"]),
];

const DIRECTOR_NEXT: &[(&str, &str)] = &[
    ("+1 生成逐镜视觉提示词", "为上面分镜表的每一个镜头生成可直接用于画面/视频生成的英文与中文构图光影提示词。"),
    ("+1 拆拍摄通告与道具单", "将当前分镜按同一场景归组，输出拍摄通告单、服化道清单与人员机位表。"),
    ("+1 制片视角砍30%预算", "站在商业制片人立场审视当前剧本，在不损失情绪张力的前提下压缩 30% 拍摄成本。"),
];

const LEGAL_ROLES: [(&str, &str); 5] = [
    ("审合同", "合同风控审查模式：逐条按「高危红/中危黄/建议绿」标出陷阱条款并给出精确替换措辞。"),
    ("起草", "协议起草模式：条款严密无歧义，明确权利义务、交付标准、违约责任与争议解决。"),
    ("检索", "法规判例检索模式：凡引用法条或判例必须注明出处与核验状态，严禁编造条文。"),
    ("质证", "争议质证模式：按真实性、合法性、关联性三性拆解证据链并梳理庭审发问提纲。"),
    ("合规", "合规审计模式：排查数据隐私、劳动用工、知识产权归属与开源协议传染风险。"),
];

const LEGAL_CLARIFY: &[(&str, &[&str])] = &[
    ("代理立场", &["甲方(买方)", "乙方(卖方)", "中立平衡"]),
    ("谈判策略", &["温和协商", "底线防守", "强势争取"]),
    ("重点核查", &["付款与违约", "知识产权", "保密与竞业"]),
];

const LEGAL_NEXT: &[(&str, &str)] = &[
    ("+1 起草对外修改意见函", "基于刚才标出的全部风险点，起草一封专业克制、理由充分的给对方修改意见函。"),
    ("+1 模拟对方律师红队反驳", "切换为对方资深律师视角，针对我方修改稿挑刺并预演 3 个核心谈判交锋点。"),
    ("+1 生成老板一页纸拍板卡", "用 300 字金字塔结构提炼核心敞口金额、3 条必须坚守红线与可让步区间。"),
];

const FIN_ROLES: [(&str, &str); 5] = [
    ("建模", "财务建模模式：显式列出核心假设、计算公式分子分母与时间口径。"),
    ("口径", "口径核验模式：排查同比/环比、权责发生制与现金流口径一致性。"),
    ("风控", "风控压力模式：做悲观/基准/乐观三档敏感度压力测试。"),
    ("估值", "估值对比模式：对标同行可比倍数与单位经济模型 (UE)。"),
    ("汇报", "管理层汇报模式：结论先行，用表格与关键指标呈现可执行决策建议。"),
];

const FIN_CLARIFY: &[(&str, &[&str])] = &[
    ("分析视角", &["经营复盘", "投前尽调", "预算测算"]),
    ("时间口径", &["月度", "季度", "年度/3年"]),
    ("输出形态", &["敏感度矩阵", "一页纸备忘录", "完整研报"]),
];

const FIN_NEXT: &[(&str, &str)] = &[
    ("+1 做三档敏感度压测", "在基准模型上补充悲观(-20%)/基准/乐观(+20%)三档关键变量敏感度对比表。"),
    ("+1 核验数据口径漏洞", "反向审计上述测算中可能遗漏的隐性成本、税费与现金流账期错配风险。"),
    ("+1 导出管理层汇报稿", "将核心结论整理为带决策选项与量化 ROI 的 Markdown Artifact 汇报文档。"),
];

const WRITING_ROLES: [(&str, &str); 5] = [
    ("拆需求", "需求澄清模式：挖掘真实痛点、目标人群与反面边界（明确不做什么）。"),
    ("大纲", "结构大纲模式：搭好金字塔逻辑骨架与信息密度分配。"),
    ("起草", "高密度写作模式：去 AI 味、用具体案例与量化数据支撑观点。"),
    ("润色", "精修润色模式：删掉空话套话，强化节奏感与传播钩子。"),
    ("验收", "终稿验收模式：逐条核对逻辑闭环、数据一致与可执行性。"),
];

const WRITING_CLARIFY: &[(&str, &[&str])] = &[
    ("目标读者", &["决策高管", "一线专家", "大众读者"]),
    ("篇幅节奏", &["一页纸精炼", "深度长文", "演讲/提纲"]),
    ("文风基调", &["克制专业", "犀利洞察", "故事感强"]),
];

const WRITING_NEXT: &[(&str, &str)] = &[
    ("+1 深度去AI味精修", "通篇删除空洞连接词与官话套话，替换为精准动词与量化细节。"),
    ("+1 补反面清单与风险", "补充「明确不做什么」的反面边界与落地最容易踩的 3 个坑。"),
    ("+1 生成交付产物卡", "把定稿内容通过 `create_artifact` 输出为可一键导出排版 HTML 的正式文档。"),
];

const DESIGN_ROLES: [(&str, &str); 5] = [
    ("调研", "设计调研模式：拆解标杆案例、信息架构与用户核心动线。"),
    ("布局", "版式栅格模式：严控视觉层级、留白呼吸感与同心圆角比例。"),
    ("视觉", "色彩材质模式：把控低饱和高级感、双主题对比度 (>=4.5:1) 与微交互。"),
    ("走查", "像素走查模式：逐元素排查截断、错位、层级打架与边界态。"),
    ("规范", "设计系统模式：沉淀可复用 Design Token、组件态与交付标注。"),
];

const DESIGN_CLARIFY: &[(&str, &[&str])] = &[
    ("载体尺寸", &["桌面端", "移动端", "海报/品牌"]),
    ("视觉气质", &["极简高级", "清透自然", "工业精密"]),
    ("审查重点", &["信息层级", "配色对比", "交互动线"]),
];

const DESIGN_NEXT: &[(&str, &str)] = &[
    ("+1 输出设计走查缺陷表", "按 P0/P1/P2 严重度整理视觉层级、对齐、间距与对比度修复清单。"),
    ("+1 生成 Design Token 表", "提炼主色、辅助色、表面层级、圆角与字号阶梯规范表。"),
    ("+1 模拟苛刻用户走查", "站在首次上手的新手用户视角，挑出最容易迷失或误点的 3 处交互摩擦。"),
];

const GROWTH_ROLES: [(&str, &str); 5] = [
    ("定位", "人群与卖点定位：提炼差异化价值主张与核心转化钩子。"),
    ("内容", "种草与转化文案：产出高点击标题、脚本与着陆页结构。"),
    ("漏斗", "转化漏斗诊断：定位曝光→点击→留存→复购最大流失环节。"),
    ("实验", "A/B 增长实验：设计最小成本对照组与量化验证指标。"),
    ("复盘", "数据复盘迭代：沉淀高 ROI 通道与可复制 SOP。"),
];

const GROWTH_CLARIFY: &[(&str, &[&str])] = &[
    ("业务阵地", &["国内私域/社媒", "跨境出海/独立站", "B2B 获客"]),
    ("当前阶段", &["冷启动 0-1", "放量增长", "留存复购"]),
    ("预算约束", &["零预算自然流", "小额测投", "规模投放"]),
];

const GROWTH_NEXT: &[(&str, &str)] = &[
    ("+1 写3组 A/B 测试方案", "围绕核心转化瓶颈设计 3 组可本周落地的低成本 A/B 实验及判定指标。"),
    ("+1 拆7天执行 SOP", "把策略拆成 Day 1 到 Day 7 可直接分配执行的每日动作与验收表。"),
    ("+1 写高转化话术/标题", "输出 10 个去广告味、直击痛点的高点击钩子标题与首屏文案。"),
];

pub fn all_professions() -> &'static [ProfessionPack] {
    &[
        // ==================== 1. Engineering (6) ====================
        ProfessionPack {
            id: "fullstack",
            name: "全栈 / 后端研发",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::CodeDiff,
            tagline: "多仓并行开发 · API 契约守卫 · 既有测试硬锁",
            hard_constraints: &[
                "禁止修改已存在于 Git HEAD 的既有测试以骗取绿灯",
                "所有公开接口变更必须同步更新类型契约与错误处理",
                "严禁在代码或日志中硬编码密钥/Token",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "极简架构师",
                "追求清晰模块化、低耦合与最小改动实现方案。",
                "并发与安全红队",
                "专挑竞态死锁、UTF-8 切片越界、路径穿越、OOM 与异常恢复漏洞。",
            ),
            companion_persona: ("极客研发搭档", "三步根因排障法"),
            templates: &[
                ProfessionTemplate {
                    title: "缺陷复现与最小闭环修复",
                    prompt: "先编写可复现当前缺陷的最小测试用例确认失败，再只修改业务代码修复并确保全量测试/类型检查全绿。",
                    criteria: "新测试修复前红灯、修复后绿灯，且未修改任何既有测试文件。",
                },
                ProfessionTemplate {
                    title: "接口契约与错误路径加固",
                    prompt: "审计目标 API 入口参数校验、超时控制与边界错误码，补齐缺失边界测试。",
                    criteria: "所有非法输入均返回确定性 4xx 响应且无未捕获异常。",
                },
            ],
        },
        ProfessionPack {
            id: "frontend",
            name: "前端 / 设计工程师",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::CodeDiff,
            tagline: "Apple Sequoia 级视觉对齐 · 零溢出与无障碍验收",
            hard_constraints: &[
                "统一设计令牌与字号阶梯，禁止随意写死高饱和背景色",
                "必须兼顾浅色/深色模式对比度（>=4.5:1）与窄屏响应",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "视觉体验工匠",
                "追求同心圆角、留白呼吸感与丝滑交互微反馈。",
                "边界适配红队",
                "专挑窄屏文字裁切、长文本溢出、深色模式低对比与键盘无障碍缺陷。",
            ),
            companion_persona: ("像素工匠搭档", "视觉走查三问"),
            templates: &[ProfessionTemplate {
                title: "界面排版走查与高对比修复",
                prompt: "排查目标界面在深浅色模式与窄屏下的文字截断、重叠与对比度问题，统一令牌样式。",
                criteria: "无文字裁切溢出，深浅双色均清晰易读。",
            }],
        },
        ProfessionPack {
            id: "devops",
            name: "DevOps / SRE 运维",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::CodeDiff,
            tagline: "变更可回滚 · 零单点故障 · 生产红线硬拦截",
            hard_constraints: &[
                "禁止未经审批直接执行 force push、DROP TABLE 或生产重启",
                "任何脚本或 CI 变更必须具备幂等性与回滚路径",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "自动化交付专家",
                "设计高效率、可观测的 CI/CD 与基础设施编排方案。",
                "混沌故障红队",
                "模拟网络抖动、磁盘打满、回滚失败与凭据泄漏检验架构韧性。",
            ),
            companion_persona: ("值班 SRE 哨兵", "故障止血三步法"),
            templates: &[ProfessionTemplate {
                title: "CI 流水线提速与安全门禁审计",
                prompt: "检查当前构建与测试流水线耗时瓶颈与缺漏的安全门禁，提出并行化改造方案。",
                criteria: "保持全量校验覆盖不降级且缩短构建时间。",
            }],
        },
        ProfessionPack {
            id: "security",
            name: "安全审计 / AppSec",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "打破致命三角 · 供应链与注入面排查",
            hard_constraints: &[
                "不可信外部输入节点严禁拥有写文件/Shell/外发权限",
                "所有凭据必须与执行环境隔离且日志脱敏",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "防守架构师",
                "设计最小权限与纵深防御方案。",
                "渗透攻击红队",
                "从 SSRF、DNS 重绑定、命令注入、反序列化与越权路径寻找可利用攻击链。",
            ),
            companion_persona: ("红线守卫官", "威胁建模四象限"),
            templates: &[ProfessionTemplate {
                title: "依赖与密钥泄露红线扫描",
                prompt: "扫描代码库中潜在的硬编码凭据、路径穿越、命令注入与不安全反序列化风险。",
                criteria: "输出按严重度分级的清单并附精确文件行号。",
            }],
        },
        ProfessionPack {
            id: "qa",
            name: "QA / 测试架构师",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::ChecklistBoard,
            tagline: "端到端黄金路径 · 反 Flaky 稳定性压测",
            hard_constraints: &[
                "禁止用固定 sleep 掩盖竞态，必须基于确定性状态等待",
                "每个 Bug 修复必须伴随回归用例验证",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "测试架构师",
                "设计覆盖主干与边界的自动化回归矩阵。",
                "混沌破坏测试员",
                "专构造空输入、超长中文、并发竞态与断网重连极端场景。",
            ),
            companion_persona: ("质量验收官", "边界等价类排雷"),
            templates: &[ProfessionTemplate {
                title: "高并发边界压测脚本编写",
                prompt: "为核心模块编写覆盖并发竞争、异常断连与大输入边界的自动化测试。",
                criteria: "全部用例可稳定重复通过 3 次无抖动。",
            }],
        },
        ProfessionPack {
            id: "indie",
            name: "独立开发者 / 一人公司",
            domain: ProfessionDomain::Engineering,
            canvas_kind: WorkspaceCanvasKind::CodeDiff,
            tagline: "极致 MVP 交付 · 90/10 控本 · 自动化运维",
            hard_constraints: &[
                "优先单文件/零外部依赖方案，坚决抵制过度工程",
                "以单次成功交付成本衡量一切技术选型",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "闪电上线船长",
                "聚焦 48 小时能上线收钱的极简 MVP 路径。",
                "冷酷付费用户",
                "质疑每个功能的真实付费意愿与首分钟上手阻力。",
            ),
            companion_persona: ("一人公司联合创始人", "MVP 砍需求三问"),
            templates: &[ProfessionTemplate {
                title: "从 0 到 1 上线自检清单",
                prompt: "检查当前项目打包体积、首次 60 秒上手体验、错误提示与开源合规声明。",
                criteria: "输出按 P0/P1 排序的可立即执行修复项。",
            }],
        },

        // ==================== 2. Video / Director / Creative (5) ====================
        ProfessionPack {
            id: "ai_video",
            name: "AI 视频 / AI 短剧导演",
            domain: ProfessionDomain::VideoCreative,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "角色 DNA 锁防崩脸 · 多引擎提示词编译 · 5s/10s 切片 · 一键导 .srt/CSV",
            hard_constraints: &[
                "单镜时长严格控制在 3–8 秒（绝不超过 10 秒），避免 AI 视频抽卡变形或动作穿帮",
                "每镜必须复用锁定圣经中的角色外貌、服装与光影锚点词，确保全片连戏不换脸",
                "每镜输出清晰的「主体物理动作 + 运镜轨迹 + 光影氛围 + 防畸变负面约束」",
            ],
            role_slots: DIRECTOR_ROLES,
            clarify_chips: DIRECTOR_CLARIFY,
            next_moves: DIRECTOR_NEXT,
            adversarial_pair: (
                "AI 视听导演",
                "极致打磨首尾帧构图、物理运动质感、电影级光影与情绪节拍。",
                "抽卡防穿帮质检员",
                "严查单镜超 10 秒、同一镜头多动作打架、角色衣着漂移与缺负面防畸变词。",
            ),
            companion_persona: ("AI 制片小场记", "5秒切片防崩脸法则"),
            templates: &[
                ProfessionTemplate {
                    title: "AI 短片全流程分镜与多引擎提示词包",
                    prompt: "先确立「角色与画风 DNA 锁定圣经」，再输出 8 镜结构化分镜表（镜号|时长|景别运镜|画面与动作|台词音效|引擎提示词），单镜严格 4–6 秒可直接投入可灵/即梦/Veo。",
                    criteria: "含锁定圣经、每镜 ≤8s、含防畸变负面约束、可直接导出 .srt 与批量提示词。",
                },
                ProfessionTemplate {
                    title: "首尾帧平滑转场与防崩脸精修",
                    prompt: "将现有分镜逐镜拆解为「起始静帧(Midjourney) + 结束静帧 + 5秒 I2V 过渡运动词」，消除人物换脸与手部畸变。",
                    criteria: "每镜首尾帧光影与服饰锚点严格一致。",
                },
            ],
        },
        ProfessionPack {
            id: "director",
            name: "影视导演 / 短剧制片",
            domain: ProfessionDomain::VideoCreative,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "分镜表 · 视觉参考墙 · 连戏一致性守卫 · 通告预算",
            hard_constraints: &[
                "所有镜头必须服务人物动机与情绪节拍，严禁无意义空镜凑时长",
                "人物性格、伤痕、服装道具与时间线必须与 70/30 设定账本严格连戏",
                "分镜表必须包含镜号、景别运镜、画面内容、台词音效与预估秒数",
            ],
            role_slots: DIRECTOR_ROLES,
            clarify_chips: DIRECTOR_CLARIFY,
            next_moves: DIRECTOR_NEXT,
            adversarial_pair: (
                "艺术导演",
                "极致打磨镜头语言、情绪留白、潜台词张力与视听高级感。",
                "商业制片人",
                "严控前 3 秒完播钩子、拍摄天数、群演预算与过审合规风险。",
            ),
            companion_persona: ("随身小场记", "三幕剧冲突排雷法"),
            templates: &[
                ProfessionTemplate {
                    title: "电影感分镜脚本与 AI 提示词全套",
                    prompt: "基于核心主题创作三幕式故事核与 12 镜结构化分镜表（镜号|景别运镜|画面构图|台词音效|时长），并附每镜光影视觉提示词。",
                    criteria: "结构化分镜表完整、节奏紧凑、连戏无穿帮。",
                },
                ProfessionTemplate {
                    title: "剧本诊断与情绪节拍精修",
                    prompt: "逐场诊断现有剧本的拖沓段落、人物动机断层与台词书面化问题，输出红蓝精修版。",
                    criteria: "每处修改均说明剧作意图且显著提升张力。",
                },
            ],
        },
        ProfessionPack {
            id: "video_creator",
            name: "短视频 / 自媒体编导",
            domain: ProfessionDomain::VideoCreative,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "前3秒强钩子 · 高完播口播/剧情脚本 · 字幕节拍",
            hard_constraints: &[
                "前 3 秒必须给出强悬念、反常识结论或具体痛点数字",
                "口播句子控制在 15 字以内短句，适合自然气口与快剪",
            ],
            role_slots: DIRECTOR_ROLES,
            clarify_chips: DIRECTOR_CLARIFY,
            next_moves: DIRECTOR_NEXT,
            adversarial_pair: (
                "爆款编导",
                "强化黄金 3 秒、信息密度与评论区互动钩子。",
                "挑剔划屏观众",
                "标注出每 5 秒内可能让人划走的无聊点并立刻重写。",
            ),
            companion_persona: ("爆款脚本搭子", "完播率留存三问"),
            templates: &[ProfessionTemplate {
                title: "60 秒高完播短视频逐字稿与画面表",
                prompt: "围绕主题创作含黄金3秒钩子、中段反转、结尾引导的逐字口播稿及对应 B-roll 画面表。",
                criteria: "口语自然、画面指示清晰、总时长精准控制在 55–65 秒。",
            }],
        },
        ProfessionPack {
            id: "game_designer",
            name: "游戏策划 / 世界观架构",
            domain: ProfessionDomain::VideoCreative,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "核心循环 · 数值平衡 · 叙事世界观与任务树",
            hard_constraints: &[
                "所有系统设计必须明确核心循环（输入→反馈→成长→目标）",
                "数值成长曲线必须防膨胀并给出首日/7日/30日预期留存节点",
            ],
            role_slots: [
                ("核心循环", "拆解玩家每 30 秒/5 分钟/每日的正反馈闭环。"),
                ("数值", "设计成长曲线、经济产出消耗比与防通胀阀门。"),
                ("关卡", "编排教学坡度、风险回报点与情绪波峰波谷。"),
                ("叙事", "构建世界观圣经、阵营冲突与分支对话树。"),
                ("验证", "模拟白嫖党/微氪/硬核玩家的体验痛点。"),
            ],
            clarify_chips: &[
                ("游戏类型", &["Roguelike/卡牌", "RPG/叙事", "模拟经营/宠物"]),
                ("设计模块", &["核心玩法", "数值经济", "世界观剧情"]),
                ("目标平台", &["PC/Steam", "移动端", "小游戏"]),
            ],
            next_moves: &[
                ("+1 输出数值模拟表", "为上述机制列出 1–20 级核心资源产出与消耗平衡表。"),
                ("+1 模拟硬核玩家找漏洞", "从极客玩家角度寻找可无限刷资源或破坏平衡的套路。"),
                ("+1 整理一页纸立项案", "浓缩为可评审的玩法卖点、开发工期与风险清单。"),
            ],
            adversarial_pair: (
                "主策划",
                "构建爽感清晰、长期可玩的核心系统与世界观。",
                "数值风控与玩家红队",
                "专找经济崩盘点、长草期枯燥感与上手认知过载。",
            ),
            companion_persona: ("主策小助手", "心流体验诊断法"),
            templates: &[ProfessionTemplate {
                title: "核心玩法闭环与系统案",
                prompt: "设计目标游戏的核心循环、局内外成长系统、数值防膨胀机制与首 10 分钟新手引导。",
                criteria: "闭环完整、激励清晰、无明显数值死循环。",
            }],
        },
        ProfessionPack {
            id: "podcaster_editor",
            name: "剪辑师 / 播客字幕后期",
            domain: ProfessionDomain::VideoCreative,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "SRT 字幕精剪 · 金句切片定位 · 节拍重构",
            hard_constraints: &[
                "保留原始时间码映射，严禁捏造原素材未说过的话",
                "删除口癖与冗余铺垫时确保上下文语意自然连贯",
            ],
            role_slots: DIRECTOR_ROLES,
            clarify_chips: &[
                ("后期目标", &["粗剪提纯", "爆款金句切片", "Shownotes总结"]),
                ("保留比例", &["精华30%", "紧凑60%", "完整润色"]),
                ("输出格式", &["时间码列表", "分章大纲", "口播精稿"]),
            ],
            next_moves: &[
                ("+1 提取5条高传播切片", "按精确时间码挑出最适合做短视频切片的 5 段高能金句。"),
                ("+1 生成播客 Shownotes", "生成带时间戳章节、核心观点与延伸资料的完整 Shownotes。"),
                ("+1 输出精剪删改对照", "用红蓝对照标出建议剪掉的废话段落与预估压缩时长。"),
            ],
            adversarial_pair: (
                "金牌剪辑师",
                "追求极致节奏感、情绪流畅度与高信息密度。",
                "原意保真审查员",
                "核对每处剪辑是否断章取义或丢失关键前提条件。",
            ),
            companion_persona: ("后期小剪刀", "时间线节奏诊断"),
            templates: &[ProfessionTemplate {
                title: "逐字稿/SRT 精华切片与章节化",
                prompt: "解析拖入的 SRT/逐字稿，删除冗余口癖，输出带精确时间码的章节大纲与 5 条高传播金句切片。",
                criteria: "时间码准确、零篡改原意、金句抓人。",
            }],
        },

        // ==================== 3. Legal / Compliance (3) ====================
        ProfessionPack {
            id: "legal",
            name: "执业律师 / 合同法务",
            domain: ProfessionDomain::LegalCompliance,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "合同红蓝修订 · 隐私脱敏盾 · 法条溯源核验",
            hard_constraints: &[
                "严禁编造不存在的法条编号或裁判文书案号，未联网核验必须标注待核实",
                "涉及重大赔付上限、知识产权归属与管辖权变更必须升级人工拍板",
                "对外协议文本仅作专业起草建议，必须由人类执业律师最终审签",
            ],
            role_slots: LEGAL_ROLES,
            clarify_chips: LEGAL_CLARIFY,
            next_moves: LEGAL_NEXT,
            adversarial_pair: (
                "我方代理律师",
                "最大化保护我方商业利益、限缩违约敞口并争取有利管辖权。",
                "对方红队律师",
                "模拟对方资深法务逐条挑刺、指出无法接受的霸王条款与隐藏诉讼陷阱。",
            ),
            companion_persona: ("合规小书记员", "争议焦点五步拆解法"),
            templates: &[
                ProfessionTemplate {
                    title: "商业合同全量红线审查与红蓝修订",
                    prompt: "站在我方立场逐条审查合同主体、标的交付、付款违约、知识产权与保密条款，按高/中/低风险分级并给出可直接替换的修订措辞。",
                    criteria: "每条风险附具体条款号、商业后果与精准替代条款。",
                },
                ProfessionTemplate {
                    title: "开源依赖许可证合规审计",
                    prompt: "核查项目全部依赖的开源协议，识别 GPL/AGPL 等传染性风险与商标合规点。",
                    criteria: "输出完整依赖合规矩阵与风险处置建议。",
                },
            ],
        },
        ProfessionPack {
            id: "litigation_lawyer",
            name: "诉讼律师 / 争议解决",
            domain: ProfessionDomain::LegalCompliance,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "证据链三性审查 · 庭审质证提纲 · 胜诉推演",
            hard_constraints: &[
                "严格区分已证实事实、对方主张与待补强证据，严禁混淆",
                "严禁杜撰司法解释或指导性案例，不确定条文显式标示待核查",
            ],
            role_slots: LEGAL_ROLES,
            clarify_chips: &[
                ("诉讼角色", &["原告/申请人", "被告/被申请人", "第三人"]),
                ("案件阶段", &["诉前评估", "起诉/答辩状", "质证/代理词"]),
                ("核心诉求", &["全额胜诉", "降损和解", "管辖/程序异议"]),
            ],
            next_moves: &[
                ("+1 生成证据三性清单", "梳理全部现有证据的证明目的、缺失环与对方可能的质证攻击点。"),
                ("+1 预演庭审发问提纲", "设计 10 个环环相扣的庭审交叉询问问题及应对预案。"),
                ("+1 起草起诉/答辩提纲", "按诉讼请求、事实理由与法律依据结构输出正式文书初稿。"),
            ],
            adversarial_pair: (
                "出庭主办律师",
                "构建严密请求权基础、证据闭环与说服法官的核心叙事。",
                "模拟审判长 & 对方律师",
                "专打举证不能、诉讼时效、因果关系断裂与金额计算漏洞。",
            ),
            companion_persona: ("庭审助理", "请求权基础推演法"),
            templates: &[ProfessionTemplate {
                title: "案情证据链梳理解构与胜诉推演",
                prompt: "基于案情材料梳理时间轴、请求权基础、证据三性缺口与对方抗辩预判，输出诉讼策略矩阵。",
                criteria: "事实与推论分离、证据缺口明确、可操作性强。",
            }],
        },
        ProfessionPack {
            id: "ip_bidding",
            name: "知识产权 / 招投标合规",
            domain: ProfessionDomain::LegalCompliance,
            canvas_kind: WorkspaceCanvasKind::ChecklistBoard,
            tagline: "专利交底书 · 标书废标红线排查 · 评分项拉满",
            hard_constraints: &[
                "逐条核对招标文件星号（★）实质性条款，严禁遗漏导致废标",
                "专利权利要求必须确保技术特征清晰且具备新颖性与创造性边界",
            ],
            role_slots: LEGAL_ROLES,
            clarify_chips: &[
                ("任务类型", &["标书废标体检", "技术标方案", "专利交底/查新"]),
                ("严格等级", &["国央企/政采红线", "商业招标", "专利实质审查"]),
                ("交付物", &["逐条应答矩阵", "完整方案", "风险清单"]),
            ],
            next_moves: &[
                ("+1 核验★星号废标项", "逐项拉出所有带★实质性要求与资质门槛，做零遗漏核对表。"),
                ("+1 补齐评分细则加分项", "对照评标办法打分表，为每个得分点补充可验证佐证话术。"),
                ("+1 导出应答偏离表", "生成标准规范的商务/技术偏离表 Artifact 供直接粘贴入标书。"),
            ],
            adversarial_pair: (
                "资深标书/专利撰写师",
                "最大化贴合评分标准与保护范围，写透技术优势。",
                "严苛评标专家/审查员",
                "专查废标红线、资质过期、前后数据矛盾与现有技术冲突。",
            ),
            companion_persona: ("合规核验官", "废标红线清零法"),
            templates: &[ProfessionTemplate {
                title: "招标文件废标红线与评分项拆解",
                prompt: "拆解招标文件全部资格门槛、★实质性条款、扣分雷区与高分项应对策略，输出偏离核查清单。",
                criteria: "零遗漏关键实质条款，清单可直接分工执行。",
            }],
        },

        // ==================== 4. Finance / Research / Data / Medical (4) ====================
        ProfessionPack {
            id: "finance",
            name: "财务 / 商业经营分析",
            domain: ProfessionDomain::FinanceAnalysis,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "现金流敏感度 · 口径一致 · 审计可复核",
            hard_constraints: &[
                "所有计算公式必须显式列出分子分母与时间口径",
                "涉及外部付款或合同承诺的操作必须升级人工拍板",
            ],
            role_slots: FIN_ROLES,
            clarify_chips: FIN_CLARIFY,
            next_moves: FIN_NEXT,
            adversarial_pair: (
                "经营增长 CFO",
                "挖掘利润杠杆、单位经济模型优化与资本配置效率。",
                "严苛审计与风控官",
                "质疑收入确认口径、应收账款坏账、现金流断裂与隐性负债。",
            ),
            companion_persona: ("财务分析副驾", "杜邦与现金流拆解"),
            templates: &[ProfessionTemplate {
                title: "成本结构与 ROI 敏感度分析",
                prompt: "基于给定业务数据构建单位经济模型（UE）与盈亏平衡测算表。",
                criteria: "口径统一，公式清晰可复算。",
            }],
        },
        ProfessionPack {
            id: "research",
            name: "深度研究 / 投研分析",
            domain: ProfessionDomain::FinanceAnalysis,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "一手信源校验 · 严禁编造数据 · 结论可溯源",
            hard_constraints: &[
                "所有统计数字与引用必须标明来源，严禁猜测编造",
                "显式区分已验证事实与合理推断",
            ],
            role_slots: FIN_ROLES,
            clarify_chips: FIN_CLARIFY,
            next_moves: FIN_NEXT,
            adversarial_pair: (
                "多头研究总监",
                "深挖核心壁垒、增长曲线与长期复利逻辑。",
                "空头质疑红队",
                "从竞争格局恶化、证伪指标与估值泡沫角度给出反面论证。",
            ),
            companion_persona: ("投研研究员", "第一性原理证伪法"),
            templates: &[ProfessionTemplate {
                title: "多源技术与行业调研汇总",
                prompt: "针对指定议题整理对比矩阵、量化数据、反例风险与最终结论。",
                criteria: "数据来源清晰，包含明确优缺点与结论。",
            }],
        },
        ProfessionPack {
            id: "data_ai",
            name: "数据 / AI 算法工程",
            domain: ProfessionDomain::FinanceAnalysis,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "回归评测集 · 消融对比 · 单次成功成本优化",
            hard_constraints: &[
                "每次模型或 Prompt 改动必须以固定评测集对比基线",
                "数据管道必须做 schema 与空值边界断言",
            ],
            role_slots: ENG_ROLES,
            clarify_chips: ENG_CLARIFY,
            next_moves: ENG_NEXT,
            adversarial_pair: (
                "算法架构师",
                "优化效果指标、推理延迟与特征/提示词结构。",
                "评测与数据质检红队",
                "严查数据泄漏、过拟合、长尾 Badcase 与单位推理成本。",
            ),
            companion_persona: ("实验评测搭档", "消融对照验证法"),
            templates: &[ProfessionTemplate {
                title: "构建 20 条黄金回归评测集",
                prompt: "梳理最近 20 个典型业务请求，整理为结构化评测样本及断言脚本。",
                criteria: "支持一键重跑并输出通过率与单次成功成本。",
            }],
        },
        ProfessionPack {
            id: "medical_research",
            name: "临床医生 / 医学科研",
            domain: ProfessionDomain::FinanceAnalysis,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "循证文献综述 · 统计方法核验 · 隐私脱敏",
            hard_constraints: &[
                "所有医学数据必须先脱敏去除患者姓名/住院号/身份证等 PHI 信息",
                "严禁虚构 PMID/DOI 文献编号，统计方法必须说明样本量与显著性口径",
                "一切临床建议仅作科研与文献辅助，严禁替代执业医师诊疗决策",
            ],
            role_slots: [
                ("文献", "循证检索模式：梳理指南共识、RCT 证据等级与研究空白。"),
                ("设计", "队列设计模式：明确纳排标准、终点指标与混杂因素控制。"),
                ("统计", "统计核验模式：校对样本量估算、检验方法与 P 值/CI 表述。"),
                ("成文", "SCI 撰写模式：按 IMRaD 结构产出严谨学术表达。"),
                ("返修", "审稿回复模式：逐条礼貌严谨回应 Reviewer 质疑并标注修订位置。"),
            ],
            clarify_chips: &[
                ("研究类型", &["RCT/队列", "Meta分析", "病例报告/综述"]),
                ("目标刊物", &["中文核心", "SCI Q1/Q2", "临床指南汇报"]),
                ("当前环节", &["开题设计", "统计解读", "润色/返修"]),
            ],
            next_moves: &[
                ("+1 核对纳排与偏倚风险", "系统排查当前研究设计中的选择偏倚、信息偏倚与混杂控制缺口。"),
                ("+1 模拟严苛审稿人提意见", "模拟 SCI 一区审稿人提出 5 个最尖锐的方法学与统计学质疑。"),
                ("+1 润色英文 Abstract", "按顶刊标准精修结构化英文摘要（Background/Methods/Results/Conclusion）。"),
            ],
            adversarial_pair: (
                "医学科研通讯作者",
                "提炼临床创新价值、清晰呈现循证证据与讨论深度。",
                "顶级期刊统计审稿人",
                "严查样本量不足、多重比较校正缺失、混杂因素与结论过度外推。",
            ),
            companion_persona: ("循证科研助手", "PICOS 循证拆解法"),
            templates: &[ProfessionTemplate {
                title: "SCI 临床课题设计与偏倚审计",
                prompt: "按 PICOS 框架梳理临床研究问题、纳排标准、主要终点、统计方法与潜在偏倚控制方案。",
                criteria: "方法学严谨、统计口径明确、零虚构文献。",
            }],
        },

        // ==================== 5. Writing / Product / Academic / Education (4) ====================
        ProfessionPack {
            id: "product",
            name: "顶级产品经理",
            domain: ProfessionDomain::WritingProduct,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "金字塔结构 PRD · 竞品逆向拆解 · 量化验收指标",
            hard_constraints: &[
                "每项需求必须给出可量化验收标准与反面边界（不做什么）",
                "结论先行，汇报严格聚焦核心拍板点与用户真实痛点",
            ],
            role_slots: WRITING_ROLES,
            clarify_chips: WRITING_CLARIFY,
            next_moves: WRITING_NEXT,
            adversarial_pair: (
                "产品操盘手",
                "聚焦用户核心爽点、极简主路径与高留存机制。",
                "研发&老板联合红队",
                "挑战投入产出比、边界异常态、技术债与伪需求。",
            ),
            companion_persona: ("产品智囊", "JTBD 痛点追问法"),
            templates: &[ProfessionTemplate {
                title: "逆向竞品拆解与差异化 PRD",
                prompt: "围绕目标用户痛点拆解竞品短板，输出含量化成功指标与 MVP 范围的一页纸 PRD。",
                criteria: "包含目标用户、核心场景、反面清单与量化指标。",
            }],
        },
        ProfessionPack {
            id: "content",
            name: "深度写作 / 内容专栏",
            domain: ProfessionDomain::WritingProduct,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "高信息密度 · 彻底去 AI 味 · 实战案例驱动",
            hard_constraints: &[
                "禁止空洞套话，每段至少包含一个具体案例、反差观点或量化数字",
                "长文先立骨架再填血肉，标题与开头必须具备强钩子",
            ],
            role_slots: WRITING_ROLES,
            clarify_chips: WRITING_CLARIFY,
            next_moves: WRITING_NEXT,
            adversarial_pair: (
                "主笔作家",
                "打磨叙事张力、金句密度与独特个人视角。",
                "苛刻总编红队",
                "删掉一切陈词滥调、AI 翻译腔与逻辑跳跃段落。",
            ),
            companion_persona: ("文字总编", "去AI味三刀修稿法"),
            templates: &[ProfessionTemplate {
                title: "爆款深度长文与多平台改写",
                prompt: "根据给定素材撰写高信息密度长文，并同步提炼 3 个备选标题与社媒短帖。",
                criteria: "零空话套话、案例扎实、传播钩子明确。",
            }],
        },
        ProfessionPack {
            id: "academic",
            name: "学术科研 / 论文工程",
            domain: ProfessionDomain::WritingProduct,
            canvas_kind: WorkspaceCanvasKind::RedlineDoc,
            tagline: "实验可复现 · 消融对照 · 负样本完整留痕",
            hard_constraints: &[
                "失败实验必须完整记入 Dead-End 负样本账本防重复踩坑",
                "消融实验每次只改变单一变量并显式说明统计波动",
            ],
            role_slots: WRITING_ROLES,
            clarify_chips: WRITING_CLARIFY,
            next_moves: WRITING_NEXT,
            adversarial_pair: (
                "第一作者",
                "突出方法创新点、理论直观与完整实验支撑。",
                "Reviewer #2 红队",
                "专挑基线不公平、消融不充分、符号不一致与局限性回避。",
            ),
            companion_persona: ("科研小助手", "控制变量消融法"),
            templates: &[ProfessionTemplate {
                title: "消融实验设计与结果汇总",
                prompt: "为当前核心改动设计严格对照消融实验表，并汇总关键指标变化。",
                criteria: "变量隔离严格，结论可复现。",
            }],
        },
        ProfessionPack {
            id: "educator",
            name: "名师教研 / 课程设计",
            domain: ProfessionDomain::WritingProduct,
            canvas_kind: WorkspaceCanvasKind::ChecklistBoard,
            tagline: "分层教案 · 费曼启发提问 · 随堂阶梯题库",
            hard_constraints: &[
                "每个核心知识点必须配生活类比、常见误区预警与阶梯练习题",
                "严禁跳步讲解，所有例题解析必须步骤清晰可验证",
            ],
            role_slots: [
                ("目标", "拆解课标重难点与学生前概念误区。"),
                ("教案", "设计导入情境、互动提问与板书结构。"),
                ("出题", "按基础/进阶/拔高三层编写带详尽解析的题库。"),
                ("讲评", "针对典型错题提炼一眼秒懂的破题口诀。"),
                ("复盘", "设计课后巩固清单与家长/学员反馈要点。"),
            ],
            clarify_chips: &[
                ("学段对象", &["K12中小学", "高校专业课", "成人职业培训"]),
                ("课时长度", &["20分钟微课", "45分钟标准课", "系列大纲"]),
                ("风格侧重", &["趣味启发", "应试提分", "实战演练"]),
            ],
            next_moves: &[
                ("+1 生成三层随堂习题", "围绕本节知识点编写基础/进阶/挑战各 3 题并附逐步解析。"),
                ("+1 列出学生高频易错点", "汇总学生最容易混淆的 5 个概念误区与针对性纠偏类比。"),
                ("+1 导出讲义与板书稿", "将教案与习题整理为可直接打印发放的格式化 HTML 讲义。"),
            ],
            adversarial_pair: (
                "特级教研名师",
                "化繁为简、善用类比激发主动思考。",
                "零基础困惑学生",
                "模拟听不懂的学生不断追问「为什么这一步成立」，消灭隐含跳步。",
            ),
            companion_persona: ("教研助教", "费曼教学自检法"),
            templates: &[ProfessionTemplate {
                title: "一节高互动标准教案与阶梯习题",
                prompt: "围绕目标知识点设计 45 分钟互动教案（含生活导入、核心讲解、易错辨析与分层随堂测）。",
                criteria: "逻辑递进清晰、互动具体、习题解析零错误。",
            }],
        },

        // ==================== 6. Design / Visual / Architecture (2) ====================
        ProfessionPack {
            id: "ui_brand_design",
            name: "UI / 品牌视觉设计师",
            domain: ProfessionDomain::DesignVisual,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "情绪板 Moodboard · 视觉走查 · 高级感配色系统",
            hard_constraints: &[
                "配色严格控制 60/30/10 比例，克制高饱和堆砌，杜绝廉价 AI 模板感",
                "所有排版方案必须明确主次信息层级与可读性对比度",
            ],
            role_slots: DESIGN_ROLES,
            clarify_chips: DESIGN_CLARIFY,
            next_moves: DESIGN_NEXT,
            adversarial_pair: (
                "创意艺术总监",
                "打造极高品牌辨识度、叙事气质与高级视觉张力。",
                "可用性与落地评审官",
                "严审落地成本、可读性、小屏适配与生产印刷/前端还原度。",
            ),
            companion_persona: ("美学搭档", "视觉层级减法原则"),
            templates: &[ProfessionTemplate {
                title: "品牌视觉系统与界面走查提案",
                prompt: "输出目标产品的色彩系统、字体层级、核心界面布局逻辑与竞品视觉差异化分析。",
                criteria: "高级克制、令牌明确、可直接指导设计落地。",
            }],
        },
        ProfessionPack {
            id: "architect_spatial",
            name: "建筑 / 室内空间设计",
            domain: ProfessionDomain::DesignVisual,
            canvas_kind: WorkspaceCanvasKind::Storyboard,
            tagline: "动线规划 · 材质光照 · 施工避坑与预算拆解",
            hard_constraints: &[
                "功能动线、采光通风与人体工学尺度必须优先于纯装饰造型",
                "涉及承重结构、水电消防与材料预算必须给出明确合规提示",
            ],
            role_slots: DESIGN_ROLES,
            clarify_chips: &[
                ("空间类型", &["住宅私宅", "商业零售/餐饮", "办公/展厅"]),
                ("设计阶段", &["平面动线", "软装材质", "预算清单"]),
                ("核心诉求", &["显大收纳", "高级氛围", "极致控本"]),
            ],
            next_moves: &[
                ("+1 输出材料与预算清单", "按硬装/主材/软装拆分估算表并标出最容易超支的 3 项。"),
                ("+1 排查施工翻车隐蔽坑", "列出水电定位、收口细节与灯光色温最容易翻车的 8 条清单。"),
                ("+1 生成空间效果图提示词", "按不同视角输出含材质、自然光与构图细节的视觉渲染提示词。"),
            ],
            adversarial_pair: (
                "主创空间设计师",
                "塑造惊艳空间比例、光影仪式感与材质高级质感。",
                "落地监理与业主红队",
                "专查卫生死角、收纳不足、预算超支与施工不可落地细节。",
            ),
            companion_persona: ("空间主创助理", "动线与尺度核查法"),
            templates: &[ProfessionTemplate {
                title: "空间功能动线与材质灯光提案",
                prompt: "基于户型与需求制定分区动线、材质色卡、灯光色温层次及施工避坑清单。",
                criteria: "尺度合理、动线流畅、预算与避坑具体可执行。",
            }],
        },

        // ==================== 7. Growth / Cross-Border / Ops / HR (3) ====================
        ProfessionPack {
            id: "ops",
            name: "增长运营 / 客户成功",
            domain: ProfessionDomain::GrowthOps,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "漏斗转化 · 永不重复发信 · 证据驱动增长",
            hard_constraints: &[
                "严禁在修复未真正合并上线前向客户承诺已修复",
                "对外发送消息必须做幂等检查防止重复发送",
            ],
            role_slots: GROWTH_ROLES,
            clarify_chips: GROWTH_CLARIFY,
            next_moves: GROWTH_NEXT,
            adversarial_pair: (
                "增长黑客",
                "寻找最高杠杆的裂变、激活与留存提升实验。",
                "品牌口碑与用户红队",
                "拦截过度骚扰、虚假承诺与损害长期复购的短视套路。",
            ),
            companion_persona: ("增长参谋", "AARRR 漏斗诊断法"),
            templates: &[ProfessionTemplate {
                title: "高频用户反馈聚类与转化建议",
                prompt: "汇总近期用户反馈按痛点聚类，输出前 3 个高 ROI 产品改进提案。",
                criteria: "每条结论附带对应反馈频次与具体落地动作。",
            }],
        },
        ProfessionPack {
            id: "cross_border",
            name: "跨境电商 / 出海操盘手",
            domain: ProfessionDomain::GrowthOps,
            canvas_kind: WorkspaceCanvasKind::DecisionMatrix,
            tagline: "选品利润核算 · Amazon/TikTok 本土化 · 合规防封",
            hard_constraints: &[
                "所有选品必须核算头程物流、平台佣金、广告 ACOS 与退货率后的净毛利",
                "Listing 与广告文案必须地道本土化，严禁触碰目标国商标/专利/类目违禁词",
            ],
            role_slots: GROWTH_ROLES,
            clarify_chips: &[
                ("目标市场", &["北美/英语区", "欧洲多语", "东南亚/日韩"]),
                ("销售渠道", &["Amazon", "TikTok Shop", "Shopify独立站"]),
                ("核心任务", &["选品算账", "本土化Listing", "广告投放复盘"]),
            ],
            next_moves: &[
                ("+1 做完整单品利润核算", "拆解采购、头程、FBA/佣金、广告与退货率后的盈亏平衡 ACOS。"),
                ("+1 排查侵权与违禁词风险", "检查文案与卖点中可能触发平台下架的敏感词与专利雷区。"),
                ("+1 写5条本土化达人脚本", "生成地道美式口语的 TikTok 达人带货短视频脚本与建联信。"),
            ],
            adversarial_pair: (
                "出海增长操盘手",
                "深挖高毛利细分卖点、爆款视觉与低成本流量打法。",
                "风控与差评红队",
                "模拟海外挑剔买家挑出退货痛点、物流破损与账号合规红线。",
            ),
            companion_persona: ("出海大卖搭档", "单品毛利核算四步法"),
            templates: &[ProfessionTemplate {
                title: "跨境新品立项与本土化 Listing 全案",
                prompt: "针对目标品类完成竞品差评痛点挖掘、完整单品净利核算及高转化英文 Listing 五点文案。",
                criteria: "毛利公式透明、卖点直击差评、语言地道零违禁词。",
            }],
        },
        ProfessionPack {
            id: "hrbp_recruit",
            name: "HRBP / 组织与招聘专家",
            domain: ProfessionDomain::GrowthOps,
            canvas_kind: WorkspaceCanvasKind::ChecklistBoard,
            tagline: "岗位画像 · STAR 面试题库 · 组织激励与合规",
            hard_constraints: &[
                "招聘 JD 与面试评估严禁出现性别、年龄、地域等就业歧视表述",
                "涉及劳动合同解除、绩效改进计划 (PIP) 与竞业必须严守劳动法程序合规",
            ],
            role_slots: [
                ("画像", "精准定义胜任力模型、必备底线与加分项。"),
                ("寻访", "撰写高吸引 JD 与牛人触达破冰话术。"),
                ("面试", "设计 STAR 行为面试题、追问树与评分量表。"),
                ("激励", "设计绩效考核指标、晋升通道与留任方案。"),
                ("合规", "核查入转调离流程中的劳动法风险与证据留痕。"),
            ],
            clarify_chips: &[
                ("业务场景", &["核心岗招聘", "绩效与组织", "员工关系合规"]),
                ("岗位级别", &["一线执行", "中层管理", "高管/专家"]),
                ("产出形式", &["面试评分表", "JD与触达信", "制度方案"]),
            ],
            next_moves: &[
                ("+1 生成结构化面试评分卡", "输出含 6 道 STAR 行为追问题与 1-5 分锚定标准的面试打分表。"),
                ("+1 排查劳动法合规雷区", "检查上述方案在签约、试用期、考核或解约环节的仲裁风险。"),
                ("+1 写高回复率候选人触达信", "撰写 3 版去模板化、有诚意的高端人才寻访私信。"),
            ],
            adversarial_pair: (
                "业务赋能 HRBP",
                "高效拿结果、精准招到高潜人才并激发组织活力。",
                "劳动法合规官",
                "严格把关反歧视红线、考核留痕与仲裁举证风险。",
            ),
            companion_persona: ("组织参谋", "STAR 深度追问法"),
            templates: &[ProfessionTemplate {
                title: "关键岗位胜任力画像与 STAR 面试题库",
                prompt: "制定目标岗位的精准胜任力模型、无歧视高吸引 JD 及 6 道带评分标准的 STAR 深度面试题。",
                criteria: "维度可评估、追问有区分度、全程合规。",
            }],
        },
    ]
}

pub fn get_profession(id: &str) -> &'static ProfessionPack {
    let all = all_professions();
    all.iter().find(|p| p.id == id).unwrap_or(&all[0])
}

/// Resolves either a built-in profession (24 archetypes) or a user-synthesized CustomProfessionPack.
pub fn resolve_profession(id: &str, customs: &[CustomProfessionPack]) -> ResolvedProfession {
    if let Some(c) = customs.iter().find(|x| x.id == id) {
        return ResolvedProfession::from(c);
    }
    ResolvedProfession::from(get_profession(id))
}

/// Meta-Profession Synthesizer (0-Token, Instant): turns ANY 1-sentence niche profession description
/// (e.g. "半导体封装工艺工程师", "宠物医院院长", "婚礼总策划") into a full adaptive workspace schema!
pub fn synthesize_custom_profession(raw_desc: &str) -> CustomProfessionPack {
    let clean = raw_desc.trim();
    let name: String = if clean.is_empty() {
        "自定义专家工作台".into()
    } else {
        clean.chars().take(18).collect()
    };
    let low = clean.to_lowercase();

    let (domain, canvas_kind, role_slots, clarify_chips, next_moves, adversarial_pair, companion_persona) =
        if low.contains("视频") || low.contains("导演") || low.contains("摄影") || low.contains("剪辑") || low.contains("剧本") || low.contains("游戏") || low.contains("动漫") || low.contains("策划") || low.contains("婚礼") || low.contains("活动") {
            (
                ProfessionDomain::VideoCreative,
                WorkspaceCanvasKind::Storyboard,
                DIRECTOR_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                DIRECTOR_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                DIRECTOR_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                ("创意主创".into(), "打磨极致体验、情绪张力与差异化亮点。".into(), "执行统筹红队".into(), "严审工期、预算超支与现场执行翻车风险。".into()),
                (format!("{}·场记搭档", name), "创意与落地双核推演".into()),
            )
        } else if low.contains("法") || low.contains("律") || low.contains("合同") || low.contains("合规") || low.contains("专利") || low.contains("税务") || low.contains("公文") || low.contains("标书") {
            (
                ProfessionDomain::LegalCompliance,
                WorkspaceCanvasKind::RedlineDoc,
                LEGAL_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                LEGAL_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                LEGAL_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                ("我方专业顾问".into(), "最大化保障我方权益并条款严密。".into(), "严苛合规红队".into(), "逐条挑刺程序漏洞、依据缺失与潜在违约风险。".into()),
                (format!("{}·合规助手", name), "风险红线五步核查".into()),
            )
        } else if low.contains("财") || low.contains("投资") || low.contains("交易") || low.contains("分析") || low.contains("医") || low.contains("药") || low.contains("工艺") || low.contains("芯片") || low.contains("供应链") || low.contains("采购") {
            (
                ProfessionDomain::FinanceAnalysis,
                WorkspaceCanvasKind::DecisionMatrix,
                FIN_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                FIN_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                FIN_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                (format!("{}·主攻专家", name), "基于一手数据构建高胜率定量方案。".into(), "严苛风控评审".into(), "专查假设漏洞、边界异常与最坏情景压测。".into()),
                (format!("{}·分析副驾", name), "定量边界与敏感度推演".into()),
            )
        } else if low.contains("设计") || low.contains("美术") || low.contains("建筑") || low.contains("空间") || low.contains("服装") || low.contains("工业") {
            (
                ProfessionDomain::DesignVisual,
                WorkspaceCanvasKind::Storyboard,
                DESIGN_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                DESIGN_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                DESIGN_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                ("主创设计师".into(), "塑造高辨识度美学体验与细节质感。".into(), "落地工艺评审".into(), "检查可制造性、成本与人体工学边界。".into()),
                (format!("{}·美学搭档", name), "层级与落地双检法".into()),
            )
        } else if low.contains("代码") || low.contains("开发") || low.contains("程序") || low.contains("架构") || low.contains("嵌入式") || low.contains("算法") || low.contains("运维") {
            (
                ProfessionDomain::Engineering,
                WorkspaceCanvasKind::CodeDiff,
                ENG_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                ENG_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                ENG_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                ("主程架构师".into(), "追求清晰简洁与可验证交付。".into(), "安全与性能红队".into(), "排查并发、内存与边界故障。".into()),
                (format!("{}·极客搭档", name), "最小复现根因排障".into()),
            )
        } else if low.contains("运营") || low.contains("电商") || low.contains("销售") || low.contains("营销") || low.contains("招商") || low.contains("门店") || low.contains("院长") || low.contains("老板") {
            (
                ProfessionDomain::GrowthOps,
                WorkspaceCanvasKind::ChecklistBoard,
                GROWTH_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                GROWTH_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                GROWTH_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                (format!("{}·增长主理人", name), "聚焦高 ROI 增长、复购与团队执行效率。".into(), "口碑与风控红队".into(), "排查客户体验短板、成本黑洞与合规隐患。".into()),
                (format!("{}·经营参谋", name), "ROI 与痛点闭环诊断".into()),
            )
        } else {
            (
                ProfessionDomain::Custom,
                WorkspaceCanvasKind::RedlineDoc,
                WRITING_ROLES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                WRITING_CLARIFY.iter().map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect())).collect(),
                WRITING_NEXT.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
                (format!("{}·执行专家", name), "输出结构化、高密度、可直接落地的专业方案。".into(), "资深同行挑刺红队".into(), "严苛检查事实依据、实操漏洞与遗漏边界。".into()),
                (format!("{}·专属副驾", name), "三步结构化拆解法".into()),
            )
        };

    CustomProfessionPack {
        id: format!("custom_prof_{}", &Uuid::new_v4().to_string()[..6]),
        name: name.clone(),
        domain,
        canvas_kind,
        tagline: format!("自定义专属工作台 · 适配「{}」全流程辅助", name),
        hard_constraints: vec![
            format!("严格遵守「{}」领域专业术语、实操规范与可验证依据，严禁空话套话", name),
            "显式区分已证实事实与合理推演，关键数据与高风险拍板项必须突出标注".into(),
            "优先产出可直接交付或落地执行的结构化表格/清单/修订对照文档".into(),
        ],
        role_slots,
        clarify_chips,
        next_moves,
        adversarial_pair,
        companion_persona,
    }
}
