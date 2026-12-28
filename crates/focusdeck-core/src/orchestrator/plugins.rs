//! XyzCode Universal Plugin Marketplace Orchestrator API.

use super::FocusOrchestrator;
use crate::plugin_marketplace::{
    audit_plugin_security, builtin_marketplace_catalog, install_plugin, load_installed_plugins,
    parse_universal_plugin_source, toggle_installed_plugin, uninstall_plugin,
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

    pub fn install_marketplace_plugin(
        &self,
        spec: PluginCatalogItem,
        raw_source: &str,
        sandbox: PluginSandboxLevel,
        acknowledge_unreviewed_risk: bool,
    ) -> Result<InstalledPlugin> {
        let ws = self.workspace_dir();
        install_plugin(
            &self.store,
            &ws,
            spec,
            raw_source,
            sandbox,
            acknowledge_unreviewed_risk,
        )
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
}
