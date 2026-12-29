//! Core operational CLI subcommand handlers (workspace, status, doctor, chat/run,
//! profession, mode, models, git/worktree, rules/repomap/pr-draft/role/arena & selftest).

use crate::cli_common::{
    check_subcmd_help, fail_err, fail_usage, parse_positive_u32, parse_positive_usize,
    require_joined, require_non_empty, resolve_existing_dir,
};
use anyhow::Result;
use focusdeck_core::agent::discover_cli_drivers;
use focusdeck_core::git::{create_named_worktree, git_commit_all, list_git_worktrees};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::professions::all_professions;
use focusdeck_core::tools::{
    browser::{find_local_chromium, run_browser_fetch, run_browser_inspect},
    desktop::{run_desktop_action, run_desktop_clipboard, run_desktop_screenshot, run_desktop_windows},
    execute_sandboxed_shell_with_timeout, load_image_attachment,
};
use focusdeck_core::types::{InteractionMode, COORDINATOR_SESSION_ID};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

pub fn handle_status(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode status") {
        return;
    }
    let tasks = orch.store.list_tasks();
    let active = tasks.iter().filter(|t| t.status.is_active()).count();
    let unread_l2 = orch.store.list_outbox(true).len();
    let roi = orch.compute_roi();
    let tel = orch.get_decoupled_telemetry();
    let spec = orch.default_compute_spec();
    println!("XyzCode (Pure Rust v{} · MIT)", env!("CARGO_PKG_VERSION"));
    println!("工作区: {}", orch.workspace_dir().display());
    println!(
        "模式: {:?} | 职业包: {} | 默认算力: {}",
        orch.mode(),
        orch.profession_id(),
        spec.profile.label()
    );
    println!(
        "活跃 Worker: {} | 待拍板 L2: {} | 总任务: {}",
        active,
        unread_l2,
        tasks.len()
    );
    println!(
        "真实 ROI: 一次通过率 {}% | 单次成功成本 {} τ | 浪费率 {}% | ACI 节省 {} chars",
        roi.first_pass_rate_pct, roi.avg_tau_per_accepted, roi.waste_ratio_pct, roi.aci_chars_saved
    );
    println!(
        "存算分离遥测: FS-Direct 零进程占比 {}% ({}/{}) | Attach {}ms | Handoff {}ms",
        tel.fs_direct_ratio_pct,
        tel.fs_direct_calls,
        tel.fs_direct_calls + tel.compute_exec_calls,
        tel.avg_attach_ms,
        tel.avg_handoff_ms
    );
}

