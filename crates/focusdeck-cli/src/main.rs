//! FocusDeck Studio First-Class Pure-Rust CLI (`focusdeck` — Orca CLI Parity!).
//!
//! Commands:
//!   focusdeck status            - Show workspace, mode, active tasks, L2 queue & Real ROI
//!   focusdeck chat <message>    - Send a message on the permanent continuous Steward/Direct thread
//!   focusdeck recall <query>    - Search SQLite FTS5 verbatim history across months
//!   focusdeck decay             - Run Harness Decay Subtraction Audit (Goldmine #5)
//!   focusdeck evolve            - Run L5 Self-Harness Proposal from execution traces
//!   focusdeck digest            - Generate 0-Token Markdown Work Digest
//!   focusdeck drivers           - Detect installed local external CLIs (dsh/codex/gemini/opencode)

use anyhow::Result;
use focusdeck_core::agent::discover_cli_drivers;
use focusdeck_core::git::{create_named_worktree, git_commit_all, list_git_worktrees};
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::types::COORDINATOR_SESSION_ID;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    let orch = FocusOrchestrator::open(None, None)?;

    match cmd {
        "status" => {
            let tasks = orch.store.list_tasks();
            let active = tasks.iter().filter(|t| t.status.is_active()).count();
            let unread_l2 = orch.store.list_outbox(true).len();
            let roi = orch.compute_roi();
            let tel = orch.get_decoupled_telemetry();
            let spec = orch.default_compute_spec();
            println!("FocusDeck Studio (Pure Rust v1.1.0 · MITNC-1.0)");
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
                eprintln!("用法: focusdeck chat <你的指令>");
                std::process::exit(1);
            }
            let reply = orch.send_chat(&text, None, None).await?;
            println!("[{}] {}", reply.model_label.unwrap_or_default(), reply.content);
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
            println!("=== FocusDeck Studio 全链路健康体检 (Pure Rust v1.1.0) ===");
            println!("[OK] 工作区: {} (Git Worktrees: {})", cwd.display(), wts.len());
            println!("[{}] BYOK 模型提供商: {} 个已配置", if provs.is_empty() { "WARN" } else { "OK" }, provs.len());
            println!("[OK] 本机外部 CLI 驱动: {} / {} 已就绪", installed_clis, drivers.len());
            println!("[{}] 规则防腐减法体检: {} 条待精简规则", if decay.is_empty() { "OK" } else { "WARN" }, decay.len());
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
                eprintln!("用法: focusdeck new-worktree <branch_name> [setup_cmd]");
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
            println!("已导出无密便携配置 (Orca Dotfiles 规范): {}", path.display());
        }
        "import-settings" => {
            let s = orch.import_portable_settings(args.get(1).map(std::path::Path::new))?;
            println!("已导入便携配置 v{}（职业包: {} · 推理档位: {}）", s.version, s.profession_id, s.reasoning_effort.label());
        }
        _ => {
            println!("FocusDeck Studio CLI (100% Pure Rust · Orca CLI Parity)");
            println!("子命令: status | doctor | models | drivers | worktrees | new-worktree <branch> [setup] | commit <msg> | chat <msg> | recall <query> | decay | evolve | digest | telemetry | fork <turn> | gc-checkpoints [keep] | export-settings | import-settings");
        }
    }
    Ok(())
}
