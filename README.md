# XyzCode (v2.3.0 · 100% Pure Rust Native AI Focus Workbench)

> **零 Electron · 零 Node · 零 JS/TS/HTML/CSS** — 单文件原生 GPU 桌面多智能体专注工作台（`xyzcode-studio.exe ~8.0 MB` + `xyzcode.exe ~4.8 MB`），集 **上下文银行 2.0（行业包 · 多条组合套餐 · 版本快照回滚 · 0-Token 去重合并）、任务预言机 2.0（4 阶段拆解 · 可信度 · 3 方案假设推演对比 · 偏差趋势图）、典藏电子宠物 2.0（双维心情与心流加成 · 8 大工程勋章 · 极客暗号小谜题 · 专属口头禅 · 桌面悬浮微入口）、AGY 级全套输出体验、出站 MCP Client、零迁移项目规则引擎、并行 Worktree 闭环与安全保险箱** 于一体。

---

## v2.3.0 上下文银行 · 预言机 · 电子宠物三大引擎全面升级
- **上下文银行 2.0**：新增 **4 套行业精选资产包一键入库**（Rust/后端排障 · 前端视觉打磨 · 安全审计红线 · 架构重构 TDD）、**多条目勾选组合套餐**（实时估算 Token 一键注入或另存）、**历史 5 版自动快照与一键回滚**、**0-Token Jaccard 语义去重检测与一键合并**。
- **任务预言机 2.0**：新增 **真实可信度 %**、**4 阶段耗时拆解**（读取分析 / 代码修改 / 校验测试 / 交付整理）、**智能推荐角色模式与步数上限**、**3 方案「假设推演」对比卡片**（极速直推 L1 / 标准隔离 L2 / 旗舰双保险，点击即带入派单）、**历史校准偏差 Sparkline 趋势图** 及 **预排队列一键打包存银行**。
- **典藏电子宠物 2.0**：新增 **零内疚正向心情与羁绊等级 Lv.1–99**（心情 ≥90% 触发 `+20% 心流共鸣` XP/星尘加成）、**8 大工程成就勋章展架**、**10 秒极客暗号小谜题互动解压**、**自定义宠物专属口头禅**，悬浮蛋微抽屉新增 **`专注25m` / `招访客` / 羁绊心情状态胶囊**。

---

## v2.2.0 AGY 级输出体验全套对齐包（全面拉齐 Antigravity 输出形态）
- **实时工具调用流 + 实时步骤执行清单 (`update_steps`)**：模型执行多步工具期间实时展示运行中工具（旋转指示器 / 入参 / 耗时）与 **`执行清单 · N / M 完成`** 进度卡片（`✓` 已完成 / `▶` 进行中 / `○` 待执行 / `✗` 失败），完成回复后自动持久化入库。
- **结构化文档产物卡片 + 独立阅读器 (`create_artifact`)**：模型调用 `create_artifact` 写入 `.focusdeck-artifacts/<slug>.md` 后，对话中自动渲染精美 **「文档产物」** 卡片，支持一键 **`打开阅读`**（独立模态框富文本渲染、复制 Markdown）与 **`定位`**（资源管理器精准选中文件）。
- **AGY 级富文本 Markdown 引擎 (`widgets/text.rs`)**：
  - **可一键复制的代码块**：语言顶栏胶囊 + 语法着色 + 行号 + 横向滚动 + **`复制代码`** 按钮；
  - **GitHub Callout 警示块**：原生左竖条着色卡片支持 `> [!NOTE]` / `[!TIP]` / `[!IMPORTANT]` / `[!WARNING]` / `[!CAUTION]`；
  - **结构化排版全覆盖**：原生表格（支持单元格内联代码与加粗）、Blockquote 引用块、分割线 `---`、任务清单复选框 `- [x]` / `- [ ]`、有序列表 `1.`、可点击 `[文本](https://...)` 超链接；
  - **`file:line` / `file#Lline` 精准行号直跳**：自动提取回答中的源码路径与行号，点击胶囊在右侧检查器直接高亮定位 `>>> 行号 | 代码`。
- **单轮成本指标与极速续控**：每条回复底部展示 **真实 `τ` 成本 / 缓存命中率 % / 响应耗时**，内置一键 **`↻ 重答`**、达步数上限一键 **`▸ 继续`**，Composer 新增 **`15 / 25 / 40 / 60 步▾`** 深度任务步数上限切换器。

