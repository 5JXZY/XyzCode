//! XyzCode Pro Vocabulary & Reference Co-Pilot («行家积木与参考辞典», 100% Pure Rust).
//!
//! Bridges the "Professional Vocabulary & Reference Gap" across ALL professions:
//! - Unified 4-Slot Kit (Structure Skeleton · Pro Components · Benchmark Style · Guardrail Boundaries)
//! - Morphs automatically by active profession (Frontend/UI, Backend/Arch, Video/Director, Legal,
//!   Product/Writing, Finance/Data, Growth/Ops, and Custom professions)
//! - Includes procedural vector wireframe glyph metadata so beginners SEE what every term looks like
//! - 0-Token Vernacular-to-Pro Translator (`detect_vernacular_upgrade`): upgrades vague everyday phrasing
//!   into crisp, expert-grade specifications in <0.2ms with 1-click Undo & Context Bank persistence.

use crate::professions::ProfessionDomain;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VocabSlot {
    /// Slot 0: Page / document / architecture / narrative skeleton
    Structure,
    /// Slot 1: Concrete industry components / clauses / camera moves / patterns
    Component,
    /// Slot 2: Benchmark aesthetic / iconic reference systems
    Reference,
    /// Slot 3: Non-negotiable pro edge-cases & acceptance boundaries
    Boundary,
}

impl VocabSlot {
    pub const ALL: [VocabSlot; 4] = [
        Self::Structure,
        Self::Component,
        Self::Reference,
        Self::Boundary,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Structure => 0,
            Self::Component => 1,
            Self::Reference => 2,
            Self::Boundary => 3,
        }
    }
}

/// Pure-Rust procedural miniature wireframe icon rendered at 28×20px in the UI popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireframeGlyph {
    Bento,
    Split,
    Dashboard,
    Hero,
    CommandK,
    Segmented,
    Drawer,
    Skeleton,
    FilterBar,
    Toast,
    ThemeDark,
    ThemeAiry,
    ThemeTrust,
    ThemeCraft,
    Shield,
    Layers,
    Timeline,
    Camera,
    Document,
    Matrix,
    Funnel,
    Check,
}

#[derive(Debug, Clone)]
pub struct VocabItem {
    pub id: &'static str,
    pub slot: VocabSlot,
    pub label: &'static str,
    pub plain_zh: &'static str,
    pub reference_ex: &'static str,
    pub spec_phrase: &'static str,
    pub glyph: WireframeGlyph,
}

#[derive(Debug, Clone, Copy)]
pub struct TargetDialect {
    pub id: &'static str,
    pub label: &'static str,
    pub directive: &'static str,
}

#[derive(Debug, Clone)]
pub struct DomainVocabKit {
    pub kit_id: &'static str,
    pub button_label: &'static str,
    pub title: &'static str,
    pub slot_labels: [&'static str; 4],
    pub targets: &'static [TargetDialect],
    pub items: &'static [VocabItem],
}

impl DomainVocabKit {
    pub fn items_in_slot(&self, slot: VocabSlot) -> Vec<&'static VocabItem> {
        self.items.iter().filter(|it| it.slot == slot).collect()
    }

