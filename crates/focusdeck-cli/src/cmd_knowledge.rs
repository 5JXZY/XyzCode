//! CLI subcommand handlers for Knowledge, Radar, Review, Cognitive Lenses, Wellness & Domain Vocab.

use crate::cli_common::{
    check_subcmd_help, fail_err, fail_usage, is_help_flag, parse_positive_i64, parse_snooze_hours,
    require_joined, require_non_empty,
};
use anyhow::Result;
use focusdeck_core::github_radar::GitHubPriorityBucket;
use focusdeck_core::local_gateway::DEFAULT_GATEWAY_PORT;
use focusdeck_core::orchestrator::FocusOrchestrator;

pub async fn handle_github_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode github [status|token <pat|clear>|watch <owner/repo>|unwatch <owner/repo>|sync [--notify]|list [p0|p1|all|muted]|snooze <repo#n> [24h|7d]|mute <repo#n>|unmute <repo#n>|reset-mutes|user <login>|demo [--notify]]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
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
        Some("token") => {
            let tok = require_non_empty(args.get(2), "用法: xyzcode github token <PAT | clear>");
            if tok == "clear" {
                orch.clear_github_token()?;
                println!("✓ 已清除本地保存的 GitHub Token");
            } else {
                let masked = orch.save_github_token(tok)?;
                println!("✓ 已安全写入本地隐私围栏存储 ({})，可立即运行 `xyzcode github sync --notify`", masked);
            }
        }
        Some("watch") => {
            let repo = require_non_empty(args.get(2), "用法: xyzcode github watch <owner/repo>");
            let cfg = orch.watch_github_repo(repo)?;
            println!("✓ 已加入重点监控仓库列表：{:?}", cfg.watched_repos);
        }
        Some("unwatch") => {
            let repo = require_non_empty(args.get(2), "用法: xyzcode github unwatch <owner/repo>");
            let cfg = orch.unwatch_github_repo(repo)?;
            println!("✓ 已移出监控仓库，当前列表：{:?}", cfg.watched_repos);
        }
        Some("sync") => {
            let notify = args.iter().any(|a| a == "--notify" || a == "-n");
            let snap = orch.sync_github_radar(notify).await?;
            println!("✓ GitHub 同步与 7 维智能分诊完成（账号: {} · 来源: {}）", snap.viewer_login, snap.token_source);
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
                    it.bucket.short_tag(), it.score, it.key, it.item.kind.zh_label(),
                    it.item.title, it.reasons.join("；"), it.suggested_action
                );
            }
        }
        Some("demo") => {
            let notify = args.iter().any(|a| a == "--notify" || a == "-n");
            let snap = orch.load_github_radar_demo(notify)?;
            println!(
                "✓ 已加载 GitHub 防漏雷达演示数据（P0 {} · P1 {} · P2 {} · 智能降噪 {}）",
                snap.p0_count, snap.p1_count, snap.p2_count, snap.muted_count
            );
            for it in &snap.items {
                println!(
                    "- [{} · {:>3}分 · {}] {} ({}) {}",
                    it.bucket.zh_label(), it.score, it.overlook_risk_label,
                    it.key, it.item.kind.zh_label(), it.item.title
                );
                println!("    判断依据: {} | 建议: {}", it.reasons.join("；"), it.suggested_action);
            }
        }
        Some("list") => {
            let flt = args.get(2).map(String::as_str).unwrap_or("actionable");
            let Some(snap) = orch.latest_github_radar_snapshot() else {
                println!("暂无雷达缓存，请先运行 `xyzcode github sync` 或 `xyzcode github demo`。");
                return Ok(());
            };
            let shown: Vec<_> = snap.items.iter().filter(|x| match flt {
                "p0" => x.bucket == GitHubPriorityBucket::P0Critical,
                "p1" => x.bucket == GitHubPriorityBucket::P1ActionNeeded,
                "muted" => x.bucket == GitHubPriorityBucket::Muted,
                "all" => true,
                "actionable" => matches!(x.bucket, GitHubPriorityBucket::P0Critical | GitHubPriorityBucket::P1ActionNeeded),
                other => fail_usage(&format!("未知过滤条件 `{}`（支持 actionable|p0|p1|all|muted）", other)),
            }).collect();
            println!("=== ◆ GitHub 防漏雷达队列 ({} · 展示 {} 条) ===", flt, shown.len());
            for it in shown {
                println!("- [{} · {}分] {} ({}) {}", it.bucket.short_tag(), it.score, it.key, it.item.kind.zh_label(), it.item.title);
                println!("    依据: {} | 动作: {} | {}", it.reasons.join("；"), it.suggested_action, it.item.html_url);
            }
        }
        Some("snooze") => {
            let key = require_non_empty(args.get(2), "用法: xyzcode github snooze <owner/repo#num> [24h|7d]");
            let hours = match args.get(3) {
                Some(dur) => parse_snooze_hours(dur).unwrap_or_else(|e| fail_usage(&e)),
                None => 24,
            };
            let _ = orch.snooze_github_item(key, hours)?;
            println!("✓ 已将 `{}` 延后 {} 小时提醒", key, hours);
        }
        Some("mute") => {
            let key = require_non_empty(args.get(2), "用法: xyzcode github mute <owner/repo#num>");
            let _ = orch.mute_github_item(key, true)?;
            println!("✓ 已永久静音 `{}`", key);
        }
        Some("unmute") => {
            let key = require_non_empty(args.get(2), "用法: xyzcode github unmute <owner/repo#num>");
            let _ = orch.mute_github_item(key, false)?;
            println!("✓ 已恢复监控 `{}`", key);
        }
        Some("reset-mutes") => {
            let _ = orch.reset_github_mutes_and_snoozes()?;
            println!("✓ 已清除所有延后与静音标记并重新分诊队列");
        }
        Some("user") => {
            let login = args.get(2).map(String::as_str).unwrap_or("").trim().trim_start_matches('@');
            let mut cfg = orch.github_radar_config();
            cfg.username = login.to_string();
            orch.save_github_radar_config(&cfg)?;
            println!("✓ 已设置 GitHub 用户名: {}", if login.is_empty() { "自动识别" } else { login });
        }
        Some(other) => fail_usage(&format!("未知 github 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}

pub fn handle_review_cmd(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode review [workspace | compare | estimate | delegate | scan [dir]]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    match args.get(1).map(String::as_str) {
        None | Some("workspace" | "run") => {
            let snap = orch.run_hybrid_workspace_review();
            println!("=== ◆ XyzCode v{} 确定性混合审阅 ({}) ===", env!("CARGO_PKG_VERSION"), snap.id);
            let sha_prefix: String = snap.rule_config_sha256.chars().take(8).collect();
            println!(
                "规则指纹: #{} | 亲和分组: {} | 机密路径拦截: {} 个",
                sha_prefix, snap.groups.len(), snap.skipped_secrets.len()
            );
            println!("{}", snap.brief.summary_line);
            for g in &snap.groups {
                println!(
                    "  [{}] ({} · ~{} tok): {}",
                    g.group_id, g.rationale,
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
                        f.severity.zh_label(), f.category,
                        if f.protected_subject { "|受保护" } else { "" },
                        f.path, f.line, f.title, f.content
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
        Some("compare") => match orch.compare_latest_two_reviews() {
            Some(cmp) => println!(
                "=== 跨轮审阅四象限对比 ===\n✓ 已修复 Resolved: {}\n● 仍未修 Persisting: {}\n+ 新引入 New: {}\n○ 未复查 NotReviewed: {}",
                cmp.resolved.len(), cmp.persisting.len(), cmp.new.len(), cmp.not_reviewed.len()
            ),
            None => println!("至少需要两次审阅快照才能执行四象限对比（请先运行两次 `xyzcode review`）。"),
        },
        Some("estimate") => {
            let snap = orch.estimate_hybrid_workspace_review();
            let sha_prefix: String = snap.estimate.rule_config_sha256.chars().take(8).collect();
            println!(
                "Token 地板预估：{} 文件 / {} 亲和组 | 输入 ~{} + 输出 ~{} ≈ 总计 ~{} tokens (rule_sha=#{})",
                snap.estimate.files, snap.estimate.groups,
                focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.input_tokens),
                focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.output_tokens),
                focusdeck_core::hybrid_review::format_human_tokens(snap.estimate.total_tokens),
                sha_prefix
            );
        }
        Some("delegate") => println!("{}", orch.build_delegate_review_bundle()),
        Some("scan") => {
            let dir = args.get(2).map(String::as_str).unwrap_or(".");
            let (n, secrets) = orch.scan_directory_secret_audit(dir);
            println!("目录扫描完成: 可审文件 {} 个 | 硬围栏拦截机密路径 {} 个 {:?}", n, secrets.len(), secrets);
        }
        Some(other) => fail_usage(&format!("未知 review 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_memory_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode memory [status|retain [type] <text>|recall <q>|reflect <q>|retract <id>|restore <id>|pages [slug]|sync|archeology|export [path]|import <path>|connect [all|claude|codex|cursor]]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    let meta = orch.ensure_active_memory_bank();
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            let units = orch.store.list_memory_units(&meta.bank_id, 500);
            let obs = orch.store.list_observations(&meta.bank_id);
            let ents = orch.store.list_entities(&meta.bank_id);
            let dirs = orch.store.list_directives(&meta.bank_id);
            let pages = orch.store.list_living_pages(&meta.bank_id);
            println!("=== ◈ XyzCode 纯 Rust 认识论记忆大脑 ({}) ===", meta.name);
            println!("Bank ID: {} | 世代: {} | 只读: {}", meta.bank_id, meta.generation_id, meta.read_only);
            println!("{}", meta.disposition.prompt_hint());
            println!("记忆单元: {} | 观察认知: {} | 规范实体: {} | 硬指令: {} | 活体页: {}", units.len(), obs.len(), ents.len(), dirs.len(), pages.len());
        }
        Some("retain") => {
            let known_type = args.get(2).map(|s| s.to_ascii_lowercase()).filter(|s| {
                matches!(s.as_str(), "world" | "experience" | "constraint" | "dead_end" | "deadend" | "procedural" | "muscle")
            });
            let (ftype, content) = if let Some(ref ft) = known_type {
                (focusdeck_core::epistemic_memory::MemoryFactType::parse(ft), args.get(3..).map(|s| s.join(" ")).unwrap_or_default())
            } else {
                (focusdeck_core::epistemic_memory::MemoryFactType::World, args.get(2..).map(|s| s.join(" ")).unwrap_or_default())
            };
            if content.trim().is_empty() {
                fail_usage("用法: xyzcode memory retain [world|experience|constraint|dead_end|procedural] <记忆内容>");
            }
            let (unit, def, verdict) = orch.epistemic_retain(
                None, ftype, &content, "cli_retain", vec!["scope:main".into(), "source:cli".into()], None, None, None,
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
                println!("✓ 已写入记忆 [{}] {} · 分类: {} · {}", u.fact_type.zh_label(), u.id, verdict_zh, defense_zh);
            } else {
                println!("× 记忆已被隐私防线阻断或去重跳过 · {}", defense_zh);
            }
        }
        Some("recall") => {
            let q = require_joined(&args[2..], "用法: xyzcode memory recall <关键词或自然语言查询>");
            let (units, trace) = orch.epistemic_recall(None, &q, None, 8, false);
            println!("=== ✦ 4 路召回 ({:.2}ms | 命中 {} 条 | 时间窗: {}) ===", trace.elapsed_ms, units.len(), trace.temporal_window.as_deref().unwrap_or("全量"));
            for (i, u) in units.iter().enumerate() {
                println!("{}. [{}|{}] {}", i + 1, u.fact_type.zh_label(), u.id, u.content);
            }
        }
        Some("reflect") => {
            let q = require_joined(&args[2..], "用法: xyzcode memory reflect <反思主题>");
            println!("{}", orch.epistemic_reflect(None, &q));
        }
        Some("retract") => {
            let uid = require_non_empty(args.get(2), "用法: xyzcode memory retract <unit_id>");
            let n = orch.epistemic_retract(uid)?;
            println!("已撤销 `{}`，自动洗净 {} 张活体知识页的过期引用。", uid, n);
        }
        Some("restore") => {
            let uid = require_non_empty(args.get(2), "用法: xyzcode memory restore <unit_id>");
            let links = orch.epistemic_restore(uid)?;
            println!("已恢复 `{}`，重建 {} 条因果边。", uid, links);
        }
        Some("pages") => {
            if let Some(slug) = args.get(2) {
                if let Some(md) = orch.read_living_page_markdown(None, slug) {
                    println!("{}", md);
                } else {
                    fail_err(&format!("未找到活体知识页 `{}`", slug));
                }
            } else {
                for p in orch.store.list_living_pages(&meta.bank_id) {
                    println!("- {:14} | v{} | {} ({})", p.slug, p.version, p.title, p.page_type);
                }
            }
        }
        Some("sync") => {
            let rep = orch.epistemic_sync_mirror(None, None, true)?;
            println!("活体知识页只读镜像同步完成: {} | 总页数 {} | 写入 {} | 未变 {} | 纠偏漂移 {} | 清理 {}", rep.dir, rep.total_pages, rep.written, rep.unchanged, rep.reverted_drift, rep.removed);
        }
        Some("archeology") => println!("Git 历史隐性决策考古完成：新增沉淀 {} 条约定与踩坑记录。", orch.epistemic_run_git_archeology(None)),
        Some("export") => {
            let out = serde_json::to_string_pretty(&orch.export_active_xyzbrain(None)?)?;
            if let Some(path) = args.get(2) {
                std::fs::write(path, &out)?;
                println!("已导出无凭证 .xyzbrain 便携大脑至 {}", path);
            } else {
                println!("{}", out);
            }
        }
        Some("import") => {
            let path = require_non_empty(args.get(2), "用法: xyzcode memory import <file.xyzbrain.json> [target_bank_id]");
            let raw = std::fs::read_to_string(path)?;
            let imported = orch.import_xyzbrain_json(&raw, args.get(3).map(String::as_str))?;
            println!("已导入 .xyzbrain 大脑: {} ({})", imported.name, imported.bank_id);
        }
        Some("connect") => println!("{}", orch.generate_mcp_connect_snippet(args.get(2).map(String::as_str).unwrap_or("all"), DEFAULT_GATEWAY_PORT)),
        Some(other) => fail_usage(&format!("未知 memory 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}

pub fn handle_lens_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode lens [list | set <id> | base <id> | clear | handbook | sync | ablation]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            let st = orch.active_cognitive_lenses();
            println!("当前思维透镜: 常驻={} | 本轮={} | 自动建议={}", st.base_lens.as_deref().unwrap_or("无"), st.turn_lens.as_deref().unwrap_or("无"), st.auto_suggest);
            for stage in focusdeck_core::cognitive_lens::LensStage::all() {
                println!("\n{}", stage.title());
                for l in focusdeck_core::cognitive_lens::lenses_by_stage(*stage) {
                    println!("  {:02} {} ({}) — {}", l.index, l.name, l.id, l.motto);
                }
            }
        }
        Some("set") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode lens set <lens_id>");
            println!("本轮思维透镜已更新为: {}", orch.set_turn_cognitive_lens(Some(id))?.turn_lens.as_deref().unwrap_or("无"));
        }
        Some("base") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode lens base <lens_id>");
            println!("常驻思维底色已更新为: {}", orch.set_base_cognitive_lens(Some(id))?.base_lens.as_deref().unwrap_or("无"));
        }
        Some("clear") => {
            let _ = orch.set_turn_cognitive_lens(None)?;
            println!("已清除本轮思维透镜");
        }
        Some("handbook") => println!("{}", focusdeck_core::cognitive_lens::render_compound_handbook_markdown(&orch.list_compound_rules())),
        Some("sync") => println!("已同步个人复利手册至: {}", orch.sync_compound_handbook_to_workspace()?.display()),
        Some("ablation") => {
            let rep = orch.run_rule_ablation_audit();
            println!(
                "XyzCode 规则消融体检: 共审计 {} 条 | 保留 {} | 建议删减 {} | 建议转硬锁/Hook {} | 预计回收 ~{} tok",
                rep.total_audited, rep.keep_count, rep.prune_count, rep.hook_upgrade_count, rep.estimated_tokens_reclaimable
            );
            for it in &rep.items {
                println!("  [{}] {} ({}字 · 命中{}次) — {}", it.verdict.label_zh(), it.label, it.char_count, it.hit_count, it.reason);
            }
        }
        Some(other) => fail_usage(&format!("未知 lens 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}

pub fn handle_wellness_cmd(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode wellness [status | break | snooze [minutes] | mute]";
    if check_subcmd_help(args, USAGE) {
        return;
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            let pol = orch.wellness_policy();
            let s = orch.wellness_summary();
            println!(
                "XyzCode 贴心作息守护 ({}) | 连续专注: {} | 今日累计: {} | 今日休息: {} 次 | 久坐阈值: {}m | 熬夜起始: {:02}:00",
                if pol.enabled { "开启" } else { "关闭" },
                focusdeck_core::wellness::format_duration_zh(s.continuous_mins),
                focusdeck_core::wellness::format_duration_zh(s.today_mins),
                s.breaks_taken_today, pol.continuous_focus_mins, pol.late_night_hour
            );
        }
        Some("break") => println!("{}", orch.take_wellness_break()),
        Some("snooze") => {
            let m = match args.get(2) {
                Some(raw) => parse_positive_i64(raw, "延后分钟数").unwrap_or_else(|e| fail_usage(&e)),
                None => 30,
            };
            orch.snooze_wellness(m);
            println!("已延后 {} 分钟后再提醒", m);
        }
        Some("mute") => {
            orch.mute_wellness_today();
            println!("已开启今日作息提醒静默");
        }
        Some(other) => fail_usage(&format!("未知 wellness 子命令 `{}`\n{}", other, USAGE)),
    }
}

pub fn handle_vocab_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode vocab [list | upgrade <draft> | lint <sample> | bible [get | set <text> | clear]]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    let kit = orch.active_domain_vocab();
    match args.get(1).map(String::as_str) {
        None | Some("list") => {
            println!("{}（共 {} 块积木 · {} 种目标方言）", kit.title, kit.items.len(), kit.targets.len());
            if !kit.targets.is_empty() {
                let ts: Vec<&str> = kit.targets.iter().map(|t| t.label).collect();
                println!("目标输出方言: {}", ts.join(" | "));
            }
            for slot in focusdeck_core::domain_vocab::VocabSlot::ALL {
                println!("\n[{}]", kit.slot_labels[slot.index()]);
                for it in kit.items_in_slot(slot) {
                    println!("  - {:18} | {}（参考：{}）", it.label, it.plain_zh, it.reference_ex);
                }
            }
        }
        Some("upgrade") => {
            let draft = require_joined(&args[2..], "用法: xyzcode vocab upgrade <口语草稿>");
            match orch.detect_input_vernacular_upgrade(&draft) {
                Some(s) => {
                    println!("检测到口语表达 [{}]: {}", s.detected_phrase, s.hint_zh);
                    println!("--- 升级后行家表达 ---\n{}", s.upgraded_prompt);
                }
                None => println!("当前草稿未命中口语模糊词（或已包含行家规格），当前职业词典：{}", kit.title),
            }
        }
        Some("lint") => {
            let sample = require_joined(&args[2..], "用法: xyzcode vocab lint <待质检文本或代码片段>");
            let hits = orch.lint_active_domain_output(&sample);
            if hits.is_empty() {
                println!("✓ 0-Token 行业质检通过（0 条告警）");
            } else {
                println!("⚠ 命中 {} 条行业红线提醒：", hits.len());
                for h in hits {
                    println!("  - [{}] {} → {}", h.code, h.title, h.fix_hint);
                }
            }
        }
        Some("bible") => {
            const BIBLE_USAGE: &str = "用法: xyzcode vocab bible [get | set <内容> | clear]";
            if args.get(2).is_some_and(|s| is_help_flag(s)) {
                println!("{}", BIBLE_USAGE);
                return Ok(());
            }
            let meta = orch.active_anchor_bible_meta();
            match args.get(2).map(String::as_str) {
                None | Some("get") => {
                    let cur = orch.get_anchor_bible();
                    println!("=== {} ===\n{}", meta.title, if cur.is_empty() { "（未锁定，可用 `xyzcode vocab bible set <内容>` 锁定）" } else { &cur });
                }
                Some("set") => {
                    let val = require_joined(&args[3..], "用法: xyzcode vocab bible set <锁定内容>");
                    orch.set_anchor_bible(&val)?;
                    println!("✓ 已锁定「{}」：{}", meta.title, val);
                }
                Some("clear") => {
                    orch.set_anchor_bible("")?;
                    println!("✓ 已清空当前职业的锁定圣经");
                }
                Some(other) => fail_usage(&format!("未知 bible 子命令 `{}`\n{}", other, BIBLE_USAGE)),
            }
        }
        Some(other) => fail_usage(&format!("未知 vocab 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}
