# XyzCode (v3.4.0 · 100% 纯 Rust 原创原生 AI 专注工作台)

> **零 Electron · 零 Node · 零 JS/TS/HTML/CSS** — 100% 纯 Rust 原创架构的单文件原生 GPU 桌面多智能体工作台（`xyzcode-studio.exe` + `xyzcode.exe`），集 **极简 5 支柱工作台、上下文银行、认识论长期记忆大脑、任务预言机与抢跑预排、混合精准代码审阅、GitHub 7 维防漏雷达、26 职业读心自适应画布、典藏电子宠物伴侣、双向 MCP 网关与安全保险箱** 于一体。

---

## 核心特性总览

### 1. 克制极简 5 支柱工作台（晴空瓷白 & 星夜冰川双主题）
- **5 大极简支柱**：`对话工作台` · `任务与拍板` · `知识与模板` · `提醒与雷达` · `模型与安全`，首页居中留白欢迎区 + 3 张起步卡片 + 4 控件渐进披露输入框，零视觉压迫感。
- **双主题与自适应徽标**：内置「晴空瓷白」与「星夜冰川」双主题，左上角破壳蛋徽标随明暗模式自动切换。
- **零打断多流交互**：
  - **`/side` 零污染旁白抽屉**：主线运行长任务时随时旁问速查，绝不污染主会话上下文。
  - **运行中 `Steer` 插话纠偏**：不中止当前任务，在下一个工具步边界无缝注入修正指令。
  - **`/new-part` 清爽换节**：折叠旧窗噪音，完整保留 SQLite FTS5 跨月全文检索。
- **结构化富文本输出引擎**：实时折叠思考过程、可展开工具调用微卡片、实时执行步骤清单（`update_steps`）、独立结构化文档产物卡片（`create_artifact` + 独立阅读器）、原生表格/Callout/可复制代码块及 `file:line` 源码精准直跳。

### 2. 上下文银行 · 认识论记忆大脑 · 26 职业读心画布
- **上下文银行 (`Ctrl+8`)**：跨会话 `#快捷词` 秒调、`{{变量}}` 动态模板插槽、4 套行业精选资产包、0-Token 抽丝剥茧提纯、多条目组合套餐、5 版历史快照回滚与语义去重合并。
- **认识论长期记忆大脑**：4 路 RRF 混合召回（语义词项 + FTS5 BM25 + 实体图谱 + 时序衰减）、45 规则防记忆投毒与密钥自动脱敏、活文档自动刷新与只读磁盘镜像、误记撤回引用清零与无损恢复。
- **26 职业场景读心与自适应画布**：面向研发、法务、导演、金融、产品、设计等 26 个专业领域自动切换工作区模板与专属审阅/批注/分镜画布，支持拖入 DOCX / CSV / SRT / 图片与源码文件。

### 3. 任务预言机 · 并行隔离 Worktree · 混合精准审阅
- **任务预言机与抢跑预排 (`Ctrl+2`)**：派单前 0-Token 预判耗时区间、消耗、一次通过率与风险归因，提供 3 方案推演对比与 `Step +1/+2` 条件闸门连招。
- **并行隔离 Worktree 闭环**：一键创建独立 Git Worktree 分支、确定性防撞车端口分配、块级（Hunk）暂存/撤销/旁问手术刀审阅、双模型同题赛马与一键生成 PR 摘要。
- **混合精准代码审阅**：L0 静态预筛 + 密钥围栏（`.env` / 凭据强制屏蔽）+ 记忆降噪抑制 + 四象限返工对比，支持块状命令终端与 AI 一键排障。
- **专业角色权限锁与接力流水线**：内置 Code / Architect / Debug / Review / TDD 五大模式，通过确定性代码硬锁限制写入边界。

### 4. GitHub 防漏雷达 · 14 渠道通知中心 · 典藏电子宠物
- **GitHub 7 维智能防漏雷达**：覆盖 Issue 与 PR 的高危阻塞、审批催促、CI 失败、长期沉睡、提及响应等 7 维评分分诊，内置噪音自动折叠、抗刷屏去重、一键延期（Snooze）与单仓/全账号扫描。
- **独立通知中心 (`Ctrl+6`)**：支持跨夜免打扰与高危穿透、站内收件箱、系统原生桌面弹窗及 14 类主流通知渠道。
- **10 系 240 态手工釉艺电子宠物**：支持桌面置顶悬浮 / 窗内右下角 / 关闭三档切换，13 态微动反馈、8 阶进化图鉴、工程成就勋章、25 分钟陪读专注钟与桌面微审批入口。

### 5. 安全保险箱 · 三态能力包 · 双向 MCP 协议栈
- **加密秘密保险箱 (`secrets.vault`)**：PBKDF2-HMAC-SHA256 + Encrypt-then-MAC 落盘加密；Shell 仅静态解析注入显式引用的 `$XYZ_SECRET_*`，输出自动脱敏，存储隐私护栏硬拦截 AI 访问敏感状态文件。
- **能力包三态按需加载（常驻 / 清单 / 关）**：清单态仅占单行索引，动态按需挂载，大幅压缩系统提示词开销。
- **双向 MCP 协议栈 (`Ctrl+9`)**：100% 纯 Rust 实现出站 MCP Client（Stdio + Streamable HTTP）与本地统一 API & MCP 网关（默认关闭、拒绝跨站 `Origin`、OpenSSF 安全响应头、SHA-256 作用域令牌与 6 位配对码远端审批）。

---

## 快速构建与常用命令

```powershell
# 运行全部工作区单元测试与端到端协同基准测试
cargo test --workspace

# 编译单文件原生 Release 二进制（100% 纯 Rust 原创代码）
cargo build --release --workspace

# 启动 XyzCode 原生 GPU 桌面工作台
.\target\release\xyzcode-studio.exe

# XyzCode 纯 Rust CLI 常用指令
.\target\release\xyzcode.exe status
.\target\release\xyzcode.exe review
.\target\release\xyzcode.exe github scan
.\target\release\xyzcode.exe mcp-client list
.\target\release\xyzcode.exe rules
.\target\release\xyzcode.exe role architect
.\target\release\xyzcode.exe repomap
.\target\release\xyzcode.exe draft-oracle "重构并发调度器并补全单测"
```

---

## 版权与开源协议

Copyright (c) 2026 **XyzCode**. All rights reserved under the **MIT License**（详见 [LICENSE](./LICENSE)）。

本项目全部源代码由 XyzCode 以 100% 纯 Rust 独立原创编写，不残留任何第三方复制代码或外部脚本运行时。