    pub fn find_item(&self, id: &str) -> Option<&'static VocabItem> {
        self.items.iter().find(|it| it.id == id)
    }

    pub fn find_target(&self, id: &str) -> Option<&'static TargetDialect> {
        self.targets.iter().find(|t| t.id == id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VernacularUpgradeSuggestion {
    pub detected_phrase: String,
    pub hint_zh: String,
    pub upgraded_prompt: String,
    pub recommended_ids: Vec<&'static str>,
}

const fn item(
    id: &'static str,
    slot: VocabSlot,
    label: &'static str,
    plain_zh: &'static str,
    reference_ex: &'static str,
    spec_phrase: &'static str,
    glyph: WireframeGlyph,
) -> VocabItem {
    VocabItem { id, slot, label, plain_zh, reference_ex, spec_phrase, glyph }
}

// ============================================================================
// 1. Frontend & UI/UX Design Kit (Visual Components, Layouts & Design Systems)
// ============================================================================

const FRONTEND_ITEMS: &[VocabItem] = &[
    // Slot 0: Layout Skeletons
    item("fe_bento", VocabSlot::Structure, "Bento 便当盒网格", "一大配多小圆角卡片，主次一眼分明", "Apple 发布会官网 / Linear 特性页", "采用 Bento Grid 便当盒卡片布局（主卡占 2 列突出核心指标，次卡等高对齐，统一 12px 圆角与 16px 栅格间距）", WireframeGlyph::Bento),
    item("fe_split", VocabSlot::Structure, "Split View 左右分屏", "左列表或编辑区 + 右实时预览/详情", "Linear / VS Code / Notion 双栏", "采用 Master-Detail 左右分屏布局（左栏可折叠导航/列表，右栏详情与操作区独立滚动）", WireframeGlyph::Split),
    item("fe_dash", VocabSlot::Structure, "SaaS 控制台", "左侧导航 + 顶栏 + 4 格 KPI + 主表格", "Stripe / Vercel Dashboard", "采用标准 SaaS Dashboard 布局（固定侧边导航 + 顶部面包屑与主操作 + 4 列 KPI 概览卡 + 居中最大列宽数据区）", WireframeGlyph::Dashboard),
    item("fe_hero", VocabSlot::Structure, "Landing Hero 首屏", "大标题 + 副标题 + 双按钮 + 产品实景图", "Raycast / Stripe 官网首页", "采用高转化 Landing Hero 构图（克制顶栏 + 大字号核心主张 + 主次双 CTA + 居中产品高保真预览 + 信任背书条）", WireframeGlyph::Hero),
    // Slot 1: Standard UI Components
    item("fe_cmdk", VocabSlot::Component, "Command Palette ⌘K", "居中搜索命令弹窗，键盘上下直达功能", "Raycast / Linear / Vercel ⌘K", "内嵌 Command Palette (⌘K) 居中命令面板，支持模糊搜索、键盘 ↑↓ 回车与 Esc 关闭", WireframeGlyph::CommandK),
    item("fe_seg", VocabSlot::Component, "Segmented Control", "像苹果设置顶部的胶囊式多选一开关", "macOS / iOS 设置、Linear 视图切换", "使用 Segmented Control 胶囊分段器切换互斥视图（选中态浅底高对比 + 平滑切换）", WireframeGlyph::Segmented),
    item("fe_drawer", VocabSlot::Component, "Slide-over Drawer", "从右侧滑出的详情面板，不打断主列表", "GitHub / Stripe 订单详情抽屉", "使用右侧滑出 Slide-over Drawer 承载编辑与详情，保留底层列表上下文并支持 Esc/点遮罩关闭", WireframeGlyph::Drawer),
    item("fe_skel", VocabSlot::Component, "Skeleton 骨架屏", "加载时的扫光灰色占位条，不闪白屏", "Notion / Facebook / Linear 加载态", "为异步列表与卡片配备 Shimmer 扫光 Skeleton 骨架屏，避免布局抖动与白屏闪烁", WireframeGlyph::Skeleton),
    item("fe_filter", VocabSlot::Component, "Filter Pill Bar", "搜索框 + 一排横向可点筛选胶囊标签", "Airbnb / Linear / 电商筛选条", "顶部提供单行 Filter Pill Bar（实时搜索框 + 分类筛选胶囊 + 已选计数与一键重置）", WireframeGlyph::FilterBar),
    item("fe_toast", VocabSlot::Component, "Countdown Toast", "右上角轻提示条，带自动消失进度条", "Vercel / Sonner / Apple 通知", "操作反馈使用右上角非阻塞 Toast（按成功/警告/报错着色，附自动消失进度条，绝不遮挡底部输入栏）", WireframeGlyph::Toast),
    // Slot 2: Benchmark Aesthetic References
    item("fe_ref_linear", VocabSlot::Reference, "Linear 极简暗色", "冷黑底 + 1px 极细微光边框 + 克制紫/青点缀", "Linear.app / Raycast", "视觉风格参考 Linear：低饱和深灰层次、1px 精细描边、极克制单主色点缀、高信息密度但留白呼吸感强", WireframeGlyph::ThemeDark),
    item("fe_ref_apple", VocabSlot::Reference, "Apple HIG 呼吸感", "瓷白留白 + 同心圆角 + 柔和弥散阴影", "macOS Sequoia / Apple Store", "视觉风格参考 Apple HIG：通透瓷白画布、清晰字号阶梯、大面积留白呼吸感、细腻微动效与柔和阴影", WireframeGlyph::ThemeAiry),
    item("fe_ref_stripe", VocabSlot::Reference, "Stripe 信任质感", "清爽表格排版 + 等宽数字对齐 + 稳重蓝青", "Stripe Dashboard / Docs", "视觉风格参考 Stripe：极高可读性排版、等宽表格数字（tabular-nums）、清晰的错误提示与金融级信任感", WireframeGlyph::ThemeTrust),
    item("fe_ref_warm", VocabSlot::Reference, "温暖手作/绘本感", "奶白暖底 + 暖棕细墨线 + 低饱和莫兰迪色", "Notion / 治愈系独立应用", "视觉风格参考温暖人文手作感：低饱和暖色纸感底色、拒绝刺眼荧光渐变与 AI 模板味，交互温和亲切", WireframeGlyph::ThemeCraft),
    // Slot 3: Pro Edge-Case Boundaries
    item("fe_b_states", VocabSlot::Boundary, "三态完备 (空/载/错)", "没数据、加载中、报错都有优雅画面", "生产级前端必查项", "完整实现 Loading 骨架态、Empty 引导空态（含 CTA）与 Error 可重试错误态", WireframeGlyph::Check),
    item("fe_b_theme", VocabSlot::Boundary, "深浅双色自适应", "一套语义配色变量同时兼容浅色与深色", "现代桌面/Web 标准", "严格使用语义设计 Token 同时适配 Light/Dark 双主题，文字对比度 >= 4.5:1", WireframeGlyph::ThemeDark),
    item("fe_b_resp", VocabSlot::Boundary, "窄屏响应式防溢出", "窗口缩窄时不重叠、不裁切、自动换行", "移动端与分屏适配", "支持窄屏与分屏响应式自适应，长标题自动省略号截断，绝不出现横向溢出或按钮重叠", WireframeGlyph::Split),
    item("fe_b_a11y", VocabSlot::Boundary, "键盘焦点与微反馈", "悬浮手型、聚焦光环、Tab/Esc 顺手", "顶级交互细节", "所有可点击控件配备 Hover/Active 微动效、清晰 Focus 焦点环及 Enter/Esc 快捷键支持", WireframeGlyph::Shield),
];

// ============================================================================
// 2. Backend / Systems Architecture Kit
// ============================================================================

const BACKEND_ITEMS: &[VocabItem] = &[
    item("be_clean", VocabSlot::Structure, "分层边界架构", "API 接入 / 领域逻辑 / 存储彻底解耦", "Clean / Hexagonal Architecture", "按 Transport(接入) → Domain(核心规则) → Repository(持久化) 三层清晰解耦，核心逻辑零外部框架耦合", WireframeGlyph::Layers),
    item("be_outbox", VocabSlot::Structure, "Transactional Outbox", "本地落库与异步事件发信原子一致", "高可靠分布式订单/支付系统", "采用 Transactional Outbox 模式保证数据库状态更新与异步消息投递最终一致，绝不丢消息", WireframeGlyph::Timeline),
    item("be_cqrs", VocabSlot::Structure, "读写分离 CQRS", "高频查询走轻量物化视图，写入走强校验", "高并发报表与搜索服务", "读写路径分离：写路径强事务与不变式校验，读路径面向前端聚合结构优化低延迟", WireframeGlyph::Split),
    item("be_idem", VocabSlot::Component, "Idempotency 幂等键", "用户连点或网络重试绝不重复扣款/建单", "Stripe API Idempotency-Key", "写接口支持 `Idempotency-Key` 幂等键，重复请求在窗口内返回首次确定性结果", WireframeGlyph::Shield),
    item("be_cursor", VocabSlot::Component, "Cursor 游标分页", "深分页不卡顿、新增数据时列表不重复跳行", "Slack / GitHub GraphQL API", "列表接口采用 Cursor 游标分页取代高开销 `OFFSET`，确保实时流数据不重复不漏行", WireframeGlyph::FilterBar),
    item("be_cb", VocabSlot::Component, "熔断与指数退避", "下游超时自动退避重试，避免雪崩拖垮主服务", "生产微服务韧性标准", "外部调用配置显式超时、带抖动指数退避重试及熔断保护，仅重试 5xx/网络抖动", WireframeGlyph::Check),
    item("be_ref_stripe", VocabSlot::Reference, "Stripe API 契约体", "资源命名一致、错误码带人类可读修复建议", "Stripe REST API Design", "接口契约参考 Stripe 风格：统一结构化错误体（code/message/param）、清晰版本演进与零歧义字段命名", WireframeGlyph::ThemeTrust),
    item("be_ref_rust", VocabSlot::Reference, "零 Panic 零警告风格", "绝不 unwrap 崩溃，边界条件全由类型兜底", "生产级 Rust / Go 工程标准", "核心链路严禁裸 `unwrap()`，所有外部输入做边界与路径穿越校验，附带可复现单元测试", WireframeGlyph::ThemeDark),
    item("be_b_compat", VocabSlot::Boundary, "向后兼容零破坏", "只增不删旧字段，支持灰度平滑升级", "线上服务发布红线", "API 与持久化 Schema 严格向后兼容（新字段提供安全默认值），支持零停机滚动升级", WireframeGlyph::Shield),
    item("be_b_obs", VocabSlot::Boundary, "结构化日志与脱敏", "关键耗时与错误可追查，绝不打印密钥", "可观测性红线", "输出含 Request-ID 与耗时的结构化日志，对 Token/密码/手机号自动脱敏，禁止泄露敏感信息", WireframeGlyph::Check),
];

// ============================================================================
// 3. Video / Director / Short-Drama Creative Kit
// ============================================================================

const VIDEO_ITEMS: &[VocabItem] = &[
    item("vid_hook", VocabSlot::Structure, "3 秒黄金钩子结构", "前 3 秒抛出冲突悬念，完播率拉满", "爆款短视频 / 短剧开篇", "采用「3 秒强钩子开场 → 15 秒核心冲突升级 → 反转高潮 → 情绪余韵/互动 CTA」的强留存节奏结构", WireframeGlyph::Timeline),
    item("vid_3act", VocabSlot::Structure, "经典三幕剧弧光", "建置 → 对抗与低谷 → 破局与蜕变", "电影 / 品牌微电影标准", "按经典三幕剧拆解情节点（触发事件、中点反转、灵魂暗夜、高潮对决），确保人物动机闭环", WireframeGlyph::Layers),
    item("vid_shot", VocabSlot::Component, "景别与运镜指令", "远/全/中/近/特写 + 推拉摇移跟", "专业分镜脚本表", "每个镜头明确标注景别（ECU/CU/MS/WS）、机位视角与运镜（Dolly-in 缓推 / 手持跟随 / 希区柯克变焦）", WireframeGlyph::Camera),
    item("vid_jlcut", VocabSlot::Component, "J-Cut / L-Cut 声画剪辑", "声音先入或延后切画面，转场丝滑高级", "院线电影与高端纪录片剪辑", "在场景切换处运用 J-Cut（下场声音提前 1.5 秒介入）与 L-Cut（情绪台词延续至反应镜头）提升电影感", WireframeGlyph::Split),
    item("vid_light", VocabSlot::Component, "布光与色温氛围", "伦勃朗光、冷暖撞色、轮廓逆光", "电影摄影指导 (DP) 规格", "指定主光方向与色彩对比（如 3200K 暖色台灯主光配 5600K 冷蓝窗外环境光，增强立体层次）", WireframeGlyph::ThemeDark),
    item("vid_ref_a24", VocabSlot::Reference, "A24 克制电影质感", "胶片颗粒、自然光影、留白潜台词", "A24 独立电影 / 苹果广告", "视听美学参考 A24 与 Apple 质感：克制配乐、精准环境音、台词留白有潜台词、拒绝廉价说教旁白", WireframeGlyph::ThemeCraft),
    item("vid_ref_apple", VocabSlot::Reference, "苹果发布会棚拍体", "极简纯色背景 + 微距特写 + 干脆金句", "Apple Product Launch Film", "商业片风格参考 Apple 发布会短片：微距质感特写、干净节奏鼓点、每 10 秒一个清晰视觉记忆点", WireframeGlyph::ThemeAiry),
    item("vid_b_table", VocabSlot::Boundary, "标准分镜五列输出", "镜号/时长/画面景别/台词音效/拍摄提示", "剧组可直接开拍交付件", "以标准分镜表输出（镜号 | 时长 | 景别运镜与画面 | 台词/BGM/音效 | 道具灯光备注），直接可供拍摄", WireframeGlyph::Matrix),
];

// ============================================================================
// 4. Legal & Compliance Kit
// ============================================================================

const LEGAL_ITEMS: &[VocabItem] = &[
    item("law_matrix", VocabSlot::Structure, "三级风险红线矩阵", "高危必改 / 中危谈判 / 低危提示一目了然", "红圈律所审查备忘录", "按「高危红线（必须修改）/ 中危敞口（谈判筹码）/ 低危完善」三级输出风险清单，逐条给可直接替换的红蓝修订条款", WireframeGlyph::Matrix),
    item("law_ip", VocabSlot::Component, "背景/前景 IP 切分", "分清合作前自有技术与项目新产出归属", "科技与软件外包核心条款", "明确区分「背景知识产权（各自保留）」与「项目新产生知识产权（归属及许可范围）」，防范核心资产流失", WireframeGlyph::Shield),
    item("law_cap", VocabSlot::Component, "责任上限与间接免责", "封顶赔偿额，排除利润损失等无限连带", "商业合同风控核心", "设定违约赔偿总额上限（如不超过合同已付金额 100%），并明确排除间接损失、商誉及预期利润赔偿", WireframeGlyph::Document),
    item("law_term", VocabSlot::Component, "解除权与存续条款", "写清退出机制及终止后保密/结算效力", "长期框架协议必备", "明确单方解除触发条件、宽限期通知程序及合同终止后的费用结算、保密与知识产权存续条款", WireframeGlyph::Check),
    item("law_ref_biz", VocabSlot::Reference, "商业友好平衡体", "守住底线又不吓跑客户，促成快速签约", "一线公司法务实战风格", "措辞风格采用「商业友好且底线牢固」的平衡法言，给出「首选条款 + 谈判退让底线版」两套措辞", WireframeGlyph::ThemeTrust),
    item("law_ref_strict", VocabSlot::Reference, "强防卫红圈所体", "零漏洞严密定义，最大限度向我方倾斜", "高标的投融资/大客户协议", "措辞采用严密防卫型法言，精确界定定义项、履约验收标准与违约救济机制，堵死模糊解释空间", WireframeGlyph::ThemeDark),
    item("law_b_juris", VocabSlot::Boundary, "管辖与送达地址核验", "约定己方友好仲裁/法院地及电子送达条款", "争议解决防踩坑项", "显式核验争议解决管辖地（优先仲裁或己方所在地）及有效电子送达地址，避免异地高成本维权", WireframeGlyph::Check),
    item("law_b_cite", VocabSlot::Boundary, "严禁编造法条与案号", "只引核实过的现行法条，存疑显式标注", "法律 AI 零幻觉红线", "严禁编造法条编号或虚假判例；涉及具体法律条文需注明法律全称与核验提示，事实与法律推论分开表述", WireframeGlyph::Shield),
];

// ============================================================================
// 5. Product / Writing / Strategy Kit
// ============================================================================

const PRODUCT_ITEMS: &[VocabItem] = &[
    item("pm_scqa", VocabSlot::Structure, "SCQA 金字塔结构", "背景→冲突→核心问题→结论先行", "麦肯锡 / 高管汇报标准", "采用结论先行的 SCQA 金字塔结构（Situation/Complication/Question/Answer），30 秒看懂核心主张", WireframeGlyph::Layers),
    item("pm_prd", VocabSlot::Structure, "极简一页纸 PRD", "目标/用户场景/核心流程/验收标准/非目标", "Linear / Amazon 六页纸", "按「问题与目标 → 核心用户旅程 → 功能规格与状态机 → 验收标准 → Out of Scope 非目标」结构输出", WireframeGlyph::Document),
    item("pm_jtbd", VocabSlot::Component, "JTBD 雇佣任务描述", "用户不是买功能，是在什么场景下解决什么痛点", "硅谷产品方法论", "用 JTBD（When [情境], I want to [动机], so I can [期望结果]）精准锚定真实需求，拒绝拍脑袋堆功能", WireframeGlyph::Check),
    item("pm_rice", VocabSlot::Component, "RICE 优先级矩阵", "覆盖面×影响力×信心÷成本，理性排期", "产品路线图决策", "使用 RICE（Reach/Impact/Confidence/Effort）量化对比各方案优先级，明确 P0 必做与 P2 砍掉项", WireframeGlyph::Matrix),
    item("pm_ref_amazon", VocabSlot::Reference, "Amazon 叙事备忘录", "拒绝空洞 PPT 词，全用数据与因果长句", "Amazon 6-Pager Memo", "文风参考 Amazon 备忘录：禁止「赋能/抓手/闭环」等空话，全部用具体用户案例、数据指标与清晰因果展开", WireframeGlyph::ThemeAiry),
    item("pm_b_edge", VocabSlot::Boundary, "异常态与灰度回滚", "写清权限边界、失败降级与上线监控指标", "资深产品经理分水岭", "补充权限边界、异常失败处理、埋点验收口径与灰度回滚预案，避免研发中途反复返工", WireframeGlyph::Shield),
];

// ============================================================================
// 6. Finance / Investing / Data Analysis Kit
// ============================================================================

const FINANCE_ITEMS: &[VocabItem] = &[
    item("fin_dupont", VocabSlot::Structure, "杜邦拆解与驱动树", "把 ROE 拆成净利率×周转率×杠杆找真因", "专业财务与经营分析", "用驱动因子拆解树（如杜邦分析 / 收入=流量×转化×客单×复购）定位波动的核心量化贡献项", WireframeGlyph::Layers),
    item("fin_sens", VocabSlot::Structure, "三情景敏感性矩阵", "悲观 / 基准 / 乐观区间估值与盈亏平衡点", "投行研报与 CFO 预算", "构建悲观/基准/乐观三情景敏感性测算表，明确关键假设弹性与盈亏平衡临界值", WireframeGlyph::Matrix),
    item("fin_cohort", VocabSlot::Component, "Cohort 队列留存与 LTV", "按获客月份看留存衰减与回本周期", "SaaS / 消费增长分析", "按 Cohort 队列拆解留存曲线、LTV/CAC 比值与 Payback 回本周期，避免被大盘均值掩盖衰退", WireframeGlyph::Timeline),
    item("fin_dcf", VocabSlot::Component, "自由现金流 FCF 体检", "穿透净利润水分，看经营现金流与资本开支", "价值投资核心防雷", "核对经营现金流净额/净利润含金量与自由现金流（FCF），识别应收账款激增或虚增利润信号", WireframeGlyph::Check),
    item("fin_ref_gs", VocabSlot::Reference, "机构研报客观体", "数据口径严谨、正反论点平衡、结论可证伪", "高盛 / 摩根深度研报", "分析风格参考机构深度研报：明确 GAAP 与 Non-GAAP/同比环比口径，同时列出多空核心分歧与证伪信号", WireframeGlyph::ThemeTrust),
    item("fin_b_cal", VocabSlot::Boundary, "数据口径与假设明示", "绝不凭空编数，缺失项标注需补充字段", "投研财务零幻觉底线", "严格区分「已有财报/输入事实」与「推演假设」，所有公式展示计算口径，缺失数据显式标 `[待核实]`", WireframeGlyph::Shield),
];

// ============================================================================
// 7. Growth / Marketing / Operations Kit
// ============================================================================

const GROWTH_ITEMS: &[VocabItem] = &[
    item("gr_lp", VocabSlot::Structure, "高转化五段落地页", "痛点钩子 → 方案对比 → 案例证言 → 消除异议 → CTA", "高转化 DTC / SaaS 落地页", "按「痛点直击首屏 → 对比凸显差异 → 真实案例/数据背书 → 常见顾虑解答 → 单一强 CTA」五段式撰写", WireframeGlyph::Hero),
    item("gr_launch", VocabSlot::Structure, "新品发布三波段节奏", "预热造势 → 首发引爆 → 口碑裂变复购", "Product Hunt / 消费品首发", "规划「预热悬念收集种子用户 → 首发日限时权益引爆 → 真实买家秀二次扩散」三阶段执行清单", WireframeGlyph::Timeline),
    item("gr_aarrr", VocabSlot::Component, "AARRR 漏斗诊断", "拉新→激活→留存→变现→推荐逐层找漏水点", "增长黑客核心模型", "按 AARRR 漏斗定位当前转化率掉得最惨的单点瓶颈，给出 3 组本周可落地的低成本 A/B 实验", WireframeGlyph::Funnel),
    item("gr_hook", VocabSlot::Component, "反常识钩子标题组", "数字对比 + 痛点场景 + 结果承诺，去广告味", "小红书 / 公众号 / 推特爆款", "提供 5 个去广告味的强钩子开头（含数据反差、真实踩坑场景与具体收益，避免自嗨式夸耀）", WireframeGlyph::FilterBar),
    item("gr_ref_xhs", VocabSlot::Reference, "真实分享种草体", "像朋友掏心窝分享干货，零硬广推销感", "高互动社媒爆款体", "文风采用「真实使用者亲测复盘」口吻：先讲踩坑与对比，再自然引出解法，短句易读、节奏明快", WireframeGlyph::ThemeCraft),
    item("gr_b_comp", VocabSlot::Boundary, "合规去极限词 + 单一 CTA", "避开绝对化违禁词，全篇聚焦一个行动引导", "投放与平台审核红线", "严格避开「第一/最/绝对」等平台限流极限词，整篇聚焦唯一明确转化动作（CTA）并附效果追踪指标", WireframeGlyph::Check),
];

// ============================================================================
// 8. Dedicated AI Video / AI Short-Drama Kit (Kling · Veo · Sora · MJ)
// ============================================================================

const AI_VIDEO_ITEMS: &[VocabItem] = &[
    item("aiv_5s", VocabSlot::Structure, "5s 切片连续分镜", "每镜严格 4–6 秒，彻底杜绝 AI 视频抽卡崩坏", "可灵 / 即梦 / Veo 黄金节奏", "按 4–6 秒单镜切片输出 8–10 镜连续分镜表（镜号|时长|景别运镜|画面动作|台词音效|引擎提示词），绝不超过 10 秒单镜", WireframeGlyph::Timeline),
    item("aiv_kf", VocabSlot::Structure, "首尾帧转场链", "上一镜尾帧当下一镜首帧，长镜头零跳切", "AI 短剧 / 商业片防闪烁技法", "采用首尾帧衔接设计：为每镜明确写出「起始静帧构图 + 结束静帧定格 + 5s 过渡物理运动」，实现丝滑转场", WireframeGlyph::Split),
    item("aiv_hook", VocabSlot::Structure, "3 秒视觉奇观开场", "首帧高对比动态瞬间，留住划屏观众", "爆款 AI 短片 / 漫剧开篇", "开篇前 3 秒用强反差特写或超现实动态奇观抓眼球，紧接核心悬念切入主线", WireframeGlyph::Hero),
    item("aiv_dna", VocabSlot::Component, "角色/服装 DNA 锚点", "固定脸型、发型、服饰与色温，全片不换脸", "防崩脸核心圣经", "先建立不可变的「角色与场景 DNA 锚点英文词」，在每一镜提示词开头强制复用，确保全片人物服饰零漂移", WireframeGlyph::Shield),
    item("aiv_i2v", VocabSlot::Component, "I2V 物理动作 + 运镜", "只写单一清晰动作与镜头轨迹，拒绝动作打架", "可灵 / Runway / Veo I2V", "每镜仅安排 1 个核心物理动作（如发丝被雨风吹动、缓慢回头），配单一明确运镜（Slow Dolly-in / Orbit）与真实光影反馈", WireframeGlyph::Camera),
    item("aiv_neg", VocabSlot::Component, "防畸变负面护栏", "自动附加防多指、防融脸、防闪烁负向词", "AI 视频必带防雷项", "每镜提示词显式附带防畸变负面约束（no morphing, no extra fingers, no face drift, no jitter, no watermark）", WireframeGlyph::Check),
    item("aiv_ref_a24", VocabSlot::Reference, "35mm 电影胶片 A24", "自然颗粒、青橙冷暖光比、克制实拍质感", "高端商业 AI 短片标杆", "美学风格锁定 35mm Kodak 电影胶片质感：浅景深自然散景、冷暖光比、细微胶片颗粒，拒绝塑料感与过度 HDR", WireframeGlyph::ThemeDark),
    item("aiv_ref_ink", VocabSlot::Reference, "新中式电影水墨", "留白意境、流动墨韵、低饱和东方雅色", "爆款国风 AI 漫剧 / 品牌片", "美学风格锁定新中式电影水墨：宣纸肌理、飘逸流体墨晕、低饱和黛青/赭石配色，兼顾写实人物质感", WireframeGlyph::ThemeCraft),
    item("aiv_ref_cyber", VocabSlot::Reference, "雨夜霓虹棚拍体", "潮湿反光地面 + 体积雾光束 + 锐利轮廓光", "科幻 / 赛博 AI 概念片", "美学风格锁定雨夜霓虹赛博棚拍：湿润地面镜面反射、体积光丁达尔效应、强轮廓逆光与电影级对比度", WireframeGlyph::ThemeTrust),
    item("aiv_b_bi", VocabSlot::Boundary, "中英双语直接可粘贴", "中文导演意图 + 英文成品引擎词，直接出片", "高效出片交付标准", "分镜表同时给出中文导演画面说明与可直接粘贴至 AI 视频引擎的英文成品提示词，零二次翻译成本", WireframeGlyph::Matrix),
    item("aiv_b_srt", VocabSlot::Boundary, "精准秒数适配 .srt", "每镜标清具体秒数（如 5s），一键导剪映字幕", "剪映 / PR 工业化闭环", "每镜严格标注精确整数秒数（3s–8s）及对应台词/旁白，确保可直接导出 .srt 字幕轨与分镜 CSV", WireframeGlyph::Document),
];

const fn td(id: &'static str, label: &'static str, directive: &'static str) -> TargetDialect {
    TargetDialect { id, label, directive }
}

const TARGETS_AI_VIDEO: &[TargetDialect] = &[
    td("kling_i2v", "可灵/即梦 I2V", "输出适配可灵(Kling)/即梦(Seedance) 图生视频的动作+运镜+物理光影+负面防畸变词（单镜 5s）"),
    td("veo_sora", "Veo 3 / Sora", "输出适配 Veo 3 / Sora 的英文电影级单镜头文生视频提示词（含环境音/台词同步描述）"),
    td("mj_keyframe", "MJ 首帧静帧", "输出适配 Midjourney v6.1 的高一致性首帧静帧提示词（含 --ar 16:9 --stylize 与 --no 防畸变）"),
    td("keyframe_pair", "首尾帧双词", "每镜拆分为「起始静帧词 + 结束静帧词 + 5s 过渡运动词」三段式，杜绝画面跳跃"),
    td("suno_audio", "Suno 配乐", "补充适配 Suno / ElevenLabs 的配乐情绪风格标签、乐器编排与音效节拍提示"),
];
const TARGETS_FRONTEND: &[TargetDialect] = &[
    td("react_tw", "React+Tailwind", "目标技术栈采用 React + TypeScript + Tailwind CSS（语义 CSS 变量支持 Light/Dark 双主题）"),
    td("vue3", "Vue 3", "目标技术栈采用 Vue 3 `<script setup>` + TypeScript + 组合式状态管理"),
    td("rust_egui", "Rust egui", "目标技术栈采用纯 Rust egui 原生界面（零 WebView、60fps 微动效与语义 Palette）"),
    td("flutter", "Flutter", "目标技术栈采用 Flutter 跨端声明式 Widget（ThemeExtension 双主题与流畅曲线动画）"),
];
const TARGETS_BACKEND: &[TargetDialect] = &[
    td("rust_axum", "Rust Axum", "目标实现采用纯 Rust（零 unwrap、强类型错误传播与可复现单元测试）"),
    td("go_svc", "Go 微服务", "目标实现采用 Go 标准库风格（显式 context 超时、结构化错误与并发安全）"),
    td("ts_node", "TS / Node", "目标实现采用 TypeScript 严格模式 + Zod 入参契约校验"),
];
const TARGETS_LEGAL: &[TargetDialect] = &[
    td("law_biz", "商业平衡谈判版", "输出「首选平衡条款 + 谈判退让底线版」两套可直接替换的商业友好法言"),
    td("law_strict", "强防卫红圈版", "采用严密防卫型红圈所法言，堵死模糊定义并最大化保护我方利益"),
    td("law_exec", "老板一页纸人话", "用非法律背景高管 60 秒能看懂的大白话总结核心风险金额与签字建议"),
];
const TARGETS_FINANCE: &[TargetDialect] = &[
    td("fin_ic", "投委会 1-Pager", "按投委会一页纸决策备忘录输出（核心结论 + 多空分歧 + 证伪指标）"),
    td("fin_cfo", "CFO 预算测算", "按悲观/基准/乐观三情景表格输出（可直接导出 .csv 进 Excel）"),
];
const TARGETS_GROWTH: &[TargetDialect] = &[
    td("gr_xhs", "小红书种草体", "采用小红书高互动真实分享体（痛点封面标题 + 短句分段 + 评论区互动钩子）"),
    td("gr_dy", "抖音 30s 口播", "采用抖音 30 秒快节奏口播脚本（每句 ≤15 字 + 3 秒反常识钩子 + 画面提示）"),
    td("gr_lp", "DTC 落地页", "采用五段式高转化落地页文案架构（首屏主张 + 对比 + 证言 + FAQ + 单一 CTA）"),
];
const TARGETS_PRODUCT: &[TargetDialect] = &[
    td("pm_amazon", "Amazon 六页纸", "采用 Amazon 叙事备忘录体（全因果长句与真实数据，禁用空洞黑话）"),
    td("pm_prd", "极简一页 PRD", "按目标/核心流程/状态机/验收标准/非目标输出紧凑一页纸 PRD"),
];

pub fn resolve_domain_vocab(profession_id: &str, domain: ProfessionDomain) -> DomainVocabKit {
    let pid = profession_id.to_ascii_lowercase();
    if pid.contains("ai_video") || pid.contains("aivideo") {
        return DomainVocabKit {
            kit_id: "ai_video_studio",
            button_label: "AI视频积木",
            title: "AI 视频与短剧 · 分镜切片、DNA 锚点与多引擎词典",
            slot_labels: ["切片结构", "控画组件", "电影美学", "出片边界"],
            targets: TARGETS_AI_VIDEO,
            items: AI_VIDEO_ITEMS,
        };
    }
    // Frontend & UI/Visual Design get the dedicated Visual Component & Design-System Kit!
    if matches!(domain, ProfessionDomain::DesignVisual)
        || pid.contains("frontend")
        || pid.contains("design")
        || pid.contains("ui")
        || pid.contains("indie")
    {
        return DomainVocabKit {
            kit_id: "frontend_ui",
            button_label: "前端积木",
            title: "前端与界面设计 · 行家组件与参考辞典",
            slot_labels: ["布局骨架", "标准组件", "标杆风格", "防漏边界"],
            targets: TARGETS_FRONTEND,
            items: FRONTEND_ITEMS,
        };
    }

    match domain {
        ProfessionDomain::Engineering => DomainVocabKit {
            kit_id: "backend_arch",
            button_label: "架构零件",
            title: "后端与系统工程 · 行家模式与契约辞典",
            slot_labels: ["架构模式", "工程零件", "标杆契约", "质量红线"],
            targets: TARGETS_BACKEND,
            items: BACKEND_ITEMS,
        },
        ProfessionDomain::VideoCreative => DomainVocabKit {
            kit_id: "video_director",
            button_label: "镜头美学",
            title: "影视导演与短剧 · 运镜、布光与叙事辞典",
            slot_labels: ["叙事结构", "镜头声画", "影片美学", "交付规格"],
            targets: TARGETS_AI_VIDEO,
            items: VIDEO_ITEMS,
        },
        ProfessionDomain::LegalCompliance => DomainVocabKit {
            kit_id: "legal_clauses",
            button_label: "法务条款",
            title: "律师与合规 · 条款组件与谈判立场辞典",
            slot_labels: ["审查结构", "核心条款", "法言立场", "合规底线"],
            targets: TARGETS_LEGAL,
            items: LEGAL_ITEMS,
        },
        ProfessionDomain::WritingProduct => DomainVocabKit {
            kit_id: "product_writing",
            button_label: "方案框架",
            title: "产品与方案写作 · 顶级结构与分析模型",
            slot_labels: ["文档骨架", "专业方法", "标杆文风", "防漏边界"],
            targets: TARGETS_PRODUCT,
            items: PRODUCT_ITEMS,
        },
        ProfessionDomain::FinanceAnalysis => DomainVocabKit {
            kit_id: "finance_data",
            button_label: "财投模型",
            title: "财务与投研分析 · 拆解框架与口径红线",
            slot_labels: ["分析骨架", "量化指标", "机构研报体", "口径底线"],
            targets: TARGETS_FINANCE,
            items: FINANCE_ITEMS,
        },
        ProfessionDomain::GrowthOps => DomainVocabKit {
            kit_id: "growth_ops",
            button_label: "增长工具",
            title: "增长运营与转化 · 爆款结构与钩子辞典",
            slot_labels: ["转化骨架", "增长零件", "爆款文风", "合规边界"],
            targets: TARGETS_GROWTH,
            items: GROWTH_ITEMS,
        },
        ProfessionDomain::DesignVisual => DomainVocabKit {
            kit_id: "frontend_ui",
            button_label: "设计积木",
            title: "界面与视觉设计 · 行家组件与参考辞典",
            slot_labels: ["布局骨架", "标准组件", "标杆风格", "防漏边界"],
            targets: TARGETS_FRONTEND,
            items: FRONTEND_ITEMS,
        },
        ProfessionDomain::Custom => DomainVocabKit {
            kit_id: "universal_pro",
            button_label: "行家积木",
            title: "通用专业表达 · 结构、方法与验收边界",
            slot_labels: ["文档骨架", "专业方法", "标杆文风", "防漏边界"],
            targets: TARGETS_PRODUCT,
            items: PRODUCT_ITEMS,
        },
    }
}

/// Composes selected vocabulary chip IDs (and optional target dialect) into a clean pro prompt spec.
pub fn compose_pro_prompt_spec(kit: &DomainVocabKit, selected_ids: &[String]) -> String {
    compose_pro_prompt_spec_with_target(kit, selected_ids, None)
}

pub fn compose_pro_prompt_spec_with_target(
    kit: &DomainVocabKit,
    selected_ids: &[String],
    target_id: Option<&str>,
) -> String {
    let mut parts = Vec::new();
    if let Some(tid) = target_id {
        if let Some(td) = kit.find_target(tid) {
            parts.push(format!("- 【目标方言 · {}】{}", td.label, td.directive));
        }
    }
    for slot in VocabSlot::ALL {
        let matched: Vec<&VocabItem> = selected_ids
            .iter()
            .filter_map(|id| kit.find_item(id))
            .filter(|it| it.slot == slot)
            .collect();
        if !matched.is_empty() {
            let slot_name = kit.slot_labels[slot.index()];
            let joined = matched
                .iter()
                .map(|m| m.spec_phrase)
                .collect::<Vec<_>>()
                .join("；");
            parts.push(format!("- 【{}】{}", slot_name, joined));
        }
    }
    if parts.is_empty() {
        return String::new();
    }
    format!("\n\n[行家规格参考 · {}]\n{}", kit.button_label, parts.join("\n"))
}

fn build_upgrade_suggestion(
    kit: &DomainVocabKit,
    draft: &str,
    detected_phrase: String,
    hint_zh: String,
    mut recs: Vec<&'static str>,
) -> Option<VernacularUpgradeSuggestion> {
    recs.dedup();
    let ids: Vec<String> = recs.iter().map(|s| (*s).into()).collect();
    let spec = compose_pro_prompt_spec(kit, &ids);
    if spec.is_empty() {
        return None;
    }
    Some(VernacularUpgradeSuggestion {
        detected_phrase,
        hint_zh,
        upgraded_prompt: format!("{}{}", draft, spec),
        recommended_ids: recs,
    })
}

/// 0-Token (<0.2ms) Vernacular-to-Pro Upgrade Detector:
/// Quietly spots vague everyday wording in the user's draft and offers a 1-click pro rewrite!
pub fn detect_vernacular_upgrade(
    raw_draft: &str,
    profession_id: &str,
    domain: ProfessionDomain,
) -> Option<VernacularUpgradeSuggestion> {
    let draft = raw_draft.trim();
    if draft.chars().count() < 4 || draft.contains("[行家规格参考") {
        return None;
    }
    let low = draft.to_ascii_lowercase();
    let kit = resolve_domain_vocab(profession_id, domain);

    let has_any = |keys: &[&str]| keys.iter().any(|k| draft.contains(k) || low.contains(k));

    match kit.kit_id {
        "frontend_ui" => {
            // Guard: pure backend/API/DB bug reports mentioning "列表" shouldn't falsely trigger Bento UI hints
            let explicit_ui = has_any(&["好看", "高级", "精致", "丑", "弹窗", "抽屉", "页面", "界面", "卡片", "首页", "按钮", "组件", "样式", "排版", "ui", "css"]);
            let backend_signal = has_any(&["接口", "sql", "数据库", "分页", "重复提交", "并发", "报错", "panic", "后端", "事务"]);
            if backend_signal && !explicit_ui {
                return None;
            }
            let mut recs = Vec::new();
            let mut triggers = Vec::new();
            if has_any(&["好看", "高级", "精致", "丑"]) {
                triggers.push("好看/高级");
                recs.push("fe_ref_apple");
            }
            if has_any(&["弹窗", "侧边", "抽屉", "详情"]) {
                triggers.push("弹窗/详情");
                recs.push("fe_drawer");
            }
            if has_any(&["筛选", "搜索", "分类"]) {
                triggers.push("筛选/搜索");
                recs.push("fe_filter");
            }
            if has_any(&["列表", "页面", "界面", "卡片", "首页", "ui"]) {
                triggers.push("页面/卡片");
                recs.push("fe_bento");
                recs.push("fe_b_states");
            }
            if has_any(&["切换", "tab", "导航"]) {
                triggers.push("切换/导航");
                recs.push("fe_seg");
            }
            if triggers.is_empty() {
                return None;
            }
            let hint_zh = if triggers.len() > 2 {
                format!("识别到「{}、{}」等 {} 处口语，可一键转为前端行家规格", triggers[0], triggers[1], triggers.len())
            } else {
                format!("口语「{}」可一键转为前端行家规格（组件 + 风格 + 三态）", triggers.join(" / "))
            };
            build_upgrade_suggestion(&kit, draft, triggers.join(" · "), hint_zh, recs)
        }
        "backend_arch" => {
            let mut recs = Vec::new();
            let mut triggers = Vec::new();
            if has_any(&["重复", "连点", "下单", "支付"]) {
                triggers.push("防重/交易");
                recs.push("be_idem");
            }
            if has_any(&["分页", "列表", "卡顿"]) {
                triggers.push("分页/性能");
                recs.push("be_cursor");
            }
            if has_any(&["接口", "api", "架构", "别挂"]) {
                triggers.push("接口/稳定性");
                recs.push("be_clean");
                recs.push("be_cb");
            }
            if triggers.is_empty() {
                return None;
            }
            let hint = format!("可把「{}」补充为架构行家契约（含幂等、容错与边界要求）", triggers.join(" / "));
            build_upgrade_suggestion(&kit, draft, triggers.join(" · "), hint, recs)
        }
        "ai_video_studio" if has_any(&["拍", "视频", "短片", "短剧", "镜头", "抽卡", "崩脸", "可灵", "即梦", "sora", "veo", "高级", "脚本"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "AI 视频创作口语".into(),
            "可一键转为 AI 视频专业制片规格（5s 切片 + 角色 DNA 锁 + 防畸变负面词）".into(),
            vec!["aiv_5s", "aiv_dna", "aiv_i2v", "aiv_neg"],
        ),
        "video_director" if has_any(&["拍", "视频", "镜头", "高级", "脚本", "开头"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "视频/镜头描述".into(),
            "可一键补充专业景别、运镜、布光与可直接开拍的标准分镜表格式".into(),
            vec!["vid_hook", "vid_shot", "vid_ref_a24", "vid_b_table"],
        ),
        "legal_clauses" if has_any(&["坑", "合同", "协议", "风险", "条款"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "合同审查口语".into(),
            "可一键转为专业法务审查指令（三级风险矩阵 + 违约上限 + 零幻觉法条红线）".into(),
            vec!["law_matrix", "law_cap", "law_ref_biz", "law_b_cite"],
        ),
        "finance_data" if has_any(&["财报", "分析", "数据", "估值", "赚钱"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "财投分析口语".into(),
            "可一键补充杜邦拆解、三情景敏感性矩阵与严谨口径约束".into(),
            vec!["fin_dupont", "fin_sens", "fin_ref_gs", "fin_b_cal"],
        ),
        "growth_ops" if has_any(&["文案", "卖货", "推广", "爆款", "转化", "拉新"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "营销增长口语".into(),
            "可一键升级为五段式高转化结构 + 去广告味钩子 + 合规边界".into(),
            vec!["gr_lp", "gr_hook", "gr_ref_xhs", "gr_b_comp"],
        ),
        "product_writing" | "universal_pro" if has_any(&["方案", "需求", "文档", "汇报", "prd"]) => build_upgrade_suggestion(
            &kit,
            draft,
            "方案文档口语".into(),
            "可一键补充 SCQA 金字塔、JTBD 场景与异常边界清单".into(),
            vec!["pm_scqa", "pm_jtbd", "pm_ref_amazon", "pm_b_edge"],
        ),
        _ => None,
    }
}