pub fn handle_workspace(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode workspace [show | set <dir>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("show") => {
            println!("当前工作区: {}", orch.workspace_dir().display());
            let recent = orch.recent_workspaces();
            if recent.len() > 1 {
                println!("最近工作区:");
                for w in recent {
                    println!("- {}", w);
                }
            }
            Ok(())
        }
        Some("set") => {
            let raw = require_non_empty(args.get(2), "用法: xyzcode workspace set <dir>");
            let abs = resolve_existing_dir(Path::new(raw)).unwrap_or_else(|e| fail_usage(&e));
            orch.set_workspace_dir(&abs)?;
            println!("已切换工作区至: {}", abs.display());
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 workspace 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_profession(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode profession [list | set <id>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            let cur = orch.resolved_profession();
            println!("当前职业包: {} ({}) — {}", cur.id, cur.name, cur.tagline);
            println!("内置职业包 ({} 个):", all_professions().len());
            for p in all_professions() {
                let mark = if p.id == cur.id { "*" } else { " " };
                println!(" {} {:22} | {} — {}", mark, p.id, p.name, p.tagline);
            }
            let customs = orch.list_custom_professions();
            if !customs.is_empty() {
                println!("自定义职业包 ({} 个):", customs.len());
                for c in customs {
                    let mark = if c.id == cur.id { "*" } else { " " };
                    println!(" {} {:22} | {} — {}", mark, c.id, c.name, c.tagline);
                }
            }
            Ok(())
        }
        Some("set") => {
            let target = require_non_empty(args.get(2), "用法: xyzcode profession set <id>");
            let customs = orch.list_custom_professions();
            let exists = all_professions().iter().any(|p| p.id == target)
                || customs.iter().any(|c| c.id == target);
            if !exists {
                fail_usage(&format!(
                    "未知职业包 `{}`（请运行 `xyzcode profession list` 查看可用 ID）",
                    target
                ));
            }
            let res = orch.switch_profession_with_mind_graph(target)?;
            println!("已切换职业包: {} ({}) — {}", res.id, res.name, res.tagline);
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 profession 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_mode(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode mode [status | steward | direct]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            println!("当前交互模式: {:?} (可选: steward | direct)", orch.mode());
            Ok(())
        }
        Some("steward") => {
            orch.set_mode(InteractionMode::Steward)?;
            println!("已切换交互模式: Steward (管家多任务并发编排)");
            Ok(())
        }
        Some("direct") => {
            orch.set_mode(InteractionMode::Direct)?;
            println!("已切换交互模式: Direct (单线直连专注执行)");
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知模式 `{}`\n{}", other, USAGE)),
    }
}

pub async fn handle_chat(orch: &Arc<FocusOrchestrator>, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode chat <你的指令>";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    let text = require_joined(&args[1..], USAGE);
    let reply = orch.send_chat(&text, None, None).await?;
    println!("[{}] {}", reply.model_label.unwrap_or_default(), reply.content);
    Ok(())
}

pub async fn handle_run(orch: &Arc<FocusOrchestrator>, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode run [--json] <单轮任务指令>";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    let mut json_mode = false;
    let mut prompt_parts = Vec::new();
    for a in &args[1..] {
        if a == "--json" {
            json_mode = true;
        } else {
            prompt_parts.push(a.as_str());
        }
    }
    let prompt = prompt_parts.join(" ");
    if prompt.trim().is_empty() {
        fail_usage(USAGE);
    }
    match orch.send_chat(&prompt, None, None).await {
        Ok(reply) => {
            let (_, branch, diffs) = focusdeck_core::git::get_workspace_diff(&orch.workspace_dir());
            if json_mode {
                let out = json!({
                    "ok": true,
                    "exit_code": 0,
                    "workspace": orch.workspace_dir().to_string_lossy(),
                    "branch": branch,
                    "model": reply.model_label,
                    "turn": reply.turn,
                    "content": reply.content,
                    "reasoning_summary": reply.reasoning_summary,
                    "plan_steps": reply.plan_steps,
                    "artifacts": reply.artifacts,
                    "turn_metrics": reply.turn_metrics,
                    "tool_calls": reply.tool_calls.len(),
                    "changed_files": diffs.iter().map(|d| d.path.clone()).collect::<Vec<_>>()
                });
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("{}", reply.content);
            }
            Ok(())
        }
        Err(e) => {
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": false,
                        "exit_code": 1,
                        "error": e.to_string()
                    }))?
                );
            } else {
                eprintln!("执行失败: {}", e);
            }
            std::process::exit(1);
        }
    }
}

pub async fn handle_side(orch: &Arc<FocusOrchestrator>, args: &[String]) {
    const USAGE: &str = "用法: xyzcode side <零污染临时旁问>";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let q = require_joined(&args[1..], USAGE);
    let ans = orch.ask_side_question_sync_fallback(&q).await;
    println!("{}", ans);
}

pub fn handle_new_part(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    if check_subcmd_help(args, "用法: xyzcode new-part [title]") {
        return Ok(());
    }
    let title = args[1..].join(" ");
    let opt = if title.trim().is_empty() { None } else { Some(title.as_str()) };
    println!("{}", orch.start_new_conversation_part(opt)?);
    Ok(())
}

pub fn handle_recall(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode recall <关键词查询>";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let q = require_joined(&args[1..], USAGE);
    let hits = orch.store.search_recall(&q, Some(COORDINATOR_SESSION_ID), 2);
    if hits.is_empty() {
        println!("未检索到匹配「{}」的历史原文。", q);
    } else {
        for h in hits {
            println!("--- Turn #{} ({}) ---\n{}\n", h.turn, h.role, h.snippet);
        }
    }
}

