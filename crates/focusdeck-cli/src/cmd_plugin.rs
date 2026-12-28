//! `xyzcode plugin ...` CLI subcommand handler (catalog, list, audit, install, toggle, export, remove).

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
    let sub = args.get(1).map(String::as_str).unwrap_or("list");
    match sub {
        "catalog" => {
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
        "install" => {
            let allow_unreviewed = args.iter().any(|a| a == "--allow-unreviewed");
            let force_sandbox = args.iter().any(|a| a == "--sandbox");
            let target: String = args[2..]
                .iter()
                .filter(|a| !a.starts_with("--"))
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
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
        "toggle" => {
            let id = args.get(2).map(String::as_str).unwrap_or("");
            let rec = orch.toggle_marketplace_plugin(id)?;
            println!("插件「{}」已切换为：{}", rec.spec.name, if rec.enabled { "启用" } else { "停用" });
        }
        "export" => println!("{}", orch.export_plugins_stack_json()),
        "remove" => {
            let id = args.get(2).map(String::as_str).unwrap_or("");
            let name = orch.uninstall_marketplace_plugin(id)?;
            println!("已卸载并清理插件「{}」", name);
        }
        _ => println!("用法: xyzcode plugin [catalog [q]|list|audit <id-or-src>|install <id-or-src> [--allow-unreviewed] [--sandbox]|toggle <id>|export|remove <id>]"),
    }
    Ok(())
}
