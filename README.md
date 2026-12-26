# FocusDeck Studio (100% Pure Rust · Orca Edition)

> **零 Electron · 零 Node · 零 JS/TS/HTML/CSS** — 单文件原生 GPU 桌面专注工作台（`~9.6 MB`），专为多并发 AI Agent 工程协作打造。

## 核心亮点

### 1. 1:1 对齐 Orca 极简中性炭灰 4 栏架构
- **44px 极简 App Rail** + **234px `Agents & Projects` 侧栏**（支持实时多项目切换、自动发现全部 Git Worktree 与一键清理）
- **悬浮圆角双栏可拖拽分屏画布**：
  - 左窗格支持 **`常驻管家 Chat ↔ >_ 原生终端`** 无缝双切，内置 Orca 招牌底栏输入盒与圆形 `↑` 发送键
  - 右窗格为 **纯 Rust 词法语法着色 `All Changes` 连续 Diff**，点击任意行原地弹出 `Note line N` 悬浮批注直发 Agent
- **248px 右侧检查器**：Git 变更文件列表、项目文件树 & Hidden Git Ref 隐式快照、内嵌终端、SQLite FTS5 跨月原文回查与墓碑
- **全局快捷键**：`Ctrl+K` 派发隔离 Worker · `Ctrl+P` 极速命令面板 · `Ctrl+Enter` 立即发送

### 2. 融合 MiniMax Bunny 注意力引擎 & 7 大逆向工程金矿
- **永久单一连续主线**（无「新建对话」按钮），`0.6E` 热缓软压 + **SQLite WAL & FTS5** 跨月原文永不丢失
- **7 大金矿硬护栏**：既有测试防作弊硬锁（`#10`）、契约越界机检（`#01`）、三大诚实出口与连续 2 轮不降自动 `STALL`（`#08/#09`）、人机双轨 ACI 手术刀日志压缩（`#02`）、16 故障三层归因诊断器、规则防腐减法体检与 L5 人工拍板自进化、4 步结构级打破致命三角（Lethal Trifecta）、单次成功成本 `Cost/Pass` 真实 ROI
- **双引擎热插拔**：内置纯 Rust BYOK（DeepSeek / MiniMax / 智谱 GLM / OpenAI / Gemini / OpenRouter / 硅基流动 / Ollama）+ 统管本机外部 CLI（`dsh` / `codex` / `gemini` / `opencode`）
- **14 现实职业场景包** + **14 渠道提醒与原生 OS 桌面弹窗**

### 3. 存算分离五件套（Durable FS × On-Demand OS）
- **F1 · 原子级对话 + 文件分叉 (`Atomic Turn+FS Fork`)**：一键同步分叉历史 Turn 对话、70/30 账本与对应 `W@Turn#N` 隔离 Worktree
- **F2 · 暂停漂移哨兵 & 双语义继续 (`Drift Guard`)**：暂停期间主干发生外部改动（`W@v1 → W@v2`）时，L2 拍板卡提供「**隔离分支续跑 (`W@v1`)**」与「**重接最新主干 (`W@v2`)**」双诚实入口
- **F3 · 显式 4 档算力附着 (`ComputeProfile`)**：`L0 FS-Direct（零进程）` / `L1 本机 Shell` / `L2 Worktree 隔离` / `L3 远端 SSH·GPU`，绝不隐式猜路由
- **F4 · 双北极星遥测**：实时监控 `FS-Direct 省算率`、`Attach 附着延迟 (ms)` 与 `Handoff 交接延迟 (ms)`
- **F5 · 隐式检查点扁平 GC (`Checkpoint Flat GC`)**：支持里程碑钉选（`★`）与一键清理过期隐式快照并触发 `git gc --auto`

---

## 快速构建与运行

```powershell
# 运行全部 11 项核心集成测试
cargo test --workspace

# 编译原生 Release 二进制
cargo build --release --workspace

# 启动 GPU 原生桌面工作台 (~9.6 MB)
.\target\release\focusdeck-studio.exe

# 使用纯 Rust CLI (Orca CLI Parity)
.\target\release\focusdeck.exe status
.\target\release\focusdeck.exe telemetry
.\target\release\focusdeck.exe fork 1
.\target\release\focusdeck.exe gc-checkpoints 12
.\target\release\focusdeck.exe decay
.\target\release\focusdeck.exe digest
```

---

## 开源协议与致谢

本项目采用 **MIT + NO CLAUDE License (`MITNC-1.0`)**（详见 [LICENSE](./LICENSE)）。

特别致谢以下前瞻研究与优秀开源作品的启发：
- **MiniMax** 与 **ShiJie Xie（`@Shijie_MiniMax`）** — 注意力引擎与多会话架构启发
- **`@dotey`** — 独立 AI 工作台产品形态洞见
- **`@akarixbt`** — *Harness, Loop and Graph* 三层诊断模型与 16 故障体系
- **Max Xu（`@maxxu33`，Manus Agent Infra）** — 存算分离（Durable FS × On-Demand OS）与双语义继续思想
- **ZCode (`zai-org/ZCode`)**、**T3 Code (`pingdotgg/t3code`)** 与 **Orca (`stablyai/orca`)**