pub fn handle_doctor(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode doctor") {
        return;
    }
    let cwd = orch.workspace_dir();
    let wts = list_git_worktrees(&cwd);
    let provs = orch.store.list_providers();
    let drivers = discover_cli_drivers();
    let installed_clis = drivers.iter().filter(|d| d.installed).count();
    let decay = orch.run_decay_audit();
    let tel = orch.get_decoupled_telemetry();
    let ckpts = orch.store.list_checkpoints(None);
    let meta = orch.ensure_active_memory_bank();
    let mem_units = orch.store.list_memory_units(&meta.bank_id, 500).len();
    let pages = orch.store.list_living_pages(&meta.bank_id).len();
    let last_rev = orch.latest_review_session();
    let (gh_ok, gh_src, _) = orch.github_token_status();
    let gh_snap = orch.latest_github_radar_snapshot();
    println!("=== XyzCode 全链路健康体检 (Pure Rust v{}) ===", env!("CARGO_PKG_VERSION"));
    println!("[OK] 工作区: {} (Git Worktrees: {})", cwd.display(), wts.len());
    println!("[{}] BYOK 模型提供商: {} 个已配置", if provs.is_empty() { "WARN" } else { "OK" }, provs.len());
    println!("[OK] 本机外部 CLI 驱动: {} / {} 已就绪", installed_clis, drivers.len());
    println!("[{}] 规则防腐减法体检: {} 条待精简规则", if decay.is_empty() { "OK" } else { "WARN" }, decay.len());
    println!("[OK] 认识论记忆大脑: {} 条记忆 · {} 张活体知识页 ({})", mem_units, pages, meta.bank_id);
    println!(
        "[OK] 确定性混合审阅: {}",
        last_rev
            .map(|r| format!("最近 {} · {} 分组 / {} 发现", r.id, r.groups.len(), r.findings.len()))
            .unwrap_or_else(|| "尚未运行（可执行 `xyzcode review`）".into())
    );
    println!(
        "[{}] GitHub 防漏雷达: {} ({}) · {}",
        if gh_ok { "OK" } else { "INFO" },
        if gh_ok { "凭证已就绪" } else { "未配置凭证" },
        gh_src,
        gh_snap
            .map(|s| format!("P0 {} / P1 {} / 智能降噪 {}", s.p0_count, s.p1_count, s.muted_count))
            .unwrap_or_else(|| "尚未扫描（`xyzcode github sync`）".into())
    );
    println!("[OK] 隐式检查点总数: {} (其中钉选 {} 枚)", ckpts.len(), ckpts.iter().filter(|c| c.pinned).count());
    println!("[OK] 存算分离遥测: FS-Direct {}% | Attach {}ms | Handoff {}ms", tel.fs_direct_ratio_pct, tel.avg_attach_ms, tel.avg_handoff_ms);
}

pub fn handle_models(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode models [list | import-env]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            let provs = orch.store.list_providers();
            println!("当前推理档位: {}", orch.reasoning_effort().label());
            if provs.is_empty() {
                println!("尚未配置 BYOK 模型提供商（可运行 GUI 填入 Key，或配置环境变量后执行 `xyzcode models import-env`）。");
            } else {
                for p in provs {
                    println!(
                        "- [{}] {} | 旗舰: {} | 轻量: {} | Key: {} | {}",
                        if p.is_default { "主力" } else { "备用" },
                        p.name,
                        p.default_model,
                        p.fast_model,
                        p.masked_key(),
                        p.base_url
                    );
                }
            }
            Ok(())
        }
        Some("import-env") => {
            let imported = orch.import_env_providers()?;
            if imported.is_empty() {
                println!("未检测到可导入的新环境变量提供商（支持 OPENAI_API_KEY / DEEPSEEK_API_KEY / ANTHROPIC_API_KEY 等）。");
            } else {
                println!("已从环境变量导入 {} 个提供商: {}", imported.len(), imported.join(", "));
            }
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 models 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_drivers(args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode drivers") {
        return;
    }
    for d in discover_cli_drivers() {
        println!(
            "- {:24} [{}] {}",
            d.name,
            if d.installed { "已就绪" } else { "未安装" },
            d.resolved_path.unwrap_or_default()
        );
    }
}