---

## v2.1.0 竞品 797 条真实 Issues/PR 集中加固
- **AGY 级输出与交互**：可折叠 **`▸ 思考过程`** 抽屉（完整捕获 `reasoning_content`）、**可点开的工具调用详情微卡片**（入参/输出/耗时/ACI 省量）、流式生成 **一键 `■ 停止` 实时中止**、**原生 Markdown 表格渲染 + 围栏防截断加固**、回答中提及的仓库文件一键点击在右侧预览。
- **稳定性与防误报防线**：HTTP `429/502/503/504` 与网络抖动 **3 次指数退避重试**（重试前重置缓冲杜绝拼接旧回复）；`/new-part` 换段默认清爽隐藏前序历史并提供一键展开；**防假绿灯**（明确区分“已跑 N 条单测”与“仅契约机检”）；过期 L2 卡片点忽略绝不误杀活跃 Worker；L2 长摘要独立滚动固定底部拍板按钮；聊天草稿 SQLite 自动防丢持久化。
- **安全与跨平台细节**：远程 MCP URL Query String 凭据自动脱敏（`?api_key=***`）；剪贴板一键 **`贴图`**（Windows 原生读图送多模态）；非文本/图像文件友好预览与一键送 AI 识图；Windows 中文安全 **`explorer.exe /select`** 目录定位；Windows 8.3 短路径新建文件向上溯源规范化。
- **脚本化与远端生态**：新增 **`xyzcode run --json <prompt>`** 非交互式 CI 管道单轮命令、`ComputeSpec` 支持 **SSH `ProxyJump` 跳板机**、本地网关新增 **`GET /remote/snapshot`** 断线重连全量快照降级同步。

---

## v2.0.0 全新八大核心升级（全面超越主流竞品）

### P0 工程闭环四件套（零阻力替代 Cursor / Claude Code / Conductor）
- **出站 MCP Client (`mcp_client.rs`, `Ctrl+9`)**：100% 纯 Rust 实现 **Stdio 子进程 + Streamable HTTP** 双传输，一键导入标准 `mcp.json`（Cursor / Windsurf / Claude Code 无缝迁入）；与三态能力包深度融合，默认 `清单` 仅占 1 行索引省 95% Token，并支持 `$XYZ_SECRET_*` 保险箱零明文密钥注入。
- **零迁移项目规则引擎 (`project_rules.rs`)**：自动扫描并兼容仓库内已有的 `AGENTS.md`、`CLAUDE.md`、`.cursorrules`、`.windsurfrules`、`.clinerules`、`.cursor/rules/*.mdc` 与 `.xyzcode/rules/*.md`；纯 Rust 实现 `**/*` Glob 路径精准按需触发 + Token 预算仪表盘。
- **并行 Worktree 生产闭环 (`worktree_env.rs`)**：创建 Worktree 时自动按 `.worktreeinclude` 注入 gitignored `.env` / 本地配置；确定性端口防撞车分配器（`XYZ_SLOT`, `XYZ_PORT_OFFSET`, `PORT`, `VITE_PORT`, `APP_PORT`）；`All Changes` 顶栏一键生成含单测与成本证据的 **PR 摘要 / 调用 `gh pr create`**。
- **Diff 手术刀块级审阅 (`git.rs` + `views/diff.rs`)**：每个 `@@ ... @@` Hunk 头部内置 **`✓ 暂存块`** (`git apply --cached`)、**`↩ 撤销块`** (`git apply -R`) 与 **`💬 旁问`**（直发 `/side` 零污染抽屉解读风险），精细保留好改动、外科切除坏漂移。

