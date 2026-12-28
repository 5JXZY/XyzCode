//! XyzCode First-Class Pure-Rust CLI (`xyzcode` — XyzCode CLI Parity!).
//!
//! Commands:
//!   xyzcode status            - Show workspace, mode, active tasks, L2 queue & Real ROI
//!   xyzcode chat <message>    - Send a message on the permanent continuous Steward/Direct thread
//!   xyzcode recall <query>    - Search SQLite FTS5 verbatim history across months
//!   xyzcode decay             - Run Harness Decay Subtraction Audit (Goldmine #5)
//!   xyzcode evolve            - Run L5 Self-Harness Proposal from execution traces
//!   xyzcode digest            - Generate 0-Token Markdown Work Digest
//!   xyzcode drivers           - Detect installed local external CLIs (dsh/codex/gemini/opencode)

use anyhow::Result;
use focusdeck_core::agent::discover_cli_drivers;
use focusdeck_core::capabilities::PackMode;
use focusdeck_core::companion::FloatingPetMode;
use focusdeck_core::context_bank::{distill_context_l0, BankCategory};
use focusdeck_core::git::{create_named_worktree, git_commit_all, list_git_worktrees};
use focusdeck_core::local_gateway::{
    create_scoped_api_token, generate_remote_pairing_code, list_api_tokens, list_paired_devices,
    revoke_api_token, revoke_paired_device, DEFAULT_GATEWAY_PORT,
};
use focusdeck_core::notify::NotifyEventKind;
use focusdeck_core::oracle::{format_eta_range, MoveCondition, MoveStatus};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::tools::{
    browser::{find_local_chromium, run_browser_fetch, run_browser_inspect},
    desktop::{run_desktop_action, run_desktop_clipboard, run_desktop_screenshot, run_desktop_windows},
    execute_sandboxed_shell_with_timeout, load_image_attachment,
};
use focusdeck_core::types::COORDINATOR_SESSION_ID;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    if matches!(cmd, "--version" | "-V" | "version") {
        println!("xyzcode v{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let print_help = || {
        println!("XyzCode CLI (100% Pure Rust v{})", env!("CARGO_PKG_VERSION"));
        println!("子命令: status | doctor | run [--json] <prompt> | chat <msg> | side <q> | new-part [title] | recall <query>");
        println!("        bank [list|search|add|distill|pack|dedup|export|import] | bank-stats");
        println!("        memory [status|retain|recall|reflect|retract|restore|pages|sync|archeology|export|import|connect <agent>]");
        println!("        review [workspace|compare|estimate|delegate|scan [dir]]");
        println!("        github [status|token <pat>|watch <owner/repo>|unwatch <owner/repo>|sync [--notify]|list [p0|p1|all|muted]|snooze <repo#n> [24h|7d]|mute <repo#n>|unmute <repo#n>|demo]");
        println!("        oracle [status|compare <prompt>|pack <target> [title]] | queue <target> <on_success|on_fail|hold> <cmd> | draft-oracle <prompt>");
        println!("        pet [status|adopt <family> [name]|hatch|dex|chest|code|jogress|feed-git|duck|visitor|skills|card|motto|badges|quiz] | pet-float [desktop|window|off]");
        println!("        selftest | mcp-client [list|import|probe] | rules | pr-draft | role [code|architect|debug|review|tdd] | arena | repomap");
        println!("        notify [inbox|policy|test] | wellness [status|break|snooze <min>|mute] | lens [list|set <id>|base <id>|clear|handbook|sync]");
        println!("        plugin [catalog [q]|list|audit <id-or-src>|install <id-or-src> [--allow-unreviewed] [--sandbox]|toggle <id>|remove <id>]");
        println!("        pack [list|set] | vault [status|set|list] | gateway [start|token|tokens|revoke] | pair [code|list|revoke]");
        println!("        models | drivers | worktrees | new-worktree <branch> [setup] | commit <msg> | decay | evolve | digest | telemetry | fork <turn> | gc-checkpoints [keep]");
    };
    if matches!(cmd, "--help" | "-h" | "help") {
        print_help();
        return Ok(());
    }
    let orch = FocusOrchestrator::open(None, None)?;

    match cmd {
        "status" => {
            let tasks = orch.store.list_tasks();
            let active = tasks.iter().filter(|t| t.status.is_active()).count();
            let unread_l2 = orch.store.list_outbox(true).len();
            let roi = orch.compute_roi();
            let tel = orch.get_decoupled_telemetry();
            let spec = orch.default_compute_spec();
            println!("XyzCode (Pure Rust v{} · MIT)", env!("CARGO_PKG_VERSION"));
            println!("工作区: {}", orch.workspace_dir().display());
            println!("模式: {:?} | 职业包: {} | 默认算力: {}", orch.mode(), orch.profession_id(), spec.profile.label());
            println!("活跃 Worker: {} | 待拍板 L2: {} | 总任务: {}", active, unread_l2, tasks.len());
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
        "chat" => {
            let text = args[1..].join(" ");
            if text.trim().is_empty() {
                eprintln!("用法: xyzcode chat <你的指令>");
                std::process::exit(1);
            }
            let reply = orch.send_chat(&text, None, None).await?;
            println!("[{}] {}", reply.model_label.unwrap_or_default(), reply.content);
        }
        "run" => {
            // XyzCode robustness upgrade: Non-interactive scriptable single-turn execution mode (`xyzcode run [--json] <prompt>`)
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
                eprintln!("用法: xyzcode run [--json] <单轮任务指令>");
                std::process::exit(2);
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
                }
                Err(e) => {
                    if json_mode {
                        println!("{}", serde_json::to_string_pretty(&json!({ "ok": false, "exit_code": 1, "error": e.to_string() }))?);
                    } else {
                        eprintln!("执行失败: {}", e);
                    }
                    std::process::exit(1);
                }
            }
        }
        "recall" => {
            let q = args[1..].join(" ");
            let hits = orch.store.search_recall(&q, Some(COORDINATOR_SESSION_ID), 2);
            if hits.is_empty() {
                println!("未检索到匹配「{}」的历史原文。", q);
            } else {
                for h in hits {
                    println!("--- Turn #{} ({}) ---\n{}\n", h.turn, h.role, h.snippet);
                }
            }
        }
        "decay" => {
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
        "evolve" => {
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
        "digest" => {
            println!("{}", orch.generate_zero_token_digest());
        }
        "drivers" => {
            for d in discover_cli_drivers() {
                println!(
                    "- {:24} [{}] {}",
                    d.name,
                    if d.installed { "已就绪" } else { "未安装" },
                    d.resolved_path.unwrap_or_default()
                );
            }
        }
        "telemetry" => {
            let tel = orch.get_decoupled_telemetry();
            println!("存算分离双北极星遥测 (Durable FS × On-Demand OS):");
            println!("- FS-Direct 零进程直连调用: {} 次 (占比 {}%)", tel.fs_direct_calls, tel.fs_direct_ratio_pct);
            println!("- Compute 按需附着执行:     {} 次", tel.compute_exec_calls);
            println!("- 平均附着延迟 (Attach):    {} ms (最近 {} ms)", tel.avg_attach_ms, tel.last_attach_ms);
            println!("- 平均交接延迟 (Handoff):   {} ms (最近 {} ms)", tel.avg_handoff_ms, tel.last_handoff_ms);
        }
        "fork" => {
            let turn: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            match orch.atomic_fork_at_turn(turn) {
                Ok(res) => println!("{}", res.summary),
                Err(e) => eprintln!("原子分叉失败: {}", e),
            }
        }
        "gc-checkpoints" => {
            let keep: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(12);
            let rpt = orch.run_checkpoint_flat_gc(keep, true);
            println!("{}", rpt.summary);
        }
        "doctor" => {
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
        "models" => {
            let provs = orch.store.list_providers();
            let effort = orch.reasoning_effort();
            println!("当前推理档位: {}", effort.label());
            if provs.is_empty() {
                println!("尚未配置 BYOK 模型提供商（可运行 GUI 填入 Key，或配置 DEEPSEEK_API_KEY 等环境变量后导入）。");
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
        }
        "worktrees" => {
            let wts = list_git_worktrees(&orch.workspace_dir());
            if wts.is_empty() {
                println!("当前工作区不是 Git 仓库或无活跃 Worktree。");
            } else {
                for wt in wts {
                    println!(
                        "- [{}] {} -> {} ({})",
                        if wt.is_primary { "主仓" } else { "隔离" },
                        wt.branch,
                        wt.path,
                        &wt.head[..7.min(wt.head.len())]
                    );
                }
            }
        }
        "new-worktree" => {
            let Some(branch) = args.get(1) else {
                eprintln!("用法: xyzcode new-worktree <branch_name> [setup_cmd]");
                std::process::exit(1);
            };
            let setup = if args.len() > 2 { Some(args[2..].join(" ")) } else { None };
            match create_named_worktree(&orch.workspace_dir(), branch, None, setup.as_deref()) {
                Ok((wt, setup_msg)) => {
                    println!("已创建隔离 Worktree: {} ({})", wt.branch, wt.worktree_path);
                    if let Some(m) = setup_msg {
                        println!("{}", m);
                    }
                }
                Err(e) => {
                    eprintln!("创建 Worktree 失败: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "commit" => {
            let msg = args[1..].join(" ");
            match git_commit_all(&orch.workspace_dir(), &msg) {
                Ok(out) => println!("{}", out),
                Err(e) => {
                    eprintln!("提交失败: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "export-settings" => {
            let path = orch.export_portable_settings(args.get(1).map(std::path::Path::new))?;
            println!("已导出无密便携配置 (XyzCode Dotfiles 规范): {}", path.display());
        }
        "import-settings" => {
            let s = orch.import_portable_settings(args.get(1).map(std::path::Path::new))?;
            println!("已导入便携配置 v{}（职业包: {} · 推理档位: {}）", s.version, s.profession_id, s.reasoning_effort.label());
        }
        "oracle" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            match sub {
                "compare" => {
                    let prompt = args[2..].join(" ");
                    if prompt.trim().is_empty() {
                        eprintln!("用法: xyzcode oracle compare <任务描述>");
                        std::process::exit(1);
                    }
                    let scs = orch.compare_oracle_scenarios(&prompt, &[], &[]);
                    println!("=== XyzCode 预言机 3 策略对比 (0 Token) ===");
                    for sc in scs {
                        println!(
                            "- [{}] ETA ~{}s | ~{:.1}k τ | 预计通过 {}% — {}",
                            sc.label,
                            sc.eta_p50_secs,
                            sc.expected_tau as f64 / 1000.0,
                            sc.pass_pct,
                            sc.note
                        );
                    }
                }
                "pack" => {
                    let target = args.get(2).map(String::as_str).unwrap_or("coordinator");
                    let title = if args.len() > 3 { args[3..].join(" ") } else { String::new() };
                    match orch.save_speculative_queue_to_bank(target, &title) {
                        Ok(e) => println!("已将 `{}` 的预排连招打包存入上下文银行: #{} ({})", target, e.shortcut, e.title),
                        Err(e) => {
                            eprintln!("打包失败: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                "queue" => {
                    if args.len() < 5 {
                        eprintln!("用法: xyzcode oracle queue <task_id|coordinator> <on_success|on_fail|hold> <下轮指令>");
                        std::process::exit(1);
                    }
                    let target = &args[2];
                    let Some(cond) = MoveCondition::from_cli(&args[3]) else {
                        eprintln!("触发条件必须为 on_success | on_fail | hold");
                        std::process::exit(1);
                    };
                    let prompt = args[4..].join(" ");
                    let mv = orch.enqueue_speculative_move(target, cond, &prompt)?;
                    println!(
                        "已挂入提前出招队列 Step +{} [{}] -> {}: {}",
                        mv.step_order,
                        mv.condition.label(),
                        mv.target_id,
                        mv.prompt
                    );
                }
                _ => {
                    let cal = orch.oracle_calibration();
                    let tasks = orch.store.list_tasks();
                    let moves = orch.list_speculative_moves(None);
                    let pending_moves = moves.iter().filter(|m| m.status == MoveStatus::Pending).count();
                    println!(
                        "=== XyzCode 任务预言机 & 提前出招雷达 (样本 {} · 误差 ±{:.0}s · 命中率 {}%) ===",
                        cal.samples,
                        cal.mae_secs,
                        cal.accuracy_pct()
                    );
                    println!("待触发预出招总数: {}", pending_moves);
                    for t in tasks.iter().take(10) {
                        let pred = orch.predict_task_oracle(t);
                        let q_cnt = moves
                            .iter()
                            .filter(|m| m.target_id == t.id && m.status == MoveStatus::Pending)
                            .count();
                        println!(
                            "- [{}] {} | ETA {} | 一次通过预估 {}% ({}) | 已预排 {} 招",
                            t.status.as_str(),
                            t.title,
                            format_eta_range(pred.remaining_p50_secs, pred.remaining_p90_secs),
                            pred.predicted_pass_pct,
                            pred.risk_level.label(),
                            q_cnt
                        );
                    }
                }
            }
        }
        "queue" => {
            if args.len() < 4 {
                eprintln!("用法: xyzcode queue <task_id|coordinator> <on_success|on_fail|hold> <下轮指令>");
                std::process::exit(1);
            }
            let target = &args[1];
            let Some(cond) = MoveCondition::from_cli(&args[2]) else {
                eprintln!("触发条件必须为 on_success | on_fail | hold");
                std::process::exit(1);
            };
            let prompt = args[3..].join(" ");
            let mv = orch.enqueue_speculative_move(target, cond, &prompt)?;
            println!(
                "已挂入提前出招队列 Step +{} [{}] -> {}: {}",
                mv.step_order,
                mv.condition.label(),
                mv.target_id,
                mv.prompt
            );
        }
        "bank" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("list");
            match sub {
                "list" => {
                    let list = orch.list_bank_entries();
                    println!("=== XyzCode 上下文银行 ({} 条可复用资产) ===", list.len());
                    for e in list {
                        let pin = if e.pinned { "★ " } else { "" };
                        println!(
                            "- {}#{:<14} [{}] {} (使用 {} 次)",
                            pin,
                            e.shortcut,
                            e.category.label(),
                            e.title,
                            e.use_count
                        );
                    }
                    let habits = orch.list_habit_candidates();
                    if !habits.is_empty() {
                        println!("\n[习惯候选 ({} 条重复 ≥3 次)]", habits.len());
                        for h in habits {
                            println!("- ({}次) #{} -> {}", h.count, h.suggested_shortcut, h.phrase);
                        }
                    }
                }
                "search" => {
                    let q = args[2..].join(" ");
                    let hits = orch.search_bank_entries(&q, 10);
                    for e in hits {
                        println!("#{} [{}] {}\n  {}\n", e.shortcut, e.category.label(), e.title, e.content);
                    }
                }
                "add" => {
                    if args.len() < 4 {
                        eprintln!("用法: xyzcode bank add <shortcut> <title> <content>");
                        std::process::exit(1);
                    }
                    let sc = &args[2];
                    let title = &args[3];
                    let body = if args.len() > 4 { args[4..].join(" ") } else { title.clone() };
                    let e = orch.save_bank_entry(None, sc, title, BankCategory::Snippet, &body, false, vec![], false, 0)?;
                    println!("已存入上下文银行: #{} ({})", e.shortcut, e.title);
                }
                "distill" => {
                    let raw = args[2..].join(" ");
                    let rpt = distill_context_l0(&raw);
                    println!(
                        "抽丝剥茧完成: {} -> {} 字符 (压缩 {}% · 省约 {} Token)\n{}",
                        rpt.original_chars, rpt.distilled_chars, rpt.saved_pct, rpt.estimated_tokens_saved, rpt.distilled_text
                    );
                }
                "export" => {
                    let p = orch.export_bank_json(args.get(2).map(std::path::Path::new))?;
                    println!("已导出团队共享上下文银行: {}", p.display());
                }
                "pack" | "packs" | "install-pack" => {
                    let pid = args.get(2).map(String::as_str).unwrap_or("list");
                    if pid == "list" {
                        println!("=== 精选行业上下文资产包 (4 套) ===");
                        for pk in focusdeck_core::context_bank::builtin_domain_packs() {
                            println!("- {:<16} {} ({} 条) — {}", pk.id, pk.name, pk.entries.len(), pk.tagline);
                        }
                    } else {
                        match orch.install_bank_domain_pack(pid) {
                            Ok(n) => println!("已从行业包 `{}` 导入 {} 条上下文资产", pid, n),
                            Err(e) => {
                                eprintln!("导入失败: {}", e);
                                std::process::exit(1);
                            }
                        }
                    }
                }
                "dedup" | "dups" => {
                    let dups = orch.find_bank_duplicates();
                    if dups.is_empty() {
                        println!("0-Token 语义体检通过：上下文银行中无高度重复资产。");
                    } else {
                        println!("发现 {} 组高度相似资产 (Jaccard ≥ 58%):", dups.len());
                        for d in dups {
                            println!("- 保留 #{} vs 重复 #{} (相似度 {}%)", d.keep_shortcut, d.drop_shortcut, d.similarity_pct);
                        }
                    }
                }
                "import" => {
                    let n = orch.import_bank_json(args.get(2).map(std::path::Path::new))?;
                    println!("已导入 {} 条上下文银行资产", n);
                }
                _ => println!("用法: xyzcode bank [list | search <q> | add <shortcut> <title> <text> | distill <text> | pack [list|<id>] | dedup | export | import]"),
            }
        }
        "pet" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            match sub {
                "react" => {
                    let sample = args[2..].join(" ");
                    if sample.trim().is_empty() {
                        eprintln!("用法: xyzcode pet react <指令文本>");
                        std::process::exit(1);
                    }
                    let r = orch.pet_react_to_command(&sample, false);
                    println!("[{}] {} (+{} XP, +{}★)", r.stance_badge, r.speech, r.xp_bonus, r.stardust_bonus);
                }
                "quests" => {
                    let hub = orch.pet_retention_hub();
                    println!(
                        "XyzCode 宠物每日连击: 🔥 {} 天 (最高 {} 天 · 🛡 {} 续火盾) | 今日任务 {}/3",
                        hub.streak_days,
                        hub.best_streak,
                        hub.freeze_shields,
                        hub.completed_quest_count()
                    );
                    for q in &hub.quests {
                        println!(
                            "  {} {} ({}/{}) — +{}★ +{}XP",
                            if q.claimed { "✓" } else { "○" },
                            q.title,
                            q.progress,
                            q.target,
                            q.reward_stardust,
                            q.reward_xp
                        );
                    }
                }
                "metaverse" => {
                    let action = args.get(2).map(String::as_str).unwrap_or("status");
                    match action {
                        "travel" => {
                            let target = args.get(3).map(String::as_str).unwrap_or("meadow_hub");
                            match focusdeck_core::pet_metaverse::MetaverseBiome::from_str_loose(target) {
                                Some(b) => match orch.metaverse_travel(b) {
                                    Ok(m) => println!("{}", m),
                                    Err(e) => eprintln!("{}", e),
                                },
                                None => eprintln!("未知空岛 `{}`，可选: meadow|glacier|forge|arcade|sky", target),
                            }
                        }
                        "build" => {
                            let target = args.get(3).map(String::as_str).unwrap_or("campfire");
                            match focusdeck_core::pet_metaverse::LandmarkKind::from_str_loose(target) {
                                Some(k) => match orch.metaverse_build_landmark(k) {
                                    Ok(m) => println!("{}", m),
                                    Err(e) => eprintln!("{}", e),
                                },
                                None => eprintln!("未知地标 `{}`，可选: campfire|coffee|telescope|fountain|arcade|sakura|crystal|portal", target),
                            }
                        }
                        "harvest" => match orch.metaverse_harvest_daily() {
                            Ok(m) => println!("{}", m),
                            Err(e) => eprintln!("{}", e),
                        },
                        "raid" => {
                            let use_ult = args.get(3).map(String::as_str) == Some("ult");
                            let r = orch.metaverse_strike_boss(use_ult);
                            println!("{}", r.summary);
                        }
                        "passport" => {
                            println!("{}", orch.metaverse_export_passport());
                        }
                        "visit" => {
                            let code = args.get(3).map(String::as_str).unwrap_or("");
                            match orch.metaverse_import_friend(code) {
                                Ok(m) => println!("{}", m),
                                Err(e) => eprintln!("{}", e),
                            }
                        }
                        _ => {
                            let ms = orch.metaverse_state();
                            println!(
                                "XyzCode 数码蛋元宇宙 | 当前空岛: {} | 繁荣度: {} | 共鸣: {}/100 | 地标: {} | 广场伙伴: {} | Boss: {} ({}/{})",
                                ms.current_biome.label_zh(),
                                ms.prosperity_score(),
                                ms.resonance_energy,
                                ms.landmarks.len(),
                                ms.peers.len(),
                                ms.boss.name,
                                ms.boss.current_hp,
                                ms.boss.max_hp
                            );
                        }
                    }
                }
                "adopt" => {
                    let fam_raw = args.get(2).map(String::as_str).unwrap_or("ember").to_ascii_lowercase();
                    let fam = match fam_raw.as_str() {
                        "ember" => focusdeck_core::pet_dex::PetFamily::Ember,
                        "frost" => focusdeck_core::pet_dex::PetFamily::Frost,
                        "volt" => focusdeck_core::pet_dex::PetFamily::Volt,
                        "verdant" => focusdeck_core::pet_dex::PetFamily::Verdant,
                        "astral" => focusdeck_core::pet_dex::PetFamily::Astral,
                        "iron" => focusdeck_core::pet_dex::PetFamily::Iron,
                        "tide" => focusdeck_core::pet_dex::PetFamily::Tide,
                        "terra" => focusdeck_core::pet_dex::PetFamily::Terra,
                        "shade" => focusdeck_core::pet_dex::PetFamily::Shade,
                        "dawn" => focusdeck_core::pet_dex::PetFamily::Dawn,
                        _ => {
                            eprintln!("不支持的族群 `{}`，可选: ember|frost|volt|verdant|astral|iron|tide|terra|shade|dawn", fam_raw);
                            std::process::exit(1);
                        }
                    };
                    let nick = if args.len() > 3 { args[3..].join(" ") } else { String::new() };
                    let st = orch.adopt_egg_family(fam, nick)?;
                    println!("领养成功！#{:03}「{}」（{}系数码蛋已放进孵化巢）", st.species_id, st.display_name(), fam.label());
                }
                "hatch" => match orch.hatch_companion_egg(true) {
                    Ok(sp) => println!("破壳成功！已孵化为 #{:03} {}（{} · {}）", sp.id, sp.name, sp.family.label(), sp.stage.label()),
                    Err(e) => {
                        eprintln!("孵化失败: {}", e);
                        std::process::exit(1);
                    }
                },
                "dex" => {
                    let st = orch.companion_state();
                    let all = focusdeck_core::pet_dex::all_pet_species();
                    println!("=== 宠物图鉴 ({}/{} 已解锁 · 10 族群 × 8 阶段) ===", st.unlocked_species.len(), all.len());
                    for fam in focusdeck_core::pet_dex::PetFamily::ALL {
                        let names: Vec<String> = all
                            .iter()
                            .filter(|s| s.family == fam)
                            .take(6)
                            .map(|s| {
                                let mark = if st.unlocked_species.contains(&s.id) { "●" } else { "○" };
                                format!("{}#{:03}{}", mark, s.id, s.name)
                            })
                            .collect();
                        println!("[{}] {} ...", fam.label(), names.join("  "));
                    }
                }
                "chest" => match orch.open_companion_chest() {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => {
                        eprintln!("{}", e);
                        std::process::exit(1);
                    }
                },
                "code" => {
                    println!("离线联展共鸣码: {}", orch.companion_jogress_code());
                }
                "jogress" => {
                    let Some(code) = args.get(2) else {
                        eprintln!("用法: xyzcode pet jogress <XZ-XXXX-XXXX-XXXX>");
                        std::process::exit(1);
                    };
                    match orch.apply_companion_jogress_code(code) {
                        Ok(msg) => println!("{}", msg),
                        Err(e) => {
                            eprintln!("联展失败: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                "feed-git" | "feed" => match orch.feed_companion_from_git() {
                    Ok(Some(rpt)) => println!("{}", rpt.message),
                    Ok(None) => println!("最新 Commit 已投喂过，或当前目录暂无新提交"),
                    Err(e) => eprintln!("读取 Git 提交失败: {}", e),
                },
                "duck" => {
                    let q = args[2..].join(" ");
                    if q.trim().is_empty() {
                        eprintln!("用法: xyzcode pet duck <描述卡住的问题>");
                        std::process::exit(1);
                    }
                    let r = orch.rubber_duck_with_companion(&q);
                    println!("{}\n{}\n{}\n{}", r.opening, r.questions[0], r.questions[1], r.questions[2]);
                }
                "visitor" => match orch.check_companion_visitor() {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("{}", e),
                },
                "skills" => {
                    let st = orch.companion_state();
                    println!("=== 宠物实用工位技能 ({}/4) ===", st.unlocked_skills.len());
                    for sk in focusdeck_core::pet_ecosystem::PetSkill::ALL {
                        let mark = if st.unlocked_skills.contains(&sk) { "● 已学会" } else { "○ 未解锁" };
                        println!("- [{}] {} ({} · {} 星尘): {}", mark, sk.label(), sk.required_stage().label(), sk.cost(), sk.desc());
                    }
                }
                "card" => match orch.export_companion_card_svg(args.get(2).map(std::path::Path::new)) {
                    Ok(path) => {
                        println!("已导出宠物档案卡 (SVG): {}", path.display());
                        println!("\n{}", orch.companion_profile_markdown());
                    }
                    Err(e) => {
                        eprintln!("导出失败: {}", e);
                        std::process::exit(1);
                    }
                },
                "motto" | "catchphrase" => {
                    let phrase = args[2..].join(" ");
                    match orch.set_companion_catchphrase(&phrase) {
                        Ok(m) => println!("{}", m),
                        Err(e) => {
                            eprintln!("{}", e);
                            std::process::exit(1);
                        }
                    }
                }
                "badges" | "achievements" => {
                    let st = orch.companion_state();
                    let all = focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS;
                    println!("=== 宠物工程成就勋章 ({}/{}) ===", st.achievements.len(), all.len());
                    for ach in all {
                        let mark = if st.achievements.iter().any(|a| a == ach.id) { "✓ 已解锁" } else { "○ 未解锁" };
                        println!("- [{}] {} (+{} 星尘): {}", mark, ach.title, ach.reward_stardust, ach.condition_text);
                    }
                }
                "quiz" | "riddle" => {
                    let r = orch.current_companion_riddle();
                    if let Some(choice_s) = args.get(2) {
                        if let Ok(c_idx) = choice_s.parse::<usize>() {
                            let (_, msg) = orch.answer_companion_riddle(r.id, c_idx);
                            println!("{}", msg);
                        } else {
                            println!("用法: xyzcode pet quiz [0|1|2]");
                        }
                    } else {
                        println!("=== 极客暗号小谜题 #{} ===", r.id + 1);
                        println!("{}", r.question);
                        for (i, ch) in r.choices.iter().enumerate() {
                            println!("  [{}] {}", i, ch);
                        }
                        println!("回答示例: xyzcode pet quiz 0");
                    }
                }
                _ => {
                    let st = orch.companion_state();
                    let stage = st.stage();
                    let sp = st.current_species();
                    let (lo, hi) = stage.threshold_range();
                    println!("=== XyzCode 宠物伴侣 ===");
                    println!(
                        "物种: #{:03} {} ({} · {} · {} · 第{}代) | 阶段: {} ({}/{} XP) | 图鉴: {}/240",
                        sp.id,
                        sp.name,
                        st.family.label(),
                        if st.hatched { "已孵化" } else { "蛋壳孵化中" },
                        st.nature.label(),
                        st.generation,
                        stage.label(),
                        st.xp,
                        hi.max(lo),
                        st.unlocked_species.len()
                    );
                    println!(
                        "羁绊: Lv.{} | 心情: {}% ({}) | 勋章: {}/{} | 谜题: {} 题",
                        st.bond_level(),
                        st.mood,
                        st.mood_label(),
                        st.achievements.len(),
                        focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS.len(),
                        st.quiz_solved
                    );
                    if !st.catchphrase.is_empty() {
                        println!("专属口头禅: 「{}」", st.catchphrase);
                    }
                    println!(
                        "工坊星尘: {} | 待开礼盒: {} | 奇遇: {}/12 | 探险: {}% ({}次) | 专注钟: {}轮",
                        st.stardust,
                        st.pending_chests,
                        st.unlocked_recipes.len(),
                        st.adventure_progress,
                        st.adventures_completed,
                        st.focus_sessions_done
                    );
                    println!("联展码: {}", orch.companion_jogress_code());
                    if let Some(last) = st.diary.first() {
                        println!("最近记录: {}", last);
                    }
                }
            }
        }
        "selftest" => {
            println!("=== XyzCode 五大核心能力生产环境实测 ===");
            let cwd = orch.workspace_dir();

            // 1. Model + Compaction Waterline
            let provs = orch.store.list_providers();
            let wl = orch.context_waterline();
            println!(
                "[1/5 模型与上下文] BYOK 提供商: {} 个 | 水位: {:.1}% ({}) | 推理档位: {}",
                provs.len(),
                wl.ratio * 100.0,
                wl.zone.label(),
                orch.reasoning_effort().label()
            );

            // 2. Vision Pipeline (generate tiny valid 1x1 PNG in temp and verify parser + base64)
            let tmp_png = std::env::temp_dir().join("focusdeck_selftest_1x1.png");
            let tiny_png: &[u8] = &[
                0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
                0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
                0x00, 0x90, 0x77, 0x53, 0xDE,
            ];
            let _ = std::fs::write(&tmp_png, tiny_png);
            match load_image_attachment(&tmp_png, Some("selftest.png")) {
                Ok(att) => println!(
                    "[2/5 视觉识别链路] PASS ({} · {}x{} · data_uri={} chars)",
                    att.mime,
                    att.width,
                    att.height,
                    att.data_uri.len()
                ),
                Err(e) => println!("[2/5 视觉识别链路] FAIL ({})", e),
            }
            let _ = std::fs::remove_file(&tmp_png);

            // 3. Browser Operations (spin up real local HTML+JS server -> test browser_fetch & browser_inspect)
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
            let d_out = run_browser_inspect(&cwd, &json!({ "url": url, "screenshot": true }));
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

            // 4. Shell Command Operations (normal + secret strip + guardrail + timeout kill)
            let sh_ok = execute_sandboxed_shell_with_timeout(&cwd, "Write-Output 'SHELL_LIVE_OK'", true, 10);
            let sh_blk = execute_sandboxed_shell_with_timeout(&cwd, "rm -rf /", true, 5);
            let sh_to = execute_sandboxed_shell_with_timeout(&cwd, "Start-Sleep -Seconds 8", true, 1);
            println!(
                "[4/5 命令操作]     沙盒执行={} | 高危红线拦截={} | 超时强杀={}",
                if sh_ok.ok && sh_ok.raw_output_for_human.contains("SHELL_LIVE_OK") { "PASS" } else { "FAIL" },
                if sh_blk.blocked_high_stakes.is_some() { "PASS" } else { "FAIL" },
                if !sh_to.ok && sh_to.summary.contains("超时强杀") { "PASS(1s)" } else { "FAIL" }
            );

            // 5. Desktop / Computer Operations (windows + clipboard + screenshot + dry_run & hotkey guardrail)
            let win_out = run_desktop_windows();
            let clip_out = run_desktop_clipboard(&json!({ "action": "read" }));
            let scr_out = run_desktop_screenshot(&cwd, &json!({ "filename": "selftest_screen.png" }));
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
            let _ = std::fs::remove_dir_all(cwd.join(".focusdeck-captures"));
        }
        "side" | "btw" => {
            let q = args[1..].join(" ");
            if q.trim().is_empty() {
                eprintln!("用法: xyzcode side <零污染临时旁问>");
                std::process::exit(1);
            }
            let ans = orch.ask_side_question_sync_fallback(&q).await;
            println!("{}", ans);
        }
        "new-part" => {
            let title = args[1..].join(" ");
            let opt = if title.trim().is_empty() { None } else { Some(title.as_str()) };
            println!("{}", orch.start_new_conversation_part(opt)?);
        }
        "pack" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("list");
            match sub {
                "set" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    let mode_s = args.get(3).map(String::as_str).unwrap_or("manifest");
                    let Some(mode) = PackMode::parse_loose(mode_s) else {
                        eprintln!("无效模式（支持 always / manifest / off）: {}", mode_s);
                        std::process::exit(1);
                    };
                    orch.set_capability_pack_mode(id, mode)?;
                    println!("已将能力包 `{}` 设置为 {}", id, mode.label_zh());
                }
                _ => {
                    println!("=== 能力包三态加载清单 ===");
                    for pk in orch.list_capability_packs() {
                        println!(
                            "- {:22} [{}] {} — {}",
                            pk.def.id,
                            pk.mode.label_zh(),
                            pk.def.title,
                            pk.def.one_line_summary
                        );
                    }
                }
            }
        }
        "vault" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            match sub {
                "set" => {
                    let pass = args.get(2).map(String::as_str).unwrap_or("");
                    let name = args.get(3).map(String::as_str).unwrap_or("");
                    let val = args.get(4).map(String::as_str).unwrap_or("");
                    if pass.is_empty() || name.is_empty() || val.is_empty() {
                        eprintln!("用法: xyzcode vault set <passphrase> <NAME> <VALUE>");
                        std::process::exit(1);
                    }
                    orch.vault_unlock(pass)?;
                    let meta = orch.vault_set_secret(name, val, "cli")?;
                    println!("已加密存入 $XYZ_SECRET_{} ({})", meta.name, meta.masked_preview);
                }
                "list" => {
                    let pass = args.get(2).map(String::as_str).unwrap_or("");
                    if pass.is_empty() {
                        eprintln!("用法: xyzcode vault list <passphrase>");
                        std::process::exit(1);
                    }
                    orch.vault_unlock(pass)?;
                    for m in orch.vault_list_meta() {
                        println!("- $XYZ_SECRET_{}  {}  ({})", m.name, m.masked_preview, m.updated_at);
                    }
                }
                _ => {
                    println!(
                        "加密保险箱: {} | 路径: {}",
                        if orch.vault_exists() { "已初始化" } else { "未创建" },
                        orch.state_dir.join("secrets.vault").display()
                    );
                }
            }
        }
        "gateway" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("tokens");
            match sub {
                "start" => {
                    let bind = match args.get(2).map(String::as_str) {
                        Some(raw) if raw.chars().all(|c| c.is_ascii_digit()) && !raw.is_empty() => {
                            format!("127.0.0.1:{}", raw)
                        }
                        Some(raw) => raw.to_string(),
                        None => format!("127.0.0.1:{}", DEFAULT_GATEWAY_PORT),
                    };
                    let addr = orch.start_gateway(Some(&bind)).await?;
                    println!("XyzCode 本地 API & MCP 网关已启动: http://{} (按 Ctrl+C 停止)", addr);
                    tokio::signal::ctrl_c().await?;
                    orch.stop_gateway();
                }
                "token" => {
                    let label = args.get(2).map(String::as_str).unwrap_or("cli-client");
                    let created = create_scoped_api_token(
                        &orch.state_dir,
                        label,
                        vec!["read".into(), "chat".into(), "bank".into(), "oracle".into(), "approval".into()],
                    )?;
                    println!("令牌 ID: {}", created.record.id);
                    println!("一次性明文（请立即保存）: {}", created.plaintext_token);
                }
                "revoke" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    let ok = revoke_api_token(&orch.state_dir, id)?;
                    println!("{}", if ok { "已吊销" } else { "未找到该令牌" });
                }
                _ => {
                    let tokens = list_api_tokens(&orch.state_dir);
                    println!("=== 本地 API/MCP 网关令牌 ({} 个) ===", tokens.len());
                    for t in tokens {
                        println!(
                            "- {} | {} | {} | scopes={:?} | {}",
                            t.id,
                            t.label,
                            t.token_prefix,
                            t.scopes,
                            if t.revoked { "已吊销" } else { "有效" }
                        );
                    }
                }
            }
        }
        "pair" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("code");
            match sub {
                "list" => {
                    let (ticket, devs) = list_paired_devices(&orch.state_dir);
                    if let Some(tk) = ticket {
                        println!("当前有效 6 位配对码: {} (过期: {})", tk.code, tk.expires_at);
                    }
                    for d in devs {
                        println!("- {} | {} | {}", d.device_id, d.device_name, if d.revoked { "已吊销" } else { "已配对" });
                    }
                }
                "revoke" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    let ok = revoke_paired_device(&orch.state_dir, id)?;
                    println!("{}", if ok { "已吊销远端设备" } else { "未找到该设备" });
                }
                _ => {
                    let tk = generate_remote_pairing_code(&orch.state_dir)?;
                    println!("6 位一次性配对码 (5 分钟有效): {}", tk.code);
                }
            }
        }
        "notify" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("inbox");
            match sub {
                "test" => {
                    let rec = orch.dispatch_notification(
                        NotifyEventKind::SystemTest,
                        "XyzCode CLI 提醒自测",
                        "站内箱、桌面弹窗与外部渠道策略联调完成。",
                    );
                    println!("已发送测试提醒 (#{}) -> {}", rec.id, rec.delivery_results.join(" | "));
                }
                "policy" => {
                    let pol = orch.notify_policy();
                    println!(
                        "提醒策略: 桌面弹窗={} | 站内箱={} | L2={} | 高危={} | 免打扰={} ({:02}:00-{:02}:00, 高危穿透={})",
                        pol.desktop_popup_enabled,
                        pol.in_app_feed_enabled,
                        pol.on_l2_decision,
                        pol.on_high_stakes,
                        pol.quiet_hours_enabled,
                        pol.quiet_start_hour,
                        pol.quiet_end_hour,
                        pol.urgent_bypass_quiet
                    );
                }
                _ => {
                    let inbox = orch.list_notifications();
                    println!("=== 站内通知箱 ({} 条，未读 {} 条) ===", inbox.len(), orch.unread_notification_count());
                    for n in inbox.iter().take(10) {
                        println!("- [{}|{}] {} — {}", n.kind.label_zh(), if n.read { "已读" } else { "未读" }, n.title, n.body);
                    }
                }
            }
        }
        "draft-oracle" => {
            let prompt = args[1..].join(" ");
            if prompt.trim().is_empty() {
                eprintln!("用法: xyzcode draft-oracle <打算执行的任务描述>");
                std::process::exit(1);
            }
            let pred = orch.predict_draft_oracle(&prompt, &[], &[], orch.default_compute_spec().profile);
            let scenarios = orch.compare_oracle_scenarios(&prompt, &[], &[]);
            println!("=== 派单前 0-Token 草案预言 (v2.3) ===");
            println!(
                "预估 ETA: {} | 可信度: {}% | 一次通过率: {}% ({}) | 预计消耗: ~{:.1}k τ",
                format_eta_range(pred.eta_p50_secs, pred.eta_p90_secs),
                pred.confidence_pct,
                pred.predicted_pass_pct,
                pred.risk_level.label(),
                pred.expected_tau as f64 / 1000.0
            );
            println!("推荐模式: {} · 推荐步数上限: {} 步", pred.recommended_mode, pred.recommended_steps);
            let stages: Vec<String> = pred.stage_eta.iter().map(|(k, v)| format!("{} ~{}s", k, v)).collect();
            println!("阶段拆解: {}", stages.join(" -> "));
            println!("结论: {}", pred.expected_outcome);
            for sc in scenarios {
                println!("  [{}] {} | ETA ~{}s | {:.1}k τ | 通过 {}% — {}", sc.label, sc.badge, sc.eta_p50_secs, sc.expected_tau as f64 / 1000.0, sc.pass_pct, sc.note);
            }
            for r in pred.risk_reasons {
                println!("- 风险/建议: {}", r);
            }
        }
        "bank-stats" => {
            let st = orch.bank_stats();
            println!(
                "上下文银行统计: 资产 {} 条（置顶 {} / 本仓 {}）| 累计复用 {} 次 | 预计节省 ~{} Token",
                st.total_entries, st.pinned_count, st.repo_scoped_count, st.total_uses, st.estimated_tokens_saved
            );
        }
        "pet-float" => {
            let mode_s = args.get(1).map(String::as_str).unwrap_or("status");
            match mode_s {
                "desktop" => {
                    let _ = orch.set_floating_pet_mode(FloatingPetMode::DesktopCorner)?;
                    println!("右下角悬浮电子宠物已切换为：桌面置顶悬浮");
                }
                "window" => {
                    let _ = orch.set_floating_pet_mode(FloatingPetMode::WindowCorner)?;
                    println!("右下角悬浮电子宠物已切换为：窗内右下角悬浮");
                }
                "off" => {
                    let _ = orch.set_floating_pet_mode(FloatingPetMode::Off)?;
                    println!("已关闭右下角悬浮电子宠物");
                }
                _ => {
                    println!("当前悬浮电子宠物模式：{}", orch.companion_state().floating_mode.label_zh());
                }
            }
        }
        "mcp-client" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("list");
            match sub {
                "import" => {
                    let file = args.get(2).map(String::as_str).unwrap_or("");
                    let raw = std::fs::read_to_string(file)?;
                    match orch.import_external_mcp_json(&raw) {
                        Ok(added) => println!("已导入 {} 个外部 MCP Server", added.len()),
                        Err(e) => eprintln!("导入失败: {}", e),
                    }
                }
                "probe" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    match orch.probe_external_mcp(id) {
                        Ok(u) => println!("MCP「{}」探测成功：{}", u.name, u.last_status),
                        Err(e) => eprintln!("探测失败: {}", e),
                    }
                }
                _ => {
                    let list = orch.list_external_mcp_servers();
                    println!("=== 外部 MCP Client ({} 个) ===", list.len());
                    for s in list {
                        println!("- [{}|{}] {} ({}) | {} 工具 | {}", s.id, s.mode.label_zh(), s.name, s.transport.label(), s.cached_tools.len(), s.last_status);
                    }
                }
            }
        }
        "rules" => {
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
        "pr-draft" => {
            let draft = orch.generate_workspace_pr_draft();
            println!("# {}\n\n{}", draft.title, draft.body_markdown);
        }
        "role" => {
            if let Some(target) = args.get(1) {
                match orch.set_active_role_mode(target) {
                    Ok(m) => println!("已切换角色模式：{} ({})", m.name, m.tagline),
                    Err(e) => eprintln!("{}", e),
                }
            } else {
                let cur = orch.active_role_mode();
                println!("当前角色模式: {} ({})", cur.name, cur.tagline);
                for m in orch.list_role_modes() {
                    println!("- {:10} | {} | shell={} | read_only={} | globs={:?}", m.id, m.name, m.allow_shell, m.read_only, m.write_globs);
                }
            }
        }
        "arena" => {
            let races = orch.list_arena_races();
            let lb = orch.arena_leaderboard();
            println!("=== 多模型同题赛马 Arena ({} 场) ===", races.len());
            for r in races.iter().take(5) {
                println!("- [{}] {} | A: {} vs B: {} | 胜者: {}", r.id, r.title, r.contender_a.model_label, r.contender_b.model_label, r.winner_slot.as_deref().unwrap_or("待裁定"));
            }
            if !lb.is_empty() {
                println!("--- 本仓模型排行榜 ---");
                for st in lb {
                    println!("- {} | 胜率 {}% ({}/{}) | 平均 {} τ", st.model_label, st.win_rate_pct(), st.wins, st.races, st.avg_tau());
                }
            }
        }
        "github" => {
            use focusdeck_core::github_radar::GitHubPriorityBucket;
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            match sub {
                "status" => {
                    let cfg = orch.github_radar_config();
                    let (has_tok, src, preview) = orch.github_token_status();
                    let snap = orch.latest_github_radar_snapshot();
                    let ws_repo = focusdeck_core::github_radar::detect_github_repo_from_git(&orch.workspace_dir());
                    println!("=== ◆ XyzCode GitHub 智能防漏雷达 (v{}) ===", env!("CARGO_PKG_VERSION"));
                    println!(
                        "凭证状态: {} ({} · {}) | 账号: {}",
                        if has_tok { "已就绪" } else { "未配置" },
                        src,
                        preview,
                        if cfg.username.is_empty() { "自动识别" } else { &cfg.username }
                    );
                    println!(
                        "监控策略: 自动轮询每 {} 分钟 | 静置升级红线 {}h | 过滤Bot={} | 过滤Draft={}",
                        cfg.auto_poll_minutes, cfg.stale_escalate_hours, cfg.ignore_bots, cfg.ignore_draft_prs
                    );
                    println!(
                        "当前仓自动识别: {} | 额外监控仓库: {:?}",
                        ws_repo.as_deref().unwrap_or("非 GitHub 远程"),
                        cfg.watched_repos
                    );
                    if let Some(s) = snap {
                        println!(
                            "最近同步: {} | P0 立即处理: {} | P1 今日必看: {} | P2 跟进: {} | 智能降噪: {}",
                            s.synced_at, s.p0_count, s.p1_count, s.p2_count, s.muted_count
                        );
                    } else {
                        println!("尚未同步（运行 `xyzcode github sync` 实时扫描，或 `xyzcode github demo` 离线演练 7 维判断引擎）。");
                    }
                }
                "token" => {
                    let tok = args.get(2).map(String::as_str).unwrap_or("");
                    if tok == "clear" {
                        orch.clear_github_token()?;
                        println!("✓ 已清除本地保存的 GitHub Token");
                    } else {
                        let masked = orch.save_github_token(tok)?;
                        println!("✓ 已安全写入本地隐私围栏存储 ({})，可立即运行 `xyzcode github sync --notify`", masked);
                    }
                }
                "watch" => {
                    let repo = args.get(2).map(String::as_str).unwrap_or("");
                    let cfg = orch.watch_github_repo(repo)?;
                    println!("✓ 已加入重点监控仓库列表：{:?}", cfg.watched_repos);
                }
                "unwatch" => {
                    let repo = args.get(2).map(String::as_str).unwrap_or("");
                    let cfg = orch.unwatch_github_repo(repo)?;
                    println!("✓ 已移出监控仓库，当前列表：{:?}", cfg.watched_repos);
                }
                "sync" => {
                    let notify = args.iter().any(|a| a == "--notify" || a == "-n");
                    let snap = orch.sync_github_radar(notify).await?;
                    println!(
                        "✓ GitHub 同步与 7 维智能分诊完成（账号: {} · 来源: {}）",
                        snap.viewer_login, snap.token_source
                    );
                    println!(
                        "汇总: P0 立即处理 {} | P1 今日必看 {} | P2 跟进 {} | 智能降噪 {} | 新增触发提醒 {}",
                        snap.p0_count, snap.p1_count, snap.p2_count, snap.muted_count, snap.new_alert_keys.len()
                    );
                    for w in &snap.api_warnings {
                        eprintln!("[WARN] {}", w);
                    }
                    for it in snap.items.iter().filter(|x| x.bucket != GitHubPriorityBucket::Muted).take(12) {
                        println!(
                            "- [{} · {}分] {} ({}) {} — {} | 建议: {}",
                            it.bucket.short_tag(),
                            it.score,
                            it.key,
                            it.item.kind.zh_label(),
                            it.item.title,
                            it.reasons.join("；"),
                            it.suggested_action
                        );
                    }
                }
                "demo" => {
                    let notify = args.iter().any(|a| a == "--notify" || a == "-n");
                    let snap = orch.load_github_radar_demo(notify)?;
                    println!(
                        "✓ 已加载 GitHub 防漏雷达演示数据（P0 {} · P1 {} · P2 {} · 智能降噪 {}）",
                        snap.p0_count, snap.p1_count, snap.p2_count, snap.muted_count
                    );
                    for it in &snap.items {
                        println!(
                            "- [{} · {:>3}分 · {}] {} ({}) {}",
                            it.bucket.zh_label(),
                            it.score,
                            it.overlook_risk_label,
                            it.key,
                            it.item.kind.zh_label(),
                            it.item.title
                        );
                        println!("    判断依据: {} | 建议: {}", it.reasons.join("；"), it.suggested_action);
                    }
                }
                "list" => {
                    let flt = args.get(2).map(String::as_str).unwrap_or("actionable");
                    let Some(snap) = orch.latest_github_radar_snapshot() else {
                        println!("暂无雷达缓存，请先运行 `xyzcode github sync` 或 `xyzcode github demo`。");
                        return Ok(());
                    };
                    let shown: Vec<_> = snap
                        .items
                        .iter()
                        .filter(|x| match flt {
                            "p0" => x.bucket == GitHubPriorityBucket::P0Critical,
                            "p1" => x.bucket == GitHubPriorityBucket::P1ActionNeeded,
                            "muted" => x.bucket == GitHubPriorityBucket::Muted,
                            "all" => true,
                            _ => matches!(x.bucket, GitHubPriorityBucket::P0Critical | GitHubPriorityBucket::P1ActionNeeded),
                        })
                        .collect();
                    println!("=== ◆ GitHub 防漏雷达队列 ({} · 展示 {} 条) ===", flt, shown.len());
                    for it in shown {
                        println!(
                            "- [{} · {}分] {} ({}) {}",
                            it.bucket.short_tag(),
                            it.score,
                            it.key,
                            it.item.kind.zh_label(),
                            it.item.title
                        );
                        println!("    依据: {} | 动作: {} | {}", it.reasons.join("；"), it.suggested_action, it.item.html_url);
                    }
                }
                "snooze" => {
                    let key = args.get(2).map(String::as_str).unwrap_or("");
                    let dur = args.get(3).map(String::as_str).unwrap_or("24h");
                    let hours = if dur.ends_with('d') {
                        dur.trim_end_matches('d').parse::<i64>().unwrap_or(1) * 24
                    } else {
                        dur.trim_end_matches('h').parse::<i64>().unwrap_or(24)
                    };
                    let _ = orch.snooze_github_item(key, hours)?;
                    println!("✓ 已将 `{}` 延后 {} 小时提醒", key, hours);
                }
                "mute" => {
                    let key = args.get(2).map(String::as_str).unwrap_or("");
                    let _ = orch.mute_github_item(key, true)?;
                    println!("✓ 已永久静音 `{}`", key);
                }
                "unmute" => {
                    let key = args.get(2).map(String::as_str).unwrap_or("");
                    let _ = orch.mute_github_item(key, false)?;
                    println!("✓ 已恢复监控 `{}`", key);
                }
                "reset-mutes" => {
                    let _ = orch.reset_github_mutes_and_snoozes()?;
                    println!("✓ 已清除所有延后与静音标记并重新分诊队列");
                }
                "user" => {
                    let login = args.get(2).map(String::as_str).unwrap_or("").trim().trim_start_matches('@');
                    let mut cfg = orch.github_radar_config();
                    cfg.username = login.to_string();
                    orch.save_github_radar_config(&cfg)?;
                    println!("✓ 已设置 GitHub 用户名: {}", if login.is_empty() { "自动识别" } else { login });
                }
                _ => {
                    println!("用法: xyzcode github [status|token <pat>|watch <owner/repo>|unwatch <owner/repo>|sync [--notify]|list [p0|p1|all|muted]|snooze <repo#n> [24h|7d]|mute <repo#n>|unmute <repo#n>|demo]");
                }
            }
        }
        "review" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("workspace");
            match sub {
                "workspace" | "run" => {
                    let snap = orch.run_hybrid_workspace_review();
                    println!("=== ◆ XyzCode v{} 确定性混合审阅 ({}) ===", env!("CARGO_PKG_VERSION"), snap.id);
                    println!(
                        "规则指纹: #{} | 亲和分组: {} | 机密路径拦截: {} 个",
                        &snap.rule_config_sha256[..8.min(snap.rule_config_sha256.len())],
                        snap.groups.len(),
                        snap.skipped_secrets.len()
                    );
                    println!("{}", snap.brief.summary_line);
                    for g in &snap.groups {
                        println!(
                            "  [{}] ({} · ~{} tok): {}",
                            g.group_id,
                            g.rationale,
                            focusdeck_core::hybrid_review::format_human_tokens(g.est_tokens),
                            g.files.join(", ")
                        );
                    }
                    if snap.findings.is_empty() {
                        println!("✓ L0 静态预筛 + 保护性一票否决：0 条阻断/高危发现");
                    } else {
                        println!("--- ★ 行级发现 ({}) ---", snap.findings.len());
                        for f in &snap.findings {
                            println!(
                                "- [{}|{}{}] {}:{} {} — {}",
                                f.severity.zh_label(),
                                f.category,
                                if f.protected_subject { "|受保护" } else { "" },
                                f.path,
                                f.line,
                                f.title,
                                f.content
                            );
                            if let Some(ref sug) = f.suggestion_code {
                                println!("    建议修改: {}", sug.trim());
                            }
                        }
                    }
                    if !snap.brief.decisions.is_empty() {
                        println!("--- ◈ 合并前拍板清单 ---");
                        for d in &snap.brief.decisions {
                            println!("  [{}] {}", d.bucket.zh_label(), d.action);
                        }
                    }
                }
                "compare" => {
                    match orch.compare_latest_two_reviews() {
                        Some(cmp) => {
                            println!(
                                "=== 跨轮审阅四象限对比 ===\n✓ 已修复 Resolved: {}\n● 仍未修 Persisting: {}\n+ 新引入 New: {}\n○ 未复查 NotReviewed: {}",
                                cmp.resolved.len(),
                                cmp.persisting.len(),
                                cmp.new.len(),
                                cmp.not_reviewed.len()
                            );
                        }
                        None => println!("至少需要两次审阅快照才能执行四象限对比（请先运行两次 `xyzcode review`）。"),
                    }
                }
                "estimate" => {
                    let snap = orch.estimate_hybrid_workspace_review();
                    println!(
                        "Token 地板预估：{} 文件 / {} 亲和组 | 输入 ~{} + 输出 ~{} ≈ 总计 ~{} tokens (rule_sha=#{})",
                        snap.estimate.files,
                        snap.estimate.groups,
                        focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.input_tokens),
                        focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.output_tokens),
                        focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.total_tokens),
                        &snap.estimate.rule_config_sha256[..8.min(snap.estimate.rule_config_sha256.len())]
                    );
                }
                "delegate" => {
                    println!("{}", orch.build_delegate_review_bundle());
                }
                "scan" => {
                    let dir = args.get(2).map(String::as_str).unwrap_or(".");
                    let (n, secrets) = orch.scan_directory_secret_audit(dir);
                    println!("目录扫描完成: 可审文件 {} 个 | 硬围栏拦截机密路径 {} 个 {:?}", n, secrets.len(), secrets);
                }
                _ => {
                    println!("用法: xyzcode review [workspace|compare|estimate|delegate|scan [dir]]");
                }
            }
        }
        "repomap" => {
            let rm = orch.build_workspace_repo_map();
            println!("=== 纯 Rust RepoMap ({} 扫描 / {} 收录 / {} 符号 / ~{} tok) ===", rm.files_scanned, rm.files_included, rm.symbols_extracted, rm.estimated_tokens);
            println!("{}", rm.markdown);
        }
        "memory" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            let meta = orch.ensure_active_memory_bank();
            match sub {
                "status" => {
                    let units = orch.store.list_memory_units(&meta.bank_id, 500);
                    let obs = orch.store.list_observations(&meta.bank_id);
                    let ents = orch.store.list_entities(&meta.bank_id);
                    let dirs = orch.store.list_directives(&meta.bank_id);
                    let pages = orch.store.list_living_pages(&meta.bank_id);
                    println!("=== ◈ XyzCode 纯 Rust 认识论记忆大脑 ({}) ===", meta.name);
                    println!("Bank ID: {} | 世代: {} | 只读: {}", meta.bank_id, meta.generation_id, meta.read_only);
                    println!("{}", meta.disposition.prompt_hint());
                    println!(
                        "记忆单元: {} | 观察认知: {} | 规范实体: {} | 硬指令: {} | 活体页: {}",
                        units.len(), obs.len(), ents.len(), dirs.len(), pages.len()
                    );
                }
                "retain" => {
                    let known_type = args
                        .get(2)
                        .map(|s| s.to_ascii_lowercase())
                        .filter(|s| {
                            matches!(
                                s.as_str(),
                                "world" | "experience" | "constraint" | "dead_end" | "deadend" | "procedural" | "muscle"
                            )
                        });
                    let (ftype, content) = if let Some(ref ft) = known_type {
                        (
                            focusdeck_core::epistemic_memory::MemoryFactType::parse(ft),
                            args.get(3..).map(|s| s.join(" ")).unwrap_or_default(),
                        )
                    } else {
                        (
                            focusdeck_core::epistemic_memory::MemoryFactType::World,
                            args.get(2..).map(|s| s.join(" ")).unwrap_or_default(),
                        )
                    };
                    if content.trim().is_empty() {
                        eprintln!("用法: xyzcode memory retain [world|experience|constraint|dead_end|procedural] <记忆内容>");
                        std::process::exit(2);
                    }
                    let (unit, def, verdict) = orch.epistemic_retain(
                        None,
                        ftype,
                        &content,
                        "cli_retain",
                        vec!["scope:main".into(), "source:cli".into()],
                        None,
                        None,
                        None,
                    )?;
                    let verdict_zh = match &verdict {
                        focusdeck_core::epistemic_memory::TriageVerdict::New => "新增事实",
                        focusdeck_core::epistemic_memory::TriageVerdict::Restates(_) => "强化既有认知",
                        focusdeck_core::epistemic_memory::TriageVerdict::Changes(_) => "修正既有认知",
                        focusdeck_core::epistemic_memory::TriageVerdict::Chatter => "低信息闲聊(已过滤)",
                    };
                    let defense_zh = if def.hit_count == 0 {
                        "隐私防线安全通过".to_string()
                    } else {
                        format!("防线自动脱敏 {} 处 ({})", def.hit_count, def.matched_types.join(", "))
                    };
                    if let Some(u) = unit {
                        println!(
                            "✓ 已写入记忆 [{}] {} · 分类: {} · {}",
                            u.fact_type.zh_label(),
                            u.id,
                            verdict_zh,
                            defense_zh
                        );
                    } else {
                        println!("× 记忆已被隐私防线阻断或去重跳过 · {}", defense_zh);
                    }
                }
                "recall" => {
                    let q = args[2..].join(" ");
                    if q.trim().is_empty() {
                        eprintln!("用法: xyzcode memory recall <关键词或自然语言查询>");
                        std::process::exit(2);
                    }
                    let (units, trace) = orch.epistemic_recall(None, &q, None, 8, false);
                    println!(
                        "=== ✦ 4 路召回 ({:.2}ms | 命中 {} 条 | 时间窗: {}) ===",
                        trace.elapsed_ms,
                        units.len(),
                        trace.temporal_window.as_deref().unwrap_or("全量")
                    );
                    for (i, u) in units.iter().enumerate() {
                        println!("{}. [{}|{}] {}", i + 1, u.fact_type.zh_label(), u.id, u.content);
                    }
                }
                "reflect" => {
                    let q = args[2..].join(" ");
                    println!("{}", orch.epistemic_reflect(None, &q));
                }
                "retract" => {
                    let uid = args.get(2).map(String::as_str).unwrap_or("");
                    let n = orch.epistemic_retract(uid)?;
                    println!("已撤销 `{}`，自动洗净 {} 张活体知识页的过期引用。", uid, n);
                }
                "restore" => {
                    let uid = args.get(2).map(String::as_str).unwrap_or("");
                    let links = orch.epistemic_restore(uid)?;
                    println!("已恢复 `{}`，重建 {} 条因果边。", uid, links);
                }
                "pages" => {
                    if let Some(slug) = args.get(2) {
                        if let Some(md) = orch.read_living_page_markdown(None, slug) {
                            println!("{}", md);
                        } else {
                            eprintln!("未找到活体知识页 `{}`", slug);
                        }
                    } else {
                        for p in orch.store.list_living_pages(&meta.bank_id) {
                            println!("- {:14} | v{} | {} ({})", p.slug, p.version, p.title, p.page_type);
                        }
                    }
                }
                "sync" => {
                    let rep = orch.epistemic_sync_mirror(None, None, true)?;
                    println!(
                        "活体知识页只读镜像同步完成: {} | 总页数 {} | 写入 {} | 未变 {} | 纠偏漂移 {} | 清理 {}",
                        rep.dir, rep.total_pages, rep.written, rep.unchanged, rep.reverted_drift, rep.removed
                    );
                }
                "archeology" => {
                    let n = orch.epistemic_run_git_archeology(None);
                    println!("Git 历史隐性决策考古完成：新增沉淀 {} 条约定与踩坑记录。", n);
                }
                "export" => {
                    let bundle = orch.export_active_xyzbrain(None)?;
                    let out = serde_json::to_string_pretty(&bundle)?;
                    if let Some(path) = args.get(2) {
                        std::fs::write(path, &out)?;
                        println!("已导出无凭证 .xyzbrain 便携大脑至 {}", path);
                    } else {
                        println!("{}", out);
                    }
                }
                "import" => {
                    let path = args.get(2).map(String::as_str).unwrap_or("");
                    let raw = std::fs::read_to_string(path)?;
                    let imported = orch.import_xyzbrain_json(&raw, args.get(3).map(String::as_str))?;
                    println!("已导入 .xyzbrain 大脑: {} ({})", imported.name, imported.bank_id);
                }
                "connect" => {
                    let agent = args.get(2).map(String::as_str).unwrap_or("all");
                    println!("{}", orch.generate_mcp_connect_snippet(agent, DEFAULT_GATEWAY_PORT));
                }
                _ => {
                    println!("用法: xyzcode memory [status|retain|recall|reflect|retract|restore|pages|sync|archeology|export|import|connect <all>]");
                }
            }
        }
        "lens" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("list");
            match sub {
                "list" => {
                    let st = orch.active_cognitive_lenses();
                    println!(
                        "当前思维透镜: 常驻={} | 本轮={} | 自动建议={}",
                        st.base_lens.as_deref().unwrap_or("无"),
                        st.turn_lens.as_deref().unwrap_or("无"),
                        st.auto_suggest
                    );
                    for stage in focusdeck_core::cognitive_lens::LensStage::all() {
                        println!("\n{}", stage.title());
                        for l in focusdeck_core::cognitive_lens::lenses_by_stage(*stage) {
                            println!("  {:02} {} ({}) — {}", l.index, l.name, l.id, l.motto);
                        }
                    }
                }
                "set" => {
                    let id = args.get(2).map(String::as_str);
                    let st = orch.set_turn_cognitive_lens(id)?;
                    println!("本轮思维透镜已更新为: {}", st.turn_lens.as_deref().unwrap_or("无"));
                }
                "base" => {
                    let id = args.get(2).map(String::as_str);
                    let st = orch.set_base_cognitive_lens(id)?;
                    println!("常驻思维底色已更新为: {}", st.base_lens.as_deref().unwrap_or("无"));
                }
                "clear" => {
                    let _ = orch.set_turn_cognitive_lens(None)?;
                    println!("已清除本轮思维透镜");
                }
                "handbook" => {
                    let rules = orch.list_compound_rules();
                    println!("{}", focusdeck_core::cognitive_lens::render_compound_handbook_markdown(&rules));
                }
                "sync" => {
                    let path = orch.sync_compound_handbook_to_workspace()?;
                    println!("已同步个人复利手册至: {}", path.display());
                }
                "ablation" => {
                    let rep = orch.run_rule_ablation_audit();
                    println!(
                        "XyzCode 规则消融体检: 共审计 {} 条 | 保留 {} | 建议删减 {} | 建议转硬锁/Hook {} | 预计回收 ~{} tok",
                        rep.total_audited,
                        rep.keep_count,
                        rep.prune_count,
                        rep.hook_upgrade_count,
                        rep.estimated_tokens_reclaimable
                    );
                    for it in &rep.items {
                        println!(
                            "  [{}] {} ({}字 · 命中{}次) — {}",
                            it.verdict.label_zh(),
                            it.label,
                            it.char_count,
                            it.hit_count,
                            it.reason
                        );
                    }
                }
                _ => {
                    println!("用法: xyzcode lens [list|set <id>|base <id>|clear|handbook|sync|ablation]");
                }
            }
        }
        "wellness" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("status");
            match sub {
                "status" => {
                    let pol = orch.wellness_policy();
                    let s = orch.wellness_summary();
                    println!(
                        "XyzCode 贴心作息守护 ({}) | 连续专注: {} | 今日累计: {} | 今日休息: {} 次 | 久坐阈值: {}m | 熬夜起始: {:02}:00",
                        if pol.enabled { "开启" } else { "关闭" },
                        focusdeck_core::wellness::format_duration_zh(s.continuous_mins),
                        focusdeck_core::wellness::format_duration_zh(s.today_mins),
                        s.breaks_taken_today,
                        pol.continuous_focus_mins,
                        pol.late_night_hour
                    );
                }
                "break" => {
                    println!("{}", orch.take_wellness_break());
                }
                "snooze" => {
                    let m: i64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
                    orch.snooze_wellness(m);
                    println!("已延后 {} 分钟后再提醒", m);
                }
                "mute" => {
                    orch.mute_wellness_today();
                    println!("已开启今日作息提醒静默");
                }
                _ => {
                    println!("用法: xyzcode wellness [status|break|snooze <min>|mute]");
                }
            }
        }
        "plugin" => {
            use focusdeck_core::plugin_marketplace::PluginSandboxLevel;
            let sub = args.get(1).map(String::as_str).unwrap_or("list");
            match sub {
                "catalog" => {
                    let q = args.get(2).map(|s| s.to_lowercase()).unwrap_or_default();
                    let cat = orch.marketplace_catalog();
                    println!("XyzCode 全生态插件市场目录（共 {} 款，兼容 MCP / plugin.json / SKILL.md / IDE Rules / VSIX）：", cat.len());
                    for it in cat.iter().filter(|x| {
                        q.is_empty()
                            || x.id.to_lowercase().contains(&q)
                            || x.name.to_lowercase().contains(&q)
                            || x.summary.to_lowercase().contains(&q)
                    }) {
                        println!(
                            "  [{:8}] {:26} {:16} · {} — {}",
                            it.trust_status.label_zh(),
                            it.id,
                            it.format.compat_badge(),
                            it.name,
                            it.summary
                        );
                    }
                }
                "list" => {
                    let list = orch.installed_plugins();
                    println!("已安装插件 ({} 个)：", list.len());
                    for p in list {
                        println!(
                            "  [{} | {} | {}] {} ({}) — 风险分 {}/100",
                            if p.enabled { "启用" } else { "停用" },
                            p.audit.trust_status.label_zh(),
                            p.sandbox.label_zh(),
                            p.spec.name,
                            p.spec.id,
                            p.audit.risk_score
                        );
                    }
                }
                "audit" => {
                    let target = args[2..].join(" ");
                    let (spec, audit) = if let Some(found) = orch
                        .marketplace_catalog()
                        .into_iter()
                        .find(|x| x.id == target.trim())
                    {
                        let a = orch.audit_plugin_spec(&found);
                        (found, a)
                    } else {
                        orch.parse_and_audit_custom_plugin(&target)?
                    };
                    println!("插件安全审计报告：{} ({})", spec.name, spec.source_ecosystem);
                    println!(
                        "  信任等级: {} | 风险评分: {}/100 | 推荐模式: {}",
                        audit.trust_status.label_zh(),
                        audit.risk_score,
                        audit.recommended_sandbox.label_zh()
                    );
                    println!("  申请权限: {}", audit.requested_permissions.join(" · "));
                    println!("  安全结论: {}", audit.summary_zh);
                    for f in &audit.findings {
                        println!("    - [{}] {}: {}（建议：{}）", f.severity.label_zh(), f.title, f.detail, f.mitigation);
                    }
                }
                "install" => {
                    let allow_unreviewed = args.iter().any(|a| a == "--allow-unreviewed");
                    let force_sandbox = args.iter().any(|a| a == "--sandbox");
                    let raw_parts: Vec<&str> = args[2..]
                        .iter()
                        .filter(|a| !a.starts_with("--"))
                        .map(String::as_str)
                        .collect();
                    let target = raw_parts.join(" ");
                    let (spec, audit) = if let Some(found) = orch
                        .marketplace_catalog()
                        .into_iter()
                        .find(|x| x.id == target.trim())
                    {
                        let a = orch.audit_plugin_spec(&found);
                        (found, a)
                    } else {
                        orch.parse_and_audit_custom_plugin(&target)?
                    };
                    let sb = if force_sandbox {
                        PluginSandboxLevel::StrictSandbox
                    } else {
                        audit.recommended_sandbox
                    };
                    match orch.install_marketplace_plugin(spec, &target, sb, allow_unreviewed) {
                        Ok(rec) => {
                            println!(
                                "安装成功：{} [{} | {}]",
                                rec.spec.name,
                                rec.audit.trust_status.label_zh(),
                                rec.sandbox.label_zh()
                            );
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                            for f in &audit.findings {
                                eprintln!("  ⚠ [{}] {}: {}", f.severity.label_zh(), f.title, f.detail);
                            }
                            eprintln!("提示：如确认来源可信，请追加 `--allow-unreviewed --sandbox` 自由安装。");
                            std::process::exit(3);
                        }
                    }
                }
                "toggle" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    let rec = orch.toggle_marketplace_plugin(id)?;
                    println!("插件「{}」已切换为：{}", rec.spec.name, if rec.enabled { "启用" } else { "停用" });
                }
                "export" => {
                    println!("{}", orch.export_plugins_stack_json());
                }
                "remove" => {
                    let id = args.get(2).map(String::as_str).unwrap_or("");
                    let name = orch.uninstall_marketplace_plugin(id)?;
                    println!("已卸载并清理插件「{}」", name);
                }
                _ => {
                    println!("用法: xyzcode plugin [catalog [q]|list|audit <id-or-src>|install <id-or-src> [--allow-unreviewed] [--sandbox]|toggle <id>|remove <id>]");
                }
            }
        }
        _ => {
            eprintln!("未知子命令: `{}`", cmd);
            print_help();
            std::process::exit(2);
        }
    }
    Ok(())
}