pub fn handle_telemetry(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode telemetry") {
        return;
    }
    let tel = orch.get_decoupled_telemetry();
    println!("存算分离双北极星遥测 (Durable FS × On-Demand OS):");
    println!("- FS-Direct 零进程直连调用: {} 次 (占比 {}%)", tel.fs_direct_calls, tel.fs_direct_ratio_pct);
    println!("- Compute 按需附着执行:     {} 次", tel.compute_exec_calls);
    println!("- 平均附着延迟 (Attach):    {} ms (最近 {} ms)", tel.avg_attach_ms, tel.last_attach_ms);
    println!("- 平均交接延迟 (Handoff):   {} ms (最近 {} ms)", tel.avg_handoff_ms, tel.last_handoff_ms);
}

pub fn handle_decay(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode decay") {
        return;
    }
    let items = orch.run_decay_audit();
    if items.is_empty() {
        println!("规则防腐体检通过：当前无过期/零命中冗余自然语言规则。");
    } else {
        println!("发现 {} 条建议精简或升格的腐化规则：", items.len());
        for it in items {
            println!("- [{} · {}天 · 命中{}次] {} -> {}", it.target_kind, it.age_days, it.hit_count, it.label, it.recommendation);
        }
    }
}

pub fn handle_evolve(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode evolve") {
        return;
    }
    match orch.trigger_l5_evolution() {
        Some(p) => {
            println!("已生成 L5 自进化提案并推入 L2 人工拍板队列：");
            println!("标题: {}", p.title);
            println!("层级: {} | 故障 #{} (出现 {} 次)", p.pyramid_level, p.top_failure_code, p.occurrence_count);
            println!("建议动作: {}", p.suggested_action);
        }
        None => println!("当前无足够失败 Trace 生成新的 L5 改进提案。"),
    }
}

pub fn handle_digest(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode digest") {
        return;
    }
    println!("{}", orch.generate_zero_token_digest());
}

pub fn handle_fork(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode fork <turn_number>";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let raw = require_non_empty(args.get(1), USAGE);
    let turn = parse_positive_u32(raw, "回合编号").unwrap_or_else(|e| fail_usage(&e));
    match orch.atomic_fork_at_turn(turn) {
        Ok(res) => println!("{}", res.summary),
        Err(e) => fail_err(&format!("原子分叉失败: {}", e)),
    }
}

pub fn handle_gc_checkpoints(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode gc-checkpoints [keep_count]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let keep = match args.get(1) {
        Some(raw) => parse_positive_usize(raw, "保留数量").unwrap_or_else(|e| fail_usage(&e)),
        None => 12,
    };
    let rpt = orch.run_checkpoint_flat_gc(keep, true);
    println!("{}", rpt.summary);
}

pub fn handle_worktrees(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode worktrees") {
        return;
    }
    let wts = list_git_worktrees(&orch.workspace_dir());
    if wts.is_empty() {
        println!("当前工作区不是 Git 仓库或无活跃 Worktree。");
    } else {
        for wt in wts {
            let short_head: String = wt.head.chars().take(7).collect();
            println!(
                "- [{}] {} -> {} ({})",
                if wt.is_primary { "主仓" } else { "隔离" },
                wt.branch,
                wt.path,
                short_head
            );
        }
    }
}

pub fn handle_new_worktree(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode new-worktree <branch_name> [setup_cmd]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let branch = require_non_empty(args.get(1), USAGE);
    let setup = if args.len() > 2 { Some(args[2..].join(" ")) } else { None };
    match create_named_worktree(&orch.workspace_dir(), branch, None, setup.as_deref()) {
        Ok((wt, setup_msg)) => {
            println!("已创建隔离 Worktree: {} ({})", wt.branch, wt.worktree_path);
            if let Some(m) = setup_msg {
                println!("{}", m);
            }
        }
        Err(e) => fail_err(&format!("创建 Worktree 失败: {}", e)),
    }
}

pub fn handle_commit(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode commit <commit_message>";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let msg = require_joined(&args[1..], USAGE);
    match git_commit_all(&orch.workspace_dir(), &msg) {
        Ok(out) => println!("{}", out),
        Err(e) => fail_err(&format!("提交失败: {}", e)),
    }
}

pub fn handle_export_settings(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    if check_subcmd_help(args, "用法: xyzcode export-settings [path]") {
        return Ok(());
    }
    let path = orch.export_portable_settings(args.get(1).map(Path::new))?;
    println!("已导出无密便携配置 (XyzCode Dotfiles 规范): {}", path.display());
    Ok(())
}