### P1 & P2 生产力放大器与护城河
- **自定义专业 Role Modes + Boomerang 接力棒 (`modes.rs`)**：内置 **Code / Architect / Debug / Review / TDD** 五大模式及自定义模式；`Architect` 硬锁仅允许编辑 `*.md/docs/**` 且禁跑 Shell，`Review` 严格只读 0 写入；一键启动 **`Arch → Code → Review` / `Debug → Code → Review` / `TDD → Code → Review`** Boomerang 接力流水线。
- **Warp 级 Block 块状终端 (`views/chat.rs`)**：每条命令独立成折叠卡片（耗时 ms / 退出码胶囊 / Worktree 防撞车端口徽章），附带 **`▶ 重跑`** · **`复制`** · **`✨ AI 排障`**（失败块自动高亮，直发 `/side` 定位根因）· **`存银行`**。
- **多模型同题赛马 Arena (`arena.rs`)**：`Ctrl+K` 一键开启 **⚔️ 双模型赛马**，在 2 个隔离 Worktree 中并发派出 Model A 与 Model B，在拍板台并排对比改动行数、状态与真实 `τ` 成本，一键 **「🏆 采纳胜者并自动清理另一分支」** 并沉淀本仓模型排行榜。
- **纯 Rust 零依赖 RepoMap 骨架索引 + 悬浮蛋桌面微入口 (`repo_map.rs` + `floating_pet.rs`)**：无 Tree-sitter/C 依赖提取多语言公有符号并压成 <1.5k Token 骨架图一键挂载；桌面右下角悬浮蛋新增 **`⚡ 速问/审批`** 微抽屉，不切主窗口即可直接在桌面上 **一键审批 L2 拍板卡** 或 **`/side` 零污染速问**！

---

## 核心特性总览

### 1. 晴空瓷白 & 星夜冰川双主题 + 新西兰草原自适应徽标
- **双主题无缝切换**：默认 **「晴空瓷白 · Glacier Porcelain & Seafoam Mint」** 与 **「星夜冰川 · Midnight Slate & Seafoam Mint」**，左上角品牌徽标随深浅主题自动切换 **V07（鼠尾草晴岚）↔ V10（翡翠深谷双芒）**。
- **4 栏极简工作台**：44px 矢量 App Rail · 234px 项目与 Worktree 边栏 · 可拖拽 `常驻管家 / 原生终端 ↔ 语法着色 All Changes Diff` 分屏 · 248px 右侧检查器（Git 变更 / 文件与隐式快照 / 终端 / FTS5 跨月记忆）。
- **零打断多流交互**：
  - **`/side`（`/btw`）零污染旁白抽屉**：主线跑长任务时随时旁问速查，绝不污染主会话与归档。
  - **运行中 `Steer` 插话纠偏**：不中止当前任务，在下一个工具步边界无缝注入修正指令。
  - **`/new-part` 清爽换节**：折叠旧窗噪音，完整保留 FTS5 跨月原文、70/30 账本与上下文银行。

### 2. 上下文银行 · 预言机 · 独立消息提醒中心
- **上下文银行 (`Ctrl+8`)**：跨会话 `#快捷词` 秒调、**`{{变量名}}` 动态模板插槽**、0-Token **`抽丝剥茧提纯`**、**一键从主会话提纯入库**、跨会话 ≥3 次高频习惯自动捕获、ROI 省量统计与团队 `JSON` 导入/导出。
- **任务预言机与提前出招 (`Ctrl+2`)**：**派单前 0-Token 草案预言**（`ETA P50–P90` / 消耗 `τ` / 一次通过率 / 风险归因，内置于拍板台与 `Ctrl+K` 派单弹窗）、EWMA 自校准、`Step +1/+2` 条件闸门连招（绿灯连招 / 失败兜底 / 暂存草稿）与 **3 套一键多步连招模板**。
- **独立消息提醒中心 (`Ctrl+6`)**：事件订阅路由（L2 拍板 / 完工 / 高危拦截 / 预算与超时预警）、**跨夜免打扰时段（支持高危红线穿透）**、站内实时收件箱（未读红点与送达回执）、原生 OS 桌面弹窗与 **14 个开放渠道**（飞书 / 企微 / 钉钉 / QQ 官方双向 / QQ OneBot / Telegram / Discord / Slack / Bark / Server酱 / PushPlus / ntfy / 邮件 / 自定义 HMAC Webhook）。

### 3. 10 大手工釉艺典藏数码蛋 · 240 种形态 · 桌面右下角悬浮电子宠物
- **10 大收藏级手工瓷釉数码蛋**：曜金熔纹瓷、冰川霜青瓷、银蕨苔釉陶、星轨曜石瓷、金缮玄铁瓷、雷丝琉璃瓷、海沫青瓷鳞、磐岩琥珀陶、月影墨玉瓷、晨曦象牙瓷，配新西兰高地晨雾 / 米尔福德暮色草原展台与动态金缮发光裂纹。
- **桌面右下角可关闭悬浮电子宠物**：支持 **「桌面置顶透明悬浮（切软件常伴）/ 窗内右下角 / 关闭悬浮」** 三档自由切换，支持拖拽、点击轻抚（+2 XP）、一键破壳孵化、右上角 `×` 随时关闭。
- **13 态物理微动语言 + 3 档动作节奏 (`安静 / 正常 / 活泼`)** + **240 种 8 阶进化图鉴**、12 条秘密奇遇配方、3 宠牧场 & 异色繁育、Git 提交投喂、零 Token 小黄鸭排错、25 分钟免打扰陪读专注钟与离线联展码。

