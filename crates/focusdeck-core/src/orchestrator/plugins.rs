//! XyzCode Universal Plugin Marketplace Orchestrator API.

use super::FocusOrchestrator;
use crate::companion::CompanionAction;
use crate::plugin_marketplace::{
    audit_plugin_security, builtin_marketplace_catalog, export_installed_plugins_json,
    install_plugin, load_installed_plugins, parse_universal_plugin_source,
    parse_universal_plugin_sources, toggle_installed_plugin, uninstall_plugin,
    update_plugin_sandbox, InstalledPlugin, PluginCatalogItem, PluginSandboxLevel,
    PluginSecurityAudit,
};
use anyhow::Result;

impl FocusOrchestrator {
    pub fn marketplace_catalog(&self) -> Vec<PluginCatalogItem> {
        builtin_marketplace_catalog()
    }

    pub fn installed_plugins(&self) -> Vec<InstalledPlugin> {
        load_installed_plugins(&self.store)
    }

    pub fn audit_plugin_spec(&self, spec: &PluginCatalogItem) -> PluginSecurityAudit {
        audit_plugin_security(spec)
    }

    pub fn parse_and_audit_custom_plugin(
        &self,
        raw_input: &str,
    ) -> Result<(PluginCatalogItem, PluginSecurityAudit)> {
        let spec = parse_universal_plugin_source(raw_input)?;
        let audit = audit_plugin_security(&spec);
        Ok((spec, audit))
    }

    pub fn parse_and_audit_custom_plugins(
        &self,
        raw_input: &str,
    ) -> Result<Vec<(PluginCatalogItem, PluginSecurityAudit)>> {
        let specs = parse_universal_plugin_sources(raw_input)?;
        Ok(specs
            .into_iter()
            .map(|s| {
                let a = audit_plugin_security(&s);
                (s, a)
            })
            .collect())
    }

    pub fn install_marketplace_plugin(
        &self,
        spec: PluginCatalogItem,
        raw_source: &str,
        sandbox: PluginSandboxLevel,
        acknowledge_unreviewed_risk: bool,
    ) -> Result<InstalledPlugin> {
        let ws = self.workspace_dir();
        let rec = install_plugin(
            &self.store,
            &ws,
            spec,
            raw_source,
            sandbox,
            acknowledge_unreviewed_risk,
        )?;
        // Live Pet Companion synergy: Guard stance for unreviewed/sandboxed plugins, Celebrate for verified!
        if self.companion_state().adopted {
            let is_warn = rec.audit.trust_status.requires_security_warning();
            if let Ok(mut rt) = self.companion_rt.lock() {
                if is_warn {
                    rt.trigger_action(
                        CompanionAction::Guarding,
                        Some(format!(
                            "已为未审插件「{}」套上{}，我替主人盯着！",
                            rec.spec.name,
                            rec.sandbox.label_zh()
                        )),
                        5,
                        false,
                        8,
                    );
                } else {
                    rt.trigger_action(
                        CompanionAction::Celebrating,
                        Some(format!("新插件「{}」装备就绪，战斗力升级~", rec.spec.name)),
                        8,
                        false,
                        8,
                    );
                    rt.heart_pop_until =
                        Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
                }
            }
            let _ = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::CraftOrVerify);
        }
        Ok(rec)
    }

    pub fn toggle_marketplace_plugin(&self, plugin_id: &str) -> Result<InstalledPlugin> {
        toggle_installed_plugin(&self.store, plugin_id)
    }

    pub fn set_marketplace_plugin_sandbox(
        &self,
        plugin_id: &str,
        sandbox: PluginSandboxLevel,
    ) -> Result<InstalledPlugin> {
        update_plugin_sandbox(&self.store, plugin_id, sandbox)
    }

    pub fn uninstall_marketplace_plugin(&self, plugin_id: &str) -> Result<String> {
        let ws = self.workspace_dir();
        uninstall_plugin(&self.store, &ws, plugin_id)
    }

    pub fn export_plugins_stack_json(&self) -> String {
        export_installed_plugins_json(&self.store)
    }

    pub fn probe_installed_mcp_plugin(&self, plugin_id: &str) -> std::result::Result<String, String> {
        let list = self.installed_plugins();
        let rec = list
            .into_iter()
            .find(|x| x.spec.id == plugin_id)
            .ok_or_else(|| format!("未找到已安装插件: {}", plugin_id))?;
        let mid = rec
            .linked_mcp_id
            .ok_or_else(|| "该插件不是 MCP 服务，无需网络/进程探测".to_string())?;
        let probed = self.probe_external_mcp(&mid)?;
        Ok(format!(
            "「{}」连通正常：发现 {} 个工具（{}）",
            rec.spec.name,
            probed.cached_tools.len(),
            probed.last_status
        ))
    }
}