pub fn handle_import_settings(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    if check_subcmd_help(args, "用法: xyzcode import-settings [path]") {
        return Ok(());
    }
    let s = orch.import_portable_settings(args.get(1).map(Path::new))?;
    println!("已导入便携配置 v{}（职业包: {} · 推理档位: {}）", s.version, s.profession_id, s.reasoning_effort.label());
    Ok(())
}

pub fn handle_rules(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode rules") {
        return;
    }
    let rep = orch.evaluate_workspace_rules(&[]);
    println!(
        "=== 仓库原生规则引擎 (发现 {} 条 · 激活 {} 条 · ~{} tok / 预算 {} 字) ===",
        rep.discovered.len(),
        rep.active_count,
        rep.estimated_tokens,
        rep.budget_chars
    );
    for r in rep.discovered {
        println!(
            "- [{}|{}] {} ({}) — {} 字",
            if r.active { "激活" } else { "待命" },
            r.trigger.label(),
            r.rel_path,
            r.source_format,
            r.char_count
        );
    }
}

pub fn handle_pr_draft(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode pr-draft") {
        return;
    }
    let draft = orch.generate_workspace_pr_draft();
    println!("# {}\n\n{}", draft.title, draft.body_markdown);
}

pub fn handle_role(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode role [code | architect | debug | review | tdd]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    if let Some(target) = args.get(1) {
        match orch.set_active_role_mode(target) {
            Ok(m) => println!("已切换角色模式：{} ({})", m.name, m.tagline),
            Err(e) => fail_err(&e),
        }
    } else {
        let cur = orch.active_role_mode();
        println!("当前角色模式: {} ({})", cur.name, cur.tagline);
        for m in orch.list_role_modes() {
            println!("- {:10} | {} | shell={} | read_only={} | globs={:?}", m.id, m.name, m.allow_shell, m.read_only, m.write_globs);
        }
    }
}

pub fn handle_arena(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode arena") {
        return;
    }
    let races = orch.list_arena_races();
    let lb = orch.arena_leaderboard();
    println!("=== 多模型同题赛马 Arena ({} 场) ===", races.len());
    for r in races.iter().take(5) {
        println!(
            "- [{}] {} | A: {} vs B: {} | 胜者: {}",
            r.id,
            r.title,
            r.contender_a.model_label,
            r.contender_b.model_label,
            r.winner_slot.as_deref().unwrap_or("待裁定")
        );
    }
    if !lb.is_empty() {
        println!("--- 本仓模型排行榜 ---");
        for st in lb {
            println!("- {} | 胜率 {}% ({}/{}) | 平均 {} τ", st.model_label, st.win_rate_pct(), st.wins, st.races, st.avg_tau());
        }
    }
}

pub fn handle_repomap(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode repomap") {
        return;
    }
    let rm = orch.build_workspace_repo_map();
    println!(
        "=== 纯 Rust RepoMap ({} 扫描 / {} 收录 / {} 符号 / ~{} tok) ===",
        rm.files_scanned, rm.files_included, rm.symbols_extracted, rm.estimated_tokens
    );
    println!("{}", rm.markdown);
}

