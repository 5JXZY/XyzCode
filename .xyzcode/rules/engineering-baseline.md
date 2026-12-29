---
description: XyzCode Anti-Spaghetti Engineering & Refactoring Baseline (Subtraction > Addition)
alwaysApply: true
---

# XyzCode 开发基准：防屎山代码与可持续优化准则

本仓库以「**先审旧、再优化、后增新；减法优于堆叠**」作为最高工程基准，所有功能开发与迭代必须遵守以下 6 条硬标准：

## 1. 审旧先于增新（Audit Before Adding）
- 新增任何功能前，必须先排查已有模块是否具备可复用能力、相似 UI 控件或重复状态。
- 严禁“只懂往后追加代码、不回头整理旧代码”；同一功能域不允许并存两套实现。

## 2. 减法优先与零复制粘贴（DRY & Subtraction）
- 相同样式的按钮、弹层边框、卡片、CLI 路由模板出现 **≥ 3 次**，必须立即抽成共享 helper（如 `composer_quiet_pill`、`composer_popover_frame`、`build_upgrade_suggestion`）。
- 每次迭代主动删除死状态、死分支与冗余包装，追求“功能更强、复杂度更低”。

## 3. 禁止上帝函数与单文件膨胀（No God Functions）
- 单个生产函数目标 **≤ 150 行**；超过 **250 行** 必须按职责拆分为语义清晰的子方法或同级模块（如 `cmd_pet.rs` / `cmd_plugin.rs` / `cmd_knowledge.rs`、`chat_composer.rs` 分段渲染）。
- 弹层、互斥状态必须走统一调度入口（如 `open_exclusive_composer_popover`），禁止散落手写多组布尔开关。

## 4. 生产代码零隐患铁律（Zero Runtime Landmines）
- 非测试生产代码严禁无兜底 `.unwrap()` / `panic!()`（静态常量正则 `OnceLock<Regex>` 除外）；字符串切片严格按 UTF-8 字符边界处理。
- 跨职业 / 跨模式切换时，所有依赖当前职业或模式的 UI 选中 ID 必须自动清洗（`retain(...)`），杜绝幽灵计数与空插入。
- 截图、Demo、自检钩子（如 `FOCUSDECK_SNAPSHOT_*`）必须使用独立临时沙盒库，严禁污染用户真实数据库。

## 5. 纯 Rust 原创与零第三方残留
- 保持 100% 纯 Rust 原创实现（`NON_RUST_CODE_FILES=0`、`RESIDUE_COUNT=0`），所有版权与文案归属 XyzCode。

## 6. 全链路实测闭环（Runtime Verification Mandatory）
- 每次交付必须完成三项实证：
  1. `cargo test --workspace` 全量通过且 **0 编译警告**；
  2. 真实 CLI 子命令（`xyzcode doctor / rules / vocab / plugin / pet / lens / memory`）现场运行验证；
  3. 涉及 UI 改动时必须实拍浅/深主题 GPU 截图并逐像素核查无遮挡、无溢出、无错位。