### 4. 安全保险箱 · 能力包三态 · 本地统一 API/MCP 网关与远端配对 (`Ctrl+9`)
- **能力包三态按需加载 (`常驻 / 清单 / 关`)**：清单模式每包仅占 1 行索引，按需 `use_pack` / `drop_pack` 动态挂载，系统提示词大幅瘦身。
- **加密秘密保险箱 (`secrets.vault`)**：PBKDF2-HMAC-SHA256 + Encrypt-then-MAC 落盘加密；Shell 仅静态解析并注入命令中显式引用的 `$XYZ_SECRET_*`，输出自动脱敏；存储隐私护栏硬拦截 AI 访问敏感状态文件。
- **防记忆投毒与 14 天防复活锁**：外部不可信输入标记 `external_untrusted` 严禁直写永久记忆；已删规范进入 14 天防复活墓碑。
- **桌面接管顶栏与敏感应用硬屏蔽**：硬屏蔽密码管理器、系统安全中心、注册表等窗口，接管时顶部常驻高可见暂停横幅。
- **本地统一 API & MCP 网关（`127.0.0.1:17830`，默认关闭）**：强制拒绝 `Origin` 跨站头、SHA-256 哈希作用域令牌、`/v1/*` + `/mcp` (JSON-RPC 2.0) + `/compat/openai/v1/*` + **P2 6 位配对码 HMAC-SHA256 远端审批桥**。

### 5. 7 大工程金矿 & 存算分离五件套
- 既有测试防作弊硬锁（`#10`）、契约越界机检（`#01`）、三大诚实出口与停滞熔断、人机双轨 ACI 压缩、16 故障三层归因、规则防腐体检与 L5 自进化、`Cost/Pass` 真实 ROI；
- `F1` 原子分叉（Turn + Worktree）、`F2` 暂停漂移双语义继续、`F3` 显式 L0–L3 算力档位、`F4` 存算分离遥测、`F5` 隐式检查点扁平 GC。

---

## 快速构建与常用命令

```powershell
# 运行全部 44 项核心单元测试与回环 E2E 测试
cargo test --workspace

# 编译单文件原生 Release 二进制（0 非 Rust 源码文件）
cargo build --release --workspace

# 启动 XyzCode 原生 GPU 桌面工作台
.\target\release\xyzcode-studio.exe

# XyzCode v2.0 纯 Rust CLI 常用指令
.\target\release\xyzcode.exe status
.\target\release\xyzcode.exe mcp-client list
.\target\release\xyzcode.exe rules
.\target\release\xyzcode.exe role architect
.\target\release\xyzcode.exe repomap
.\target\release\xyzcode.exe pr-draft
.\target\release\xyzcode.exe arena
.\target\release\xyzcode.exe draft-oracle "重构并发调度器并补全单测"
.\target\release\xyzcode.exe pet-float desktop
```

---

## 开源协议与致谢

本项目采用 **MIT + NO CLAUDE License (`MITNC-1.0`)**（详见 [LICENSE](./LICENSE)）。

特别致谢以下前瞻研究与优秀开源作品的启发：
- **MiniMax** 与 **ShiJie Xie（`@Shijie_MiniMax`）** — 注意力引擎与多会话架构启发
- **`@dotey`** — 独立 AI 工作台产品形态洞见
- **`@akarixbt`** — *Harness, Loop and Graph* 三层诊断模型与 16 故障体系
- **Max Xu（`@maxxu33`，Manus Agent Infra）** — 存算分离（Durable FS × On-Demand OS）与双语义继续思想
- **ZCode (`zai-org/ZCode`)**、**T3 Code (`pingdotgg/t3code`)**、**Orca (`stablyai/orca`)** 与 **DS-Bot (`Fei-Craft/DS-Bot`)**
