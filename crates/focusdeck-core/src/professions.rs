//! 14 Real-World Profession Packs (pure Rust, zero external files).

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
    pub tagline: &'static str,
    pub hard_constraints: &'static [&'static str],
    pub templates: &'static [ProfessionTemplate],
}

pub fn all_professions() -> &'static [ProfessionPack] {
    &[
        ProfessionPack {
            id: "fullstack",
            name: "全栈 / 后端研发",
            tagline: "多仓并行开发 · API 契约守卫 · 既有测试硬锁",
            hard_constraints: &[
                "禁止修改已存在于 Git HEAD 的既有测试以骗取绿灯",
                "所有公开接口变更必须同步更新类型契约与错误处理",
                "严禁在代码或日志中硬编码密钥/Token",
            ],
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
            tagline: "Apple Sequoia 级视觉对齐 · 零溢出与无障碍验收",
            hard_constraints: &[
                "统一设计令牌与字号阶梯，禁止随意写死高饱和背景色",
                "必须兼顾浅色/深色模式对比度（>=4.5:1）与窄屏响应",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "界面排版走查与高对比修复",
                    prompt: "排查目标界面在深浅色模式与窄屏下的文字截断、重叠与对比度问题，统一令牌样式。",
                    criteria: "无文字裁切溢出，深浅双色均清晰易读。",
                },
            ],
        },
        ProfessionPack {
            id: "devops",
            name: "DevOps / SRE 运维",
            tagline: "变更可回滚 · 零单点故障 · 生产红线硬拦截",
            hard_constraints: &[
                "禁止未经审批直接执行 force push、DROP TABLE 或生产重启",
                "任何脚本或 CI 变更必须具备幂等性与回滚路径",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "CI 流水线提速与安全门禁审计",
                    prompt: "检查当前构建与测试流水线耗时瓶颈与缺漏的安全门禁，提出并行化改造方案。",
                    criteria: "保持全量校验覆盖不降级且缩短构建时间。",
                },
            ],
        },
        ProfessionPack {
            id: "security",
            name: "安全审计 / AppSec",
            tagline: "打破致命三角 · 供应链与注入面排查",
            hard_constraints: &[
                "不可信外部输入节点严禁拥有写文件/Shell/外发权限",
                "所有凭据必须与执行环境隔离且日志脱敏",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "依赖与密钥泄露红线扫描",
                    prompt: "扫描代码库中潜在的硬编码凭据、路径穿越、命令注入与不安全反序列化风险。",
                    criteria: "输出按严重度分级的清单并附精确文件行号。",
                },
            ],
        },
        ProfessionPack {
            id: "data_ai",
            name: "数据 / AI 算法工程",
            tagline: "20 用例回归评测 · 单次成功成本 ROI 优化",
            hard_constraints: &[
                "每次模型或 Prompt 改动必须以固定评测集对比基线",
                "数据管道必须做 schema 与空值边界断言",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "构建 20 条黄金回归评测集",
                    prompt: "梳理最近 20 个典型业务请求，整理为结构化评测样本及断言脚本。",
                    criteria: "支持一键重跑并输出通过率与单次成功成本。",
                },
            ],
        },
        ProfessionPack {
            id: "product",
            name: "顶级产品经理",
            tagline: "金字塔结构 PRD · 竞品逆向拆解 · 量化验收指标",
            hard_constraints: &[
                "每项需求必须给出可量化验收标准与反面边界（不做什么）",
                "结论先行，汇报严格控制在 450 字内聚焦核心拍板点",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "逆向竞品拆解与差异化 PRD",
                    prompt: "围绕目标用户痛点拆解竞品短板，输出含量化成功指标与 MVP 范围的一页纸 PRD。",
                    criteria: "包含目标用户、核心场景、反面清单与量化指标。",
                },
            ],
        },
        ProfessionPack {
            id: "research",
            name: "深度研究 / 行业分析",
            tagline: "一手信源校验 · 严禁编造数据 · 结论可溯源",
            hard_constraints: &[
                "所有统计数字与引用必须标明来源，严禁猜测编造",
                "显式区分已验证事实与合理推断",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "多源技术调研与数据汇总",
                    prompt: "针对指定技术议题整理对比矩阵、量化数据、反例风险与最终落地建议。",
                    criteria: "数据来源清晰，包含明确优缺点与选型结论。",
                },
            ],
        },
        ProfessionPack {
            id: "content",
            name: "技术写作 / 内容创作",
            tagline: "高信息密度 · 去 AI 味 · 实战案例驱动",
            hard_constraints: &[
                "禁止空洞套话，每段至少包含一个具体案例或量化数字",
                "所有代码示例必须真实可运行",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "开源项目发布长文与演示大纲",
                    prompt: "根据项目源码与实测数据撰写高密度中英文发布文案与图文分镜。",
                    criteria: "数据与代码 100% 一致，具备强传播钩子。",
                },
            ],
        },
        ProfessionPack {
            id: "qa",
            name: "QA / 测试架构师",
            tagline: "端到端黄金路径 · 反 Flaky 稳定性压测",
            hard_constraints: &[
                "禁止用固定 sleep 掩盖竞态，必须基于确定性状态等待",
                "每个 Bug 修复必须伴随回归用例验证",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "高并发边界压测脚本编写",
                    prompt: "为核心模块编写覆盖并发竞争、异常断连与大输入边界的自动化测试。",
                    criteria: "全部用例可稳定重复通过 3 次无抖动。",
                },
            ],
        },
        ProfessionPack {
            id: "indie",
            name: "独立开发者 / 一人公司",
            tagline: "极致 MVP 交付 · 90/10 控本 · 自动化运维",
            hard_constraints: &[
                "优先单文件/零外部依赖方案，坚决抵制过度工程",
                "以单次成功交付成本衡量一切技术选型",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "从 0 到 1 上线自检清单",
                    prompt: "检查当前项目打包体积、首次 60 秒上手体验、错误提示与开源合规声明。",
                    criteria: "输出按 P0/P1 排序的可立即执行修复项。",
                },
            ],
        },
        ProfessionPack {
            id: "finance",
            name: "财务 / 商业经营分析",
            tagline: "现金流敏感度 · 口径一致 · 审计可复核",
            hard_constraints: &[
                "所有计算公式必须显式列出分子分母与时间口径",
                "涉及外部付款或合同承诺的操作必须升级人工拍板",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "成本结构与 ROI 敏感度分析",
                    prompt: "基于给定业务数据构建单位经济模型（UE）与盈亏平衡测算表。",
                    criteria: "口径统一，公式清晰可复算。",
                },
            ],
        },
        ProfessionPack {
            id: "legal",
            name: "法务 / 开源合规审查",
            tagline: "许可证冲突排查 · 隐私与免责条款核验",
            hard_constraints: &[
                "逐项核查第三方依赖 License 与项目主协议兼容性",
                "对外协议文本仅作起草建议，必须由人类法务最终拍板",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "开源依赖许可证合规审计",
                    prompt: "核查项目全部依赖的开源协议，识别 GPL/AGPL 等传染性风险与商标合规点。",
                    criteria: "输出完整依赖合规矩阵与风险处置建议。",
                },
            ],
        },
        ProfessionPack {
            id: "ops",
            name: "增长运营 / 客户成功",
            tagline: "工单闭环 · 永不重复发信 · 证据驱动回复",
            hard_constraints: &[
                "严禁在修复未真正合并上线前向客户承诺已修复",
                "对外发送消息必须做幂等检查防止重复发送",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "高频用户反馈聚类与转化建议",
                    prompt: "汇总近期用户反馈按痛点聚类，输出前 3 个高 ROI 产品改进提案。",
                    criteria: "每条结论附带对应反馈频次与具体落地动作。",
                },
            ],
        },
        ProfessionPack {
            id: "academic",
            name: "学术科研 / 论文工程",
            tagline: "实验可复现 · 消融对照 · 负样本完整留痕",
            hard_constraints: &[
                "失败实验必须完整记入 Dead-End 负样本账本防重复踩坑",
                "消融实验每次只改变单一变量并跑满 3 次取均值",
            ],
            templates: &[
                ProfessionTemplate {
                    title: "消融实验设计与结果汇总",
                    prompt: "为当前核心改动设计严格对照消融实验表，并汇总关键指标变化。",
                    criteria: "变量隔离严格，结论可复现。",
                },
            ],
        },
    ]
}

pub fn get_profession(id: &str) -> &'static ProfessionPack {
    let all = all_professions();
    all.iter().find(|p| p.id == id).unwrap_or(&all[0])
}
