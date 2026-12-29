//! `xyzcode plugin ...` CLI subcommand handler (catalog, list, audit, install, toggle, export, remove).

use crate::cli_common::{check_subcmd_help, fail_usage, require_joined, require_non_empty};
use anyhow::Result;
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::plugin_marketplace::{
    PluginCatalogItem, PluginSandboxLevel, PluginSecurityAudit,
};

fn resolve_plugin_target(
    orch: &FocusOrchestrator,
    target: &str,
) -> Result<(PluginCatalogItem, PluginSecurityAudit)> {
    if let Some(found) = orch
        .marketplace_catalog()
        .into_iter()
        .find(|x| x.id == target.trim())
    {
        let a = orch.audit_plugin_spec(&found);
        Ok((found, a))
    } else {
        orch.parse_and_audit_custom_plugin(target)
    }
}

pub fn handle_plugin_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode plugin [catalog [q] | list | audit <id-or-src> | install <id-or-src> [--allow-unreviewed] [--sandbox] | toggle <id> | export | remove <id>]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        Some("catalog") => {
            let q = args.get(2).map(|s| s.to_lowercase()).unwrap_or_default();
            let cat = orch.marketplace_catalog();
            println!(
                "XyzCode 全生态插件市场目录（共 {} 款，兼容 MCP / plugin.json / SKILL.md / IDE Rules / VSIX）：",
                cat.len()
            );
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
        None | Some("list") => {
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
        Some("audit") => {
            let target = require_joined(&args[2..], "用法: xyzcode plugin audit <id-or-src>");
            let (spec, audit) = resolve_plugin_target(orch, &target)?;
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
        Some("install") => {
            let allow_unreviewed = args.iter().any(|a| a == "--allow-unreviewed");
            let force_sandbox = args.iter().any(|a| a == "--sandbox");
            let target: String = args[2..]
                .iter()
                .filter(|a| !a.starts_with("--"))
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            if target.trim().is_empty() {
                fail_usage("用法: xyzcode plugin install <id-or-src> [--allow-unreviewed] [--sandbox]");
            }
            let (spec, audit) = resolve_plugin_target(orch, &target)?;
            let sb = if force_sandbox { PluginSandboxLevel::StrictSandbox } else { audit.recommended_sandbox };
            match orch.install_marketplace_plugin(spec, &target, sb, allow_unreviewed) {
                Ok(rec) => println!("安装成功：{} [{} | {}]", rec.spec.name, rec.audit.trust_status.label_zh(), rec.sandbox.label_zh()),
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
        Some("toggle") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode plugin toggle <plugin_id>");
            let rec = orch.toggle_marketplace_plugin(id)?;
            println!("插件「{}」已切换为：{}", rec.spec.name, if rec.enabled { "启用" } else { "停用" });
        }
        Some("export") => println!("{}", orch.export_plugins_stack_json()),
        Some("remove") => {
            let id = require_non_empty(args.get(2), "用法: xyzcode plugin remove <plugin_id>");
            let name = orch.uninstall_marketplace_plugin(id)?;
            println!("已卸载并清理插件「{}」", name);
        }
        Some(other) => fail_usage(&format!("未知 plugin 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}