/// Runs 5-capability self-test strictly inside an isolated temp directory (never touches user workspace!).
pub fn handle_selftest(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    if check_subcmd_help(args, "用法: xyzcode selftest") {
        return Ok(());
    }
    println!("=== XyzCode 五大核心能力生产环境实测 ===");
    let selftest_dir = std::env::temp_dir().join(format!("xyzcode_selftest_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&selftest_dir);
    std::fs::create_dir_all(&selftest_dir)?;

    let provs = orch.store.list_providers();
    let wl = orch.context_waterline();
    println!(
        "[1/5 模型与上下文] BYOK 提供商: {} 个 | 水位: {:.1}% ({}) | 推理档位: {}",
        provs.len(),
        wl.ratio * 100.0,
        wl.zone.label(),
        orch.reasoning_effort().label()
    );

    let tmp_png = selftest_dir.join("selftest_1x1.png");
    let tiny_png: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
        0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
        0x00, 0x90, 0x77, 0x53, 0xDE,
    ];
    let _ = std::fs::write(&tmp_png, tiny_png);
    match load_image_attachment(&tmp_png, Some("selftest.png")) {
        Ok(att) => println!(
            "[2/5 视觉识别链路] PASS ({} · {}x{} · data_uri={} chars)",
            att.mime, att.width, att.height, att.data_uri.len()
        ),
        Err(e) => println!("[2/5 视觉识别链路] FAIL ({})", e),
    }

    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let srv = std::thread::spawn(move || {
        use std::io::{Read, Write};
        for _ in 0..12 {
            let Ok((mut s, _)) = listener.accept() else { break };
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let html = "<!doctype html><html><head><title>XyzCode Live</title></head><body><div id=\"dyn\">init</div><script>document.getElementById('dyn').textContent='JS_OK';</script></body></html>";
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
            let _ = s.write_all(resp.as_bytes());
        }
    });
    let url = format!("http://{}/", addr);
    let f_out = run_browser_fetch(&json!({ "url": url }));
    let chrome = find_local_chromium();
    let d_out = run_browser_inspect(&selftest_dir, &json!({ "url": url, "screenshot": true }));
    println!(
        "[3/5 浏览器操作]   browser_fetch={} | 无头浏览器={} | JS渲染={} | 网页截图={}",
        if f_out.ok && f_out.output_for_model.contains("XyzCode Live") { "PASS" } else { "FAIL" },
        chrome.as_ref().map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string()).unwrap_or_else(|| "未检测到".into()),
        if d_out.ok && d_out.output_for_model.contains("JS_OK") { "PASS(JS_OK)" } else { "WARN" },
        if !d_out.attached_images.is_empty() {
            format!("PASS({}x{})", d_out.attached_images[0].width, d_out.attached_images[0].height)
        } else {
            "SKIP".into()
        }
    );
    drop(srv);

    #[cfg(windows)]
    let (cmd_ok, cmd_sleep) = ("Write-Output 'SHELL_LIVE_OK'", "Start-Sleep -Seconds 8");
    #[cfg(not(windows))]
    let (cmd_ok, cmd_sleep) = ("printf 'SHELL_LIVE_OK\\n'", "sleep 8");
    let sh_ok = execute_sandboxed_shell_with_timeout(&selftest_dir, cmd_ok, true, 10);
    let sh_blk = execute_sandboxed_shell_with_timeout(&selftest_dir, "rm -rf /", true, 5);
    let sh_to = execute_sandboxed_shell_with_timeout(&selftest_dir, cmd_sleep, true, 1);
    println!(
        "[4/5 命令操作]     沙盒执行={} | 高危红线拦截={} | 超时强杀={}",
        if sh_ok.ok && sh_ok.raw_output_for_human.contains("SHELL_LIVE_OK") { "PASS" } else { "FAIL" },
        if sh_blk.blocked_high_stakes.is_some() { "PASS" } else { "FAIL" },
        if !sh_to.ok && sh_to.summary.contains("超时强杀") { "PASS(1s)" } else { "FAIL" }
    );

    let win_out = run_desktop_windows();
    let clip_out = run_desktop_clipboard(&json!({ "action": "read" }));
    let scr_out = run_desktop_screenshot(&selftest_dir, &json!({ "filename": "selftest_screen.png" }));
    let act_dry = run_desktop_action(&json!({ "action": "click", "x": 100, "y": 100, "dry_run": true }), true);
    let act_blk = run_desktop_action(&json!({ "action": "hotkey", "keys": "Alt+F4" }), true);
    println!(
        "[5/5 电脑桌面操作] 窗口枚举={}({}) | 剪贴板={} | 桌面截屏={} | 交互演练={} | 热键红线拦截={}",
        if win_out.ok { "PASS" } else { "FAIL" },
        win_out.summary,
        if clip_out.ok { "PASS" } else { "WARN" },
        if scr_out.ok { scr_out.summary } else { format!("WARN({})", scr_out.output_for_model.chars().take(42).collect::<String>()) },
        if act_dry.ok { "PASS" } else { "FAIL" },
        if act_blk.blocked_high_stakes.is_some() { "PASS" } else { "FAIL" }
    );
    let _ = std::fs::remove_dir_all(&selftest_dir);
    Ok(())
}
