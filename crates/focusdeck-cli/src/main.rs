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
            println!("FocusDeck Studio (Pure Rust v1.1.0 · MITNC-1.0)");
            println!("工作区: {}", orch.workspace_dir().display());
            println!("模式: {:?} | 职业包: {}", orch.mode(), orch.profession_id());
            println!("活跃 Worker: {} | 待拍板 L2: {} | 总任务: {}", active, unread_l2, tasks.len());
            println!(
                "真实 ROI: 一次通过率 {}% | 单次成功成本 {} τ | 浪费率 {}% | ACI 节省 {} chars",
                roi.first_pass_rate_pct, roi.avg_tau_per_accepted, roi.waste_ratio_pct, roi.aci_chars_saved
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
        _ => {
            println!("FocusDeck Studio CLI (100% Pure Rust)");
            println!("子命令: status | chat <msg> | recall <query> | decay | evolve | digest | drivers");
        }
    }
    Ok(())
}
