//! CLI subcommand handlers for Context Bank, Oracle, Packs, Vault, Gateway, Pairing, Notify & MCP Client.

use crate::cli_common::{
    check_subcmd_help, env_vault_passphrase, fail_err, fail_usage, parse_gateway_bind_args,
    require_joined, require_non_empty, ENV_VAULT_PASSPHRASE,
};
use anyhow::Result;
use focusdeck_core::capabilities::PackMode;
use focusdeck_core::context_bank::{distill_context_l0, BankCategory};
use focusdeck_core::local_gateway::{
    create_scoped_api_token, generate_remote_pairing_code, list_api_tokens, list_paired_devices,
    revoke_api_token, revoke_paired_device,
};
use focusdeck_core::notify::NotifyEventKind;
use focusdeck_core::oracle::{format_eta_range, MoveCondition, MoveStatus};
use focusdeck_core::orchestrator::FocusOrchestrator;
use std::path::Path;
use std::sync::Arc;

pub fn handle_oracle(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode oracle [status | compare <prompt> | pack <target> [title] | queue <target> <on_success|on_fail|hold> <cmd>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            let cal = orch.oracle_calibration();
            let tasks = orch.store.list_tasks();
            let moves = orch.list_speculative_moves(None);
            let pending_moves = moves.iter().filter(|m| m.status == MoveStatus::Pending).count();
            println!(
                "=== XyzCode 任务预言机 & 提前出招雷达 (样本 {} · 误差 ±{:.0}s · 命中率 {}%) ===",
                cal.samples, cal.mae_secs, cal.accuracy_pct()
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
            Ok(())
        }
        Some("compare") => {
            let prompt = require_joined(&args[2..], "用法: xyzcode oracle compare <任务描述>");
            let scs = orch.compare_oracle_scenarios(&prompt, &[], &[]);
            println!("=== XyzCode 预言机 3 策略对比 (0 Token) ===");
            for sc in scs {
                println!(
                    "- [{}] ETA ~{}s | ~{:.1}k τ | 预计通过 {}% — {}",
                    sc.label, sc.eta_p50_secs, sc.expected_tau as f64 / 1000.0, sc.pass_pct, sc.note
                );
            }
            Ok(())
        }
        Some("pack") => {
            let target = args.get(2).map(String::as_str).unwrap_or("coordinator");
            let title = if args.len() > 3 { args[3..].join(" ") } else { String::new() };
            match orch.save_speculative_queue_to_bank(target, &title) {
                Ok(e) => {
                    println!("已将 `{}` 的预排连招打包存入上下文银行: #{} ({})", target, e.shortcut, e.title);
                    Ok(())
                }
                Err(e) => fail_err(&format!("打包失败: {}", e)),
            }
        }
        Some("queue") => enqueue_move(orch, &args[2..], "用法: xyzcode oracle queue <task_id|coordinator> <on_success|on_fail|hold> <下轮指令>"),
        Some(other) => fail_usage(&format!("未知 oracle 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_queue(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode queue <task_id|coordinator> <on_success|on_fail|hold> <下轮指令>";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    enqueue_move(orch, &args[1..], USAGE)
}

fn enqueue_move(orch: &FocusOrchestrator, rest: &[String], usage: &str) -> Result<()> {
    if rest.len() < 3 {
        fail_usage(usage);
    }
    let target = rest[0].as_str();
    let Some(cond) = MoveCondition::from_cli(&rest[1]) else {
        fail_usage("触发条件必须为 on_success | on_fail | hold");
    };
    let prompt = require_joined(&rest[2..], usage);
    let mv = orch.enqueue_speculative_move(target, cond, &prompt)?;
    println!(
        "已挂入提前出招队列 Step +{} [{}] -> {}: {}",
        mv.step_order, mv.condition.label(), mv.target_id, mv.prompt
    );
    Ok(())
}

pub fn handle_draft_oracle(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode draft-oracle <打算执行的任务描述>";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    let prompt = require_joined(&args[1..], USAGE);
    let pred = orch.predict_draft_oracle(&prompt, &[], &[], orch.default_compute_spec().profile);
    let scenarios = orch.compare_oracle_scenarios(&prompt, &[], &[]);
    println!("=== 派单前 0-Token 草案预言 ===");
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
        println!(
            "  [{}] {} | ETA ~{}s | {:.1}k τ | 通过 {}% — {}",
            sc.label, sc.badge, sc.eta_p50_secs, sc.expected_tau as f64 / 1000.0, sc.pass_pct, sc.note
        );
    }
    for r in pred.risk_reasons {
        println!("- 风险/建议: {}", r);
    }
}

pub fn handle_bank(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode bank [list | search <q> | add <shortcut> <title> <text> | distill <text> | pack [list|<id>] | dedup | export [path] | import [path]]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            let list = orch.list_bank_entries();
            println!("=== XyzCode 上下文银行 ({} 条可复用资产) ===", list.len());
            for e in list {
                let pin = if e.pinned { "★ " } else { "" };
                println!("- {}#{:<14} [{}] {} (使用 {} 次)", pin, e.shortcut, e.category.label(), e.title, e.use_count);
            }
            let habits = orch.list_habit_candidates();
            if !habits.is_empty() {
                println!("\n[习惯候选 ({} 条重复 ≥3 次)]", habits.len());
                for h in habits {
                    println!("- ({}次) #{} -> {}", h.count, h.suggested_shortcut, h.phrase);
                }
            }
            Ok(())
        }
        Some("search") => {
            let q = require_joined(&args[2..], "用法: xyzcode bank search <关键词>");
            for e in orch.search_bank_entries(&q, 10) {
                println!("#{} [{}] {}\n  {}\n", e.shortcut, e.category.label(), e.title, e.content);
            }
            Ok(())
        }
        Some("add") => {
            if args.len() < 5 {
                fail_usage("用法: xyzcode bank add <shortcut> <title> <content>");
            }
            let body = require_joined(&args[4..], "用法: xyzcode bank add <shortcut> <title> <content>");
            let e = orch.save_bank_entry(None, &args[2], &args[3], BankCategory::Snippet, &body, false, vec![], false, 0)?;
            println!("已存入上下文银行: #{} ({})", e.shortcut, e.title);
            Ok(())
        }
        Some("distill") => {
            let raw = require_joined(&args[2..], "用法: xyzcode bank distill <text>");
            let rpt = distill_context_l0(&raw);
            println!(
                "抽丝剥茧完成: {} -> {} 字符 (压缩 {}% · 省约 {} Token)\n{}",
                rpt.original_chars, rpt.distilled_chars, rpt.saved_pct, rpt.estimated_tokens_saved, rpt.distilled_text
            );
            Ok(())
        }
        Some("export") => {
            let p = orch.export_bank_json(args.get(2).map(Path::new))?;
            println!("已导出团队共享上下文银行: {}", p.display());
            Ok(())
        }
        Some("pack" | "packs" | "install-pack") => {
            let pid = args.get(2).map(String::as_str).unwrap_or("list");
            if pid == "list" {
                println!("=== 精选行业上下文资产包 (4 套) ===");
                for pk in focusdeck_core::context_bank::builtin_domain_packs() {
                    println!("- {:<16} {} ({} 条) — {}", pk.id, pk.name, pk.entries.len(), pk.tagline);
                }
                Ok(())
            } else {
                match orch.install_bank_domain_pack(pid) {
                    Ok(n) => {
                        println!("已从行业包 `{}` 导入 {} 条上下文资产", pid, n);
                        Ok(())
                    }
                    Err(e) => fail_err(&format!("导入失败: {}", e)),
                }
            }
        }
        Some("dedup" | "dups") => {
            let dups = orch.find_bank_duplicates();
            if dups.is_empty() {
                println!("0-Token 语义体检通过：上下文银行中无高度重复资产。");
            } else {
                println!("发现 {} 组高度相似资产 (Jaccard ≥ 58%):", dups.len());
                for d in dups {
                    println!("- 保留 #{} vs 重复 #{} (相似度 {}%)", d.keep_shortcut, d.drop_shortcut, d.similarity_pct);
                }
            }
            Ok(())
        }
        Some("import") => {
            let n = orch.import_bank_json(args.get(2).map(Path::new))?;
            println!("已导入 {} 条上下文银行资产", n);
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 bank 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_bank_stats(orch: &FocusOrchestrator, args: &[String]) {
    if check_subcmd_help(args, "用法: xyzcode bank-stats") {
        return;
    }
    let st = orch.bank_stats();
    println!(
        "上下文银行统计: 资产 {} 条（置顶 {} / 本仓 {}）| 累计复用 {} 次 | 预计节省 ~{} Token",
        st.total_entries, st.pinned_count, st.repo_scoped_count, st.total_uses, st.estimated_tokens_saved
    );
}

pub fn handle_pack(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode pack [list | set <id> <always|manifest|off>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            println!("=== 能力包三态加载清单 ===");
            for pk in orch.list_capability_packs() {
                println!(
                    "- {:22} [{}] {} — {}",
                    pk.def.id, pk.mode.label_zh(), pk.def.title, pk.def.one_line_summary
                );
            }
            Ok(())
        }
        Some("set") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode pack set <id> <always|manifest|off>");
            let mode_s = require_non_empty(args.get(3), "用法: xyzcode pack set <id> <always|manifest|off>");
            let Some(mode) = PackMode::parse_loose(mode_s) else {
                fail_usage(&format!("无效模式（支持 always / manifest / off）: {}", mode_s));
            };
            orch.set_capability_pack_mode(id, mode)?;
            println!("已将能力包 `{}` 设置为 {}", id, mode.label_zh());
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 pack 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_vault(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode vault [status | set [passphrase] <NAME> <VALUE> | list [passphrase] | delete [passphrase] <NAME>]\n提示: 推荐通过环境变量 `XYZCODE_VAULT_PASSPHRASE` 传入主口令，避免命令行明文暴露。";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            println!(
                "加密保险箱: {} | 路径: {}",
                if orch.vault_exists() { "已初始化" } else { "未创建" },
                orch.state_dir.join("secrets.vault").display()
            );
            Ok(())
        }
        Some("set") => {
            let (pass, name, val) = match (args.len(), env_vault_passphrase()) {
                (4, Some(env_pass)) => (env_pass, args[2].as_str(), args[3].as_str()),
                (5, _) => (args[2].clone(), args[3].as_str(), args[4].as_str()),
                _ => fail_usage(&format!(
                    "用法: xyzcode vault set <NAME> <VALUE> (需设 {}) 或 xyzcode vault set <passphrase> <NAME> <VALUE>",
                    ENV_VAULT_PASSPHRASE
                )),
            };
            if name.trim().is_empty() || val.trim().is_empty() {
                fail_usage("密钥名与密钥值不能为空");
            }
            orch.vault_unlock(&pass)?;
            let meta = orch.vault_set_secret(name, val, "cli")?;
            println!("已加密存入 $XYZ_SECRET_{} ({})", meta.name, meta.masked_preview);
            Ok(())
        }
        Some("list") => {
            let pass = match args.get(2) {
                Some(p) if !p.trim().is_empty() => p.clone(),
                _ => env_vault_passphrase().unwrap_or_else(|| {
                    fail_usage(&format!(
                        "用法: xyzcode vault list [passphrase]（推荐设置环境变量 {}）",
                        ENV_VAULT_PASSPHRASE
                    ))
                }),
            };
            orch.vault_unlock(&pass)?;
            for m in orch.vault_list_meta() {
                println!("- $XYZ_SECRET_{}  {}  ({})", m.name, m.masked_preview, m.updated_at);
            }
            Ok(())
        }
        Some("delete") => {
            let (pass, name) = match (args.len(), env_vault_passphrase()) {
                (3, Some(env_pass)) => (env_pass, args[2].as_str()),
                (4, _) => (args[2].clone(), args[3].as_str()),
                _ => fail_usage(&format!(
                    "用法: xyzcode vault delete <NAME> (需设 {}) 或 xyzcode vault delete <passphrase> <NAME>",
                    ENV_VAULT_PASSPHRASE
                )),
            };
            if name.trim().is_empty() {
                fail_usage("待删除的密钥名不能为空");
            }
            orch.vault_unlock(&pass)?;
            if orch.vault_delete_secret(name)? {
                println!("已删除密钥 $XYZ_SECRET_{}", name.trim().to_ascii_uppercase());
                Ok(())
            } else {
                fail_err(&format!("未找到密钥 `{}`", name))
            }
        }
        Some(other) => fail_usage(&format!("未知 vault 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub async fn handle_gateway(orch: &Arc<FocusOrchestrator>, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode gateway [start [--port <N> | --bind <host:port> | <port>] | token [label] [--scopes <csv>] | tokens | revoke <id>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        Some("start") => {
            let bind = parse_gateway_bind_args(&args[2..]).unwrap_or_else(|e| fail_usage(&e));
            let addr = orch.start_gateway(Some(&bind)).await?;
            println!("XyzCode 本地 API & MCP 网关已启动: http://{} (按 Ctrl+C 停止)", addr);
            tokio::signal::ctrl_c().await?;
            orch.stop_gateway();
            Ok(())
        }
        Some("token") => {
            let mut label: Option<String> = None;
            let mut custom_scopes: Option<Vec<String>> = None;
            let mut i = 2usize;
            while i < args.len() {
                let a = args[i].as_str();
                if a == "--scopes" {
                    let raw = args
                        .get(i + 1)
                        .map(String::as_str)
                        .unwrap_or_else(|| fail_usage("用法: xyzcode gateway token [label] --scopes <read,chat,bank,oracle,approval,memory_write>"));
                    let parsed: Vec<String> = raw
                        .split(',')
                        .map(|s| s.trim().to_ascii_lowercase())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if parsed.is_empty() {
                        fail_usage("--scopes 不能为空（例如: --scopes read,bank）");
                    }
                    custom_scopes = Some(parsed);
                    i += 2;
                } else if let Some(raw) = a.strip_prefix("--scopes=") {
                    let parsed: Vec<String> = raw
                        .split(',')
                        .map(|s| s.trim().to_ascii_lowercase())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if parsed.is_empty() {
                        fail_usage("--scopes 不能为空（例如: --scopes=read,bank）");
                    }
                    custom_scopes = Some(parsed);
                    i += 1;
                } else if a.starts_with("--") {
                    fail_usage(&format!("未知参数 `{}`\n{}", a, USAGE));
                } else if label.is_none() {
                    label = Some(a.to_string());
                    i += 1;
                } else {
                    fail_usage(&format!("多余参数 `{}`\n{}", a, USAGE));
                }
            }
            let scopes = custom_scopes.unwrap_or_else(|| {
                vec![
                    "read".into(),
                    "chat".into(),
                    "bank".into(),
                    "oracle".into(),
                    "approval".into(),
                    "memory_write".into(),
                ]
            });
            let created = create_scoped_api_token(
                &orch.state_dir,
                label.as_deref().unwrap_or("cli-client"),
                scopes,
            )?;
            println!("令牌 ID: {}", created.record.id);
            println!("作用域: {:?}", created.record.scopes);
            println!("一次性明文（请立即保存）: {}", created.plaintext_token);
            Ok(())
        }
        Some("revoke") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode gateway revoke <token_id>");
            if revoke_api_token(&orch.state_dir, id)? {
                println!("已吊销令牌 `{}`", id);
                Ok(())
            } else {
                fail_err(&format!("未找到该令牌: {}", id))
            }
        }
        None | Some("tokens") => {
            let tokens = list_api_tokens(&orch.state_dir);
            println!("=== 本地 API/MCP 网关令牌 ({} 个) ===", tokens.len());
            for t in tokens {
                println!(
                    "- {} | {} | {} | scopes={:?} | {}",
                    t.id, t.label, t.token_prefix, t.scopes,
                    if t.revoked { "已吊销" } else { "有效" }
                );
            }
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 gateway 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_pair(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode pair [code | list | revoke <device_id>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        Some("list") => {
            let (ticket, devs) = list_paired_devices(&orch.state_dir);
            if let Some(tk) = ticket {
                println!("当前有效 6 位配对码: {} (过期: {})", tk.code, tk.expires_at);
            }
            for d in devs {
                println!("- {} | {} | {}", d.device_id, d.device_name, if d.revoked { "已吊销" } else { "已配对" });
            }
            Ok(())
        }
        Some("revoke") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode pair revoke <device_id>");
            if revoke_paired_device(&orch.state_dir, id)? {
                println!("已吊销远端设备 `{}`", id);
                Ok(())
            } else {
                fail_err(&format!("未找到该设备: {}", id))
            }
        }
        None | Some("code") => {
            let tk = generate_remote_pairing_code(&orch.state_dir)?;
            println!("6 位一次性配对码 (5 分钟有效): {}", tk.code);
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 pair 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_notify(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode notify [inbox | policy | test]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    match args.get(1).map(String::as_str) {
        Some("test") => {
            let rec = orch.dispatch_notification(
                NotifyEventKind::SystemTest,
                "XyzCode CLI 提醒自测",
                "站内箱、桌面弹窗与外部渠道策略联调完成。",
            );
            println!("已发送测试提醒 (#{}) -> {}", rec.id, rec.delivery_results.join(" | "));
        }
        Some("policy") => {
            let pol = orch.notify_policy();
            println!(
                "提醒策略: 桌面弹窗={} | 站内箱={} | L2={} | 高危={} | 免打扰={} ({:02}:00-{:02}:00, 高危穿透={})",
                pol.desktop_popup_enabled, pol.in_app_feed_enabled, pol.on_l2_decision,
                pol.on_high_stakes, pol.quiet_hours_enabled, pol.quiet_start_hour,
                pol.quiet_end_hour, pol.urgent_bypass_quiet
            );
        }
        None | Some("inbox") => {
            let inbox = orch.list_notifications();
            println!("=== 站内通知箱 ({} 条，未读 {} 条) ===", inbox.len(), orch.unread_notification_count());
            for n in inbox.iter().take(10) {
                println!("- [{}|{}] {} — {}", n.kind.label_zh(), if n.read { "已读" } else { "未读" }, n.title, n.body);
            }
        }
        Some(other) => fail_usage(&format!("未知 notify 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_mcp_client(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode mcp-client [list | import <file.json> | probe <id>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        Some("import") => {
            let file = require_non_empty(args.get(2), "用法: xyzcode mcp-client import <file.json>");
            let raw = std::fs::read_to_string(file)?;
            match orch.import_external_mcp_json(&raw) {
                Ok(added) => {
                    println!("已导入 {} 个外部 MCP Server", added.len());
                    Ok(())
                }
                Err(e) => fail_err(&format!("导入失败: {}", e)),
            }
        }
        Some("probe") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode mcp-client probe <server_id>");
            match orch.probe_external_mcp(id) {
                Ok(u) => {
                    println!("MCP「{}」探测成功：{}", u.name, u.last_status);
                    Ok(())
                }
                Err(e) => fail_err(&format!("探测失败: {}", e)),
            }
        }
        None | Some("list") => {
            let list = orch.list_external_mcp_servers();
            println!("=== 外部 MCP Client ({} 个) ===", list.len());
            for s in list {
                println!(
                    "- [{}|{}] {} ({}) | {} 工具 | {}",
                    s.id, s.mode.label_zh(), s.name, s.transport.label(), s.cached_tools.len(), s.last_status
                );
            }
            Ok(())
        }
        Some(other) => fail_usage(&format!("未知 mcp-client 子命令 `{}`\n{}", other, USAGE)),
    }
}
