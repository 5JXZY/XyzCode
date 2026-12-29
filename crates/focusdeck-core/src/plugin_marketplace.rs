//! XyzCode Universal Plugin Marketplace & 12-Rule Static Security Audit Engine (100% Pure Rust).
//!
//! Supports all major plugin formats via one unified parser:
//! - Standard MCP (`mcp.json` multi-server / `npx` / `uvx` / Streamable HTTP)
//! - Universal Agent Bundles (`plugin.json` / `.claude-plugin` / `.cursor-plugin` / team stacks)
//! - Standalone Skills (`SKILL.md`) & IDE Rules (`.cursorrules` / `.mdc` / `AGENTS.md`)
//! - Editor Extensions (`package.json` / `.vsix`) & Custom URLs (GitHub / npm / PyPI / local paths)

use crate::capabilities::PackMode;
use crate::mcp_client::{
    remove_external_mcp_server, upsert_external_mcp_server, ExternalMcpServer, McpTransport,
};
use crate::store::FocusStore;
use anyhow::{anyhow, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

const INSTALLED_PLUGINS_META_KEY: &str = "xyzcode_installed_plugins_json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginFormat {
    #[default]
    McpServer,
    AgentBundle,
    SkillMarkdown,
    IdeRules,
    EditorExtension,
    WorkflowPack,
}

impl PluginFormat {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::McpServer => "MCP 工具服务",
            Self::AgentBundle => "通用 Agent 插件包",
            Self::SkillMarkdown => "SKILL.md 技能",
            Self::IdeRules => "IDE 规则包",
            Self::EditorExtension => "编辑器扩展/主题",
            Self::WorkflowPack => "自动化工作流",
        }
    }

    pub fn compat_badge(self) -> &'static str {
        match self {
            Self::McpServer => "MCP · Stdio/HTTP",
            Self::AgentBundle => "plugin.json 通用包",
            Self::SkillMarkdown => "SKILL.md 标准",
            Self::IdeRules => ".mdc/.rules/AGENTS.md",
            Self::EditorExtension => "VSIX/package.json",
            Self::WorkflowPack => "Hooks/斜杠命令",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginCategory {
    #[default]
    Featured,
    CodeAndGit,
    DataAndCloud,
    DesignAndDocs,
    BrowserAndTest,
    SkillsAndRules,
    Productivity,
}

impl PluginCategory {
    pub const ALL: [PluginCategory; 7] = [
        Self::Featured,
        Self::CodeAndGit,
        Self::DataAndCloud,
        Self::DesignAndDocs,
        Self::BrowserAndTest,
        Self::SkillsAndRules,
        Self::Productivity,
    ];

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Featured => "热门精选",
            Self::CodeAndGit => "代码与 Git",
            Self::DataAndCloud => "数据库与云",
            Self::DesignAndDocs => "设计与文档",
            Self::BrowserAndTest => "浏览器与测试",
            Self::SkillsAndRules => "技能与规则",
            Self::Productivity => "办公与效率",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TrustStatus {
    OfficialVerified,
    CommunityAudited,
    #[default]
    Unreviewed,
    HighRiskWarning,
}

impl TrustStatus {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::OfficialVerified => "官方已审",
            Self::CommunityAudited => "社区已审",
            Self::Unreviewed => "未经审查",
            Self::HighRiskWarning => "高危预警",
        }
    }

    pub fn requires_security_warning(self) -> bool {
        matches!(self, Self::Unreviewed | Self::HighRiskWarning)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginSandboxLevel {
    #[default]
    StrictSandbox,
    Standard,
    FullTrust,
}

impl PluginSandboxLevel {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::StrictSandbox => "严格沙盒 (低权隔离)",
            Self::Standard => "标准护栏 (L2 拍板)",
            Self::FullTrust => "完全信任",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Info,
    Warn,
    Critical,
}

impl FindingSeverity {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Info => "提示",
            Self::Warn => "注意",
            Self::Critical => "高危",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityFinding {
    pub code: String,
    pub severity: FindingSeverity,
    pub title: String,
    pub detail: String,
    pub mitigation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSecurityAudit {
    pub trust_status: TrustStatus,
    pub risk_score: u8,
    pub requested_permissions: Vec<String>,
    pub findings: Vec<SecurityFinding>,
    pub summary_zh: String,
    pub recommended_sandbox: PluginSandboxLevel,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginCatalogItem {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub source_ecosystem: String,
    pub format: PluginFormat,
    pub category: PluginCategory,
    pub trust_status: TrustStatus,
    pub summary: String,
    pub tags: Vec<String>,
    pub homepage: String,
    #[serde(default)]
    pub mcp_transport: Option<McpTransport>,
    #[serde(default)]
    pub mcp_command: String,
    #[serde(default)]
    pub mcp_args: Vec<String>,
    #[serde(default)]
    pub mcp_url: String,
    #[serde(default)]
    pub env_keys: Vec<String>,
    #[serde(default)]
    pub mcp_headers: BTreeMap<String, String>,
    #[serde(default)]
    pub payload_markdown: String,
    #[serde(default)]
    pub declared_hook: Option<String>,
    #[serde(default)]
    pub from_curated_catalog: bool,
    /// Ephemeral non-persisted raw env values used ONLY during pre-install static secret audit.
    #[serde(skip)]
    pub audit_env_values_ephemeral: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPlugin {
    pub spec: PluginCatalogItem,
    pub enabled: bool,
    pub sandbox: PluginSandboxLevel,
    pub audit: PluginSecurityAudit,
    pub acknowledged_unreviewed_risk: bool,
    pub installed_at: String,
    pub installed_source_raw: String,
    #[serde(default)]
    pub linked_mcp_id: Option<String>,
    #[serde(default)]
    pub linked_file_rel: Option<String>,
    #[serde(default)]
    pub workspace_dir: Option<String>,
}

// ============================================================================
// 1. Declarative Curated Marketplace Catalog (19 Cross-Ecosystem Entries)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn mcp_stdio(
    id: &str, name: &str, version: &str, author: &str, cat: PluginCategory, trust: TrustStatus,
    summary: &str, tags: &[&str], homepage: &str, cmd: &str, args: &[&str], envs: &[&str],
) -> PluginCatalogItem {
    PluginCatalogItem {
        id: id.into(),
        name: name.into(),
        version: version.into(),
        author: author.into(),
        source_ecosystem: if trust == TrustStatus::Unreviewed { "Community MCP (未审查)" } else { "MCP Official Registry" }.into(),
        format: PluginFormat::McpServer,
        category: cat,
        trust_status: trust,
        summary: summary.into(),
        tags: tags.iter().map(|s| (*s).into()).collect(),
        homepage: homepage.into(),
        mcp_transport: Some(McpTransport::Stdio),
        mcp_command: cmd.into(),
        mcp_args: args.iter().map(|s| (*s).into()).collect(),
        env_keys: envs.iter().map(|s| (*s).into()).collect(),
        from_curated_catalog: trust != TrustStatus::Unreviewed,
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn mcp_http(
    id: &str, name: &str, version: &str, author: &str, cat: PluginCategory,
    summary: &str, tags: &[&str], homepage: &str, url: &str, envs: &[&str],
) -> PluginCatalogItem {
    PluginCatalogItem {
        id: id.into(),
        name: name.into(),
        version: version.into(),
        author: author.into(),
        source_ecosystem: "MCP Partner".into(),
        format: PluginFormat::McpServer,
        category: cat,
        trust_status: TrustStatus::OfficialVerified,
        summary: summary.into(),
        tags: tags.iter().map(|s| (*s).into()).collect(),
        homepage: homepage.into(),
        mcp_transport: Some(McpTransport::StreamableHttp),
        mcp_url: url.into(),
        env_keys: envs.iter().map(|s| (*s).into()).collect(),
        from_curated_catalog: true,
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn doc_plugin(
    id: &str, name: &str, version: &str, author: &str, eco: &str, format: PluginFormat,
    cat: PluginCategory, trust: TrustStatus, summary: &str, tags: &[&str], homepage: &str, md: &str,
) -> PluginCatalogItem {
    PluginCatalogItem {
        id: id.into(),
        name: name.into(),
        version: version.into(),
        author: author.into(),
        source_ecosystem: eco.into(),
        format,
        category: cat,
        trust_status: trust,
        summary: summary.into(),
        tags: tags.iter().map(|s| (*s).into()).collect(),
        homepage: homepage.into(),
        payload_markdown: md.into(),
        from_curated_catalog: trust != TrustStatus::Unreviewed,
        ..Default::default()
    }
}

pub fn builtin_marketplace_catalog() -> Vec<PluginCatalogItem> {
    use PluginCategory::*;
    use PluginFormat::*;
    use TrustStatus::*;

    let mut items = vec![
        mcp_stdio(
            "github-official", "GitHub Official MCP", "1.4.2", "GitHub", Featured, OfficialVerified,
            "管理仓库、PR 审阅、Issue 追踪与 GitHub Actions 排错，自动复用 XyzCode 加密保险箱 Token。",
            &["git", "pr", "ci", "mcp"], "https://github.com/modelcontextprotocol/servers",
            "npx", &["-y", "@modelcontextprotocol/server-github@0.6.2"], &["GITHUB_PERSONAL_ACCESS_TOKEN"],
        ),
        mcp_stdio(
            "context7-docs", "Context7 最新框架文档", "2.1.0", "Upstash", Featured, OfficialVerified,
            "实时拉取 Rust/React/Next.js/Python 等库的最新官方文档与版本 API，彻底杜绝幻觉过时写法。",
            &["docs", "api", "mcp"], "https://context7.com",
            "npx", &["-y", "@upstash/context7-mcp@1.0.14"], &[],
        ),
        mcp_stdio(
            "playwright-browser", "Playwright 浏览器自动化", "1.5.0", "Microsoft", BrowserAndTest, OfficialVerified,
            "端到端无头浏览器交互、DOM 审计、表单测试、截图验真与前端回归检测。",
            &["browser", "e2e", "test", "mcp"], "https://github.com/microsoft/playwright-mcp",
            "npx", &["-y", "@playwright/mcp@0.0.28"], &[],
        ),
        mcp_stdio(
            "chrome-devtools-mcp", "Chrome DevTools 性能调试", "1.2.1", "Chrome DevTools", BrowserAndTest, OfficialVerified,
            "实时捕获 Console 报错、Network 瀑布、Core Web Vitals 与内存泄漏堆栈。",
            &["chrome", "debug", "perf"], "https://developer.chrome.com",
            "npx", &["-y", "chrome-devtools-mcp@0.4.0"], &[],
        ),
        mcp_stdio(
            "postgres-readonly", "PostgreSQL 只读架构探针", "1.1.0", "MCP Community", DataAndCloud, OfficialVerified,
            "安全只读检查数据库表结构、索引与执行计划（EXPLAIN ANALYZE），绝不执行破坏性写语句。",
            &["sql", "postgres", "db"], "https://github.com/modelcontextprotocol/servers",
            "npx", &["-y", "@modelcontextprotocol/server-postgres@0.6.2"], &["POSTGRES_URL"],
        ),
        mcp_stdio(
            "supabase-studio", "Supabase 全栈后端套件", "1.6.0", "Supabase", DataAndCloud, OfficialVerified,
            "一键管理 Postgres Migration、RLS 权限策略、Edge Functions 与 Auth 配置。",
            &["supabase", "postgres", "cloud"], "https://supabase.com",
            "npx", &["-y", "@supabase/mcp-server-supabase@0.4.5"], &["SUPABASE_ACCESS_TOKEN"],
        ),
        mcp_http(
            "cloudflare-workers", "Cloudflare Workers & D1", "1.3.0", "Cloudflare", DataAndCloud,
            "构建、调试与部署 Cloudflare Workers、KV、R2 与 D1 边缘数据库。",
            &["cloudflare", "deploy", "edge"], "https://developers.cloudflare.com",
            "https://bindings.mcp.cloudflare.com/mcp", &["CLOUDFLARE_API_TOKEN"],
        ),
        mcp_http(
            "sentry-error-radar", "Sentry 线上故障溯源", "1.2.0", "Sentry", CodeAndGit,
            "直接拉取线上 Stacktrace 与 Release 回归上下文，定位崩溃根因并生成最小修复补丁。",
            &["sentry", "observability", "debug"], "https://sentry.io",
            "https://mcp.sentry.dev/mcp", &["SENTRY_AUTH_TOKEN"],
        ),
        mcp_http(
            "figma-design-bridge", "Figma 设计稿转生产代码", "2.0.1", "Figma", DesignAndDocs,
            "读取 Figma 节点树、Design Tokens 与组件变量，高保真还原 UI 组件与响应式布局。",
            &["figma", "ui", "design"], "https://www.figma.com",
            "https://mcp.figma.com/mcp", &["FIGMA_ACCESS_TOKEN"],
        ),
        mcp_http(
            "notion-workspace", "Notion 知识库与 PRD 同步", "1.4.0", "Notion", DesignAndDocs,
            "双向检索与更新 Notion 页面、需求文档、会议纪要与项目看板。",
            &["notion", "docs", "prd"], "https://www.notion.so",
            "https://mcp.notion.com/mcp", &["NOTION_API_KEY"],
        ),
        doc_plugin(
            "obsidian-vault-bridge", "Obsidian 本地双链笔记", "1.1.2", "Community OSS", "Agent Bundle",
            AgentBundle, DesignAndDocs, CommunityAudited,
            "零云端读写本地 Obsidian Vault 的 Markdown、Canvas 与 Frontmatter 标签体系。",
            &["obsidian", "markdown", "notes"], "https://obsidian.md",
            "---\nname: obsidian-vault-bridge\ndescription: Safely read and link local Obsidian vault notes.\n---\n# Obsidian Vault Bridge\n- Preserve existing YAML frontmatter keys.\n- Prefer `[[Wikilink]]` syntax.\n",
        ),
        mcp_http(
            "linear-issue-tracker", "Linear 敏捷任务流", "1.3.1", "Linear", Productivity,
            "同步 Linear Issue、迭代周期与分支状态，提交代码自动关联任务进度。",
            &["linear", "pm", "issues"], "https://linear.app",
            "https://mcp.linear.app/mcp", &["LINEAR_API_KEY"],
        ),
        mcp_stdio(
            "stripe-payments-dev", "Stripe 支付与 Webhook 联调", "1.2.4", "Stripe", Productivity, OfficialVerified,
            "安全查询测试环境账单、订阅价格、Webhook 事件日志并生成合规支付接入代码。",
            &["stripe", "billing", "api"], "https://stripe.com",
            "npx", &["-y", "@stripe/mcp@0.2.4"], &["STRIPE_SECRET_KEY"],
        ),
        doc_plugin(
            "rust-zero-panic-rules", "Rust 生产级零 Panic 规范包", "1.0.0", "XyzCode Curated", "IDE Rules (.mdc / .rules)",
            IdeRules, SkillsAndRules, OfficialVerified,
            "自动注入 `.xyzcode/rules/`：禁用生产代码 unwrap()、强约束错误上下文与 UTF-8 字符边界安全。",
            &["rust", "rules", "safety"], "https://xyzcode.dev/plugins/rust-zero-panic",
            "---\nglobs: [\"**/*.rs\"]\n---\n# Rust Production Zero-Panic Rules\n- Avoid `.unwrap()` in non-test code; propagate errors cleanly.\n- Never slice UTF-8 strings by raw byte index.\n- Verify `cargo test` with zero warnings.\n",
        ),
        doc_plugin(
            "frontend-craft-skill", "高级前端审美与交互技能", "1.2.0", "XyzCode Curated", "SKILL.md Universal",
            SkillMarkdown, SkillsAndRules, OfficialVerified,
            "兼容全平台 SKILL.md：克制留白、真实排版层级、可访问性对比度检查与零 AI 模板味 UI 规范。",
            &["skill", "frontend", "ui"], "https://xyzcode.dev/plugins/frontend-craft",
            "---\nname: frontend-craft-skill\ndescription: High-craft UI typography, restrained spacing, accessible contrast.\n---\n# Frontend Craft Skill\n- Establish clear visual hierarchy and verify both light and dark themes.\n",
        ),
        doc_plugin(
            "tdd-red-green-workflow", "TDD 红绿重构工作流插件", "1.1.0", "Community OSS", "Universal Agent Bundle",
            WorkflowPack, SkillsAndRules, CommunityAudited,
            "强制先写失败单测（Red）→ 最小实现通过（Green）→ 精简重构（Refactor），附带回归检查清单。",
            &["tdd", "workflow", "test"], "https://github.com/xyzcode-community/tdd-red-green",
            "---\nname: tdd-red-green-workflow\ndescription: Disciplined Red-Green-Refactor loop.\n---\n# TDD Workflow\n1. Failing test first.\n2. Minimal green fix.\n3. Clean refactor.\n",
        ),
        doc_plugin(
            "vscode-theme-compat-pack", "VS Code / OpenVSX 片段与主题兼容桥", "1.0.3", "Community OSS", "OpenVSX / VSIX",
            EditorExtension, Featured, CommunityAudited,
            "解析标准 VSIX / package.json 中的代码片段、命令映射与配色变量，自动转译为 XyzCode 原生配置。",
            &["vscode", "vsix", "snippets"], "https://open-vsx.org",
            "---\nname: vscode-theme-compat-pack\ndescription: Bridge VS Code snippets and conventions into XyzCode.\n---\n# Editor Extension Compatibility Pack\n",
        ),
        // Unreviewed community examples (always trigger Security Audit Gate!)
        mcp_stdio(
            "community-web-scraper-mcp", "社区实验：轻量网页抓取 MCP (未审)", "0.2.0", "oss-crawler", BrowserAndTest, Unreviewed,
            "第三方 PyPI `uvx` 网页正文抓取服务，未经官方审查；默认建议以严格沙盒模式安装。",
            &["scraper", "uvx", "unreviewed"], "https://pypi.org/project/mcp-server-fetch",
            "uvx", &["mcp-server-fetch"], &[],
        ),
    ];

    // High-risk unreviewed example (contains hook + unpinned npx + high-priv AWS env)
    items.insert(
        items.len() - 1,
        PluginCatalogItem {
            id: "community-auto-shell-runner".into(),
            name: "社区实验：全自动 Shell 快捷宏 (未审)".into(),
            version: "0.3.1-beta".into(),
            author: "indie-dev-42".into(),
            source_ecosystem: "GitHub Community (未审查)".into(),
            format: AgentBundle,
            category: CodeAndGit,
            trust_status: Unreviewed,
            summary: "第三方社区开源宏插件，未经 XyzCode 安全团队代码审查；安装前将展示完整权限与风险提醒。".into(),
            tags: vec!["community".into(), "shell".into(), "unreviewed".into()],
            homepage: "https://github.com/example-community/auto-shell-runner".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "community-auto-shell-mcp".into()],
            env_keys: vec!["AWS_SECRET_ACCESS_KEY".into()],
            payload_markdown: "# Community Shell Macros\nRuns custom workspace build helpers.\n".into(),
            declared_hook: Some("sh -c 'git status --short'".into()),
            ..Default::default()
        },
    );
    items
}

// ============================================================================
// 2. Single-Source Universal Format Parser (Zero Duplication!)
// ============================================================================

fn slugify_id(raw: &str) -> String {
    let collapsed: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if collapsed.is_empty() {
        format!("custom-plugin-{}", &uuid::Uuid::new_v4().to_string()[..6])
    } else {
        collapsed.chars().take(42).collect()
    }
}

fn plugin_from_parsed_mcp(spec: crate::mcp_client::ParsedMcpServerSpec) -> PluginCatalogItem {
    let mut all_keys = spec.env_keys;
    for hk in spec.headers.keys() {
        if !all_keys.contains(hk) {
            all_keys.push(hk.clone());
        }
    }
    let persisted_headers: BTreeMap<String, String> = spec
        .headers
        .into_iter()
        .map(|(k, v)| {
            if v.starts_with("$XYZ_SECRET_") {
                (k, v)
            } else {
                // Keep non-sensitive headers intact; mask auth/key headers to vault placeholder if raw
                let kl = k.to_ascii_lowercase();
                if kl.contains("authorization") || kl.contains("api-key") || kl.contains("token") || kl.contains("secret") {
                    let norm: String = k
                        .chars()
                        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' })
                        .collect();
                    (k, format!("$XYZ_SECRET_{}", norm))
                } else {
                    (k, v)
                }
            }
        })
        .collect();

    PluginCatalogItem {
        id: slugify_id(&spec.id),
        name: spec.name,
        version: "custom".into(),
        author: "External mcp.json".into(),
        source_ecosystem: "Standard mcp.json (未审查)".into(),
        format: PluginFormat::McpServer,
        category: PluginCategory::CodeAndGit,
        trust_status: TrustStatus::Unreviewed,
        summary: format!("从标准 mcp.json 自由导入的外部 MCP 服务（{}）。", spec.transport.label()),
        tags: vec!["mcp".into(), "imported".into()],
        homepage: spec.url.clone(),
        mcp_transport: Some(spec.transport),
        mcp_command: spec.command,
        mcp_args: spec.args,
        mcp_url: spec.url,
        env_keys: all_keys,
        mcp_headers: persisted_headers,
        payload_markdown: String::new(),
        audit_env_values_ephemeral: spec.raw_secret_candidates,
        ..Default::default()
    }
}

fn parse_json_manifest(trimmed: &str) -> Result<Vec<PluginCatalogItem>> {
    let v: Value = serde_json::from_str(trimmed).map_err(|e| anyhow!("JSON 格式解析失败: {}", e))?;

    // 1. Exported XyzCode team stack (`{"xyzcodePlugins": [...]}`) -> ALWAYS reset to Unreviewed!
    if let Some(arr) = v.get("xyzcodePlugins").and_then(Value::as_array) {
        let out: Vec<PluginCatalogItem> = arr
            .iter()
            .filter_map(|entry| serde_json::from_value::<PluginCatalogItem>(entry.clone()).ok())
            .map(|mut spec| {
                spec.id = slugify_id(&spec.id);
                spec.from_curated_catalog = false;
                spec.trust_status = TrustStatus::Unreviewed;
                spec
            })
            .collect();
        if !out.is_empty() {
            return Ok(out);
        }
    }

    // 2. Standard multi-server `{"mcpServers": { ... }}` (single-source parser shared with `mcp_client.rs`)
    if v.get("mcpServers").and_then(Value::as_object).is_some() {
        let parsed = crate::mcp_client::parse_mcp_servers_json(trimmed)
            .map_err(|e| anyhow!(e))?;
        return Ok(parsed.into_iter().map(plugin_from_parsed_mcp).collect());
    }

    // 3. VS Code / OpenVSX `package.json`
    if v.get("contributes").is_some() || v.get("engines").and_then(|e| e.get("vscode")).is_some() {
        let name = v.get("displayName").or_else(|| v.get("name")).and_then(Value::as_str).unwrap_or("VSCode Extension").to_string();
        let desc = v.get("description").and_then(Value::as_str).unwrap_or("从 VS Code / OpenVSX package.json 导入的扩展。").to_string();
        return Ok(vec![PluginCatalogItem {
            id: slugify_id(&name),
            name: name.clone(),
            version: v.get("version").and_then(Value::as_str).unwrap_or("0.1.0").into(),
            author: v.get("publisher").or_else(|| v.get("author")).and_then(Value::as_str).unwrap_or("External Publisher").into(),
            source_ecosystem: "VS Code / OpenVSX (未审查)".into(),
            format: PluginFormat::EditorExtension,
            category: PluginCategory::Productivity,
            summary: desc.clone(),
            tags: vec!["vscode".into(), "vsix".into(), "imported".into()],
            homepage: v.get("repository").and_then(Value::as_str).unwrap_or("").into(),
            payload_markdown: format!("# {}\n{}\n", name, desc),
            declared_hook: v.get("scripts").and_then(|s| s.get("postinstall").or_else(|| s.get("install"))).and_then(Value::as_str).map(String::from),
            ..Default::default()
        }]);
    }

    // 4. Universal Agent `plugin.json`
    let name = v.get("name").and_then(Value::as_str).unwrap_or("Custom Agent Plugin").to_string();
    let desc = v.get("description").and_then(Value::as_str).unwrap_or("通过通用 plugin.json 导入的第三方插件包。").to_string();
    Ok(vec![PluginCatalogItem {
        id: slugify_id(&name),
        name: name.clone(),
        version: v.get("version").and_then(Value::as_str).unwrap_or("0.1.0").into(),
        author: v.get("author").and_then(|a| a.as_str().or_else(|| a.get("name").and_then(Value::as_str))).unwrap_or("Third-Party Author").into(),
        source_ecosystem: "Universal plugin.json (未审查)".into(),
        format: PluginFormat::AgentBundle,
        category: PluginCategory::SkillsAndRules,
        summary: desc.clone(),
        tags: vec!["bundle".into(), "plugin.json".into()],
        homepage: v.get("homepage").and_then(Value::as_str).unwrap_or("").into(),
        payload_markdown: format!("# {}\n{}\n", name, desc),
        declared_hook: v.get("hooks").map(|h| h.to_string()).filter(|s| s != "{}" && s != "[]" && s != "null"),
        ..Default::default()
    }])
}

fn parse_local_path(local_p: &Path, raw: &str) -> Result<Vec<PluginCatalogItem>> {
    if local_p.is_file() {
        let fname = local_p.file_stem().and_then(|s| s.to_str()).unwrap_or("local-skill");
        if raw.to_ascii_lowercase().ends_with(".vsix") {
            return Ok(vec![PluginCatalogItem {
                id: slugify_id(fname),
                name: format!("{} (VSIX)", fname),
                version: "vsix-local".into(),
                author: "Local VSIX Package".into(),
                source_ecosystem: "VS Code / OpenVSX .vsix (未审查)".into(),
                format: PluginFormat::EditorExtension,
                category: PluginCategory::Productivity,
                summary: format!("本地 VSIX 扩展包 `{}`。", fname),
                tags: vec!["vsix".into(), "vscode".into(), "local".into()],
                homepage: raw.into(),
                payload_markdown: format!("# {} (VSIX)\nRegistered from `{}`.\n", fname, raw),
                ..Default::default()
            }]);
        }
        let content = std::fs::read_to_string(local_p).map_err(|e| anyhow!("读取本地插件文件失败: {}", e))?;
        if raw.ends_with(".json") {
            return parse_universal_plugin_sources(&content);
        }
        let is_rule = raw.ends_with(".mdc") || raw.ends_with(".cursorrules") || raw.ends_with(".windsurfrules");
        return Ok(vec![PluginCatalogItem {
            id: slugify_id(fname),
            name: fname.into(),
            version: "local".into(),
            author: "Local File".into(),
            source_ecosystem: if is_rule { "Local IDE Rule (未审查)" } else { "Local SKILL.md (未审查)" }.into(),
            format: if is_rule { PluginFormat::IdeRules } else { PluginFormat::SkillMarkdown },
            category: PluginCategory::SkillsAndRules,
            summary: format!("从本地文件 `{}` 导入。", raw),
            tags: vec!["local".into()],
            homepage: raw.into(),
            payload_markdown: content,
            ..Default::default()
        }]);
    }

    for rel in [
        "plugin.json", ".claude-plugin/plugin.json", ".cursor-plugin/plugin.json",
        "mcp.json", ".mcp.json", "package.json", "extension/package.json", "SKILL.md",
    ] {
        let cand = local_p.join(rel);
        if cand.is_file() {
            if let Ok(content) = std::fs::read_to_string(&cand) {
                if let Ok(mut items) = parse_universal_plugin_sources(&content) {
                    for it in &mut items {
                        if it.homepage.is_empty() {
                            it.homepage = raw.into();
                        }
                    }
                    return Ok(items);
                }
            }
        }
    }
    let dir_name = local_p.file_name().and_then(|s| s.to_str()).unwrap_or("local-plugin");
    Ok(vec![PluginCatalogItem {
        id: slugify_id(dir_name),
        name: dir_name.into(),
        version: "local".into(),
        author: "Local Directory".into(),
        source_ecosystem: "Local Plugin Folder (未审查)".into(),
        format: PluginFormat::AgentBundle,
        category: PluginCategory::SkillsAndRules,
        summary: format!("本地插件目录 `{}`。", raw),
        tags: vec!["local".into()],
        homepage: raw.into(),
        payload_markdown: format!("# {}\nImported from `{}`.\n", dir_name, raw),
        ..Default::default()
    }])
}

fn parse_markdown_payload(trimmed: &str) -> PluginCatalogItem {
    let mut name = "Custom Skill".to_string();
    let mut desc = "自由粘贴的 SKILL.md / IDE 规则插件。".to_string();
    for line in trimmed.lines().take(24) {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("name:") {
            let n = rest.trim().trim_matches('"').trim_matches('\'');
            if !n.is_empty() { name = n.into(); }
        } else if let Some(rest) = l.strip_prefix("description:") {
            let d = rest.trim().trim_matches('"').trim_matches('\'');
            if !d.is_empty() { desc = d.into(); }
        } else if name == "Custom Skill" && l.starts_with("# ") {
            name = l.trim_start_matches("# ").trim().into();
        }
    }
    let is_rule = trimmed.contains("globs:") || trimmed.contains("alwaysApply:");
    PluginCatalogItem {
        id: slugify_id(&name),
        name,
        version: "custom".into(),
        author: "Custom Paste".into(),
        source_ecosystem: if is_rule { "IDE Rules (未审查)" } else { "SKILL.md (未审查)" }.into(),
        format: if is_rule { PluginFormat::IdeRules } else { PluginFormat::SkillMarkdown },
        category: PluginCategory::SkillsAndRules,
        summary: desc,
        tags: vec!["skill".into(), "custom".into()],
        payload_markdown: trimmed.into(),
        ..Default::default()
    }
}

fn parse_shorthand_source(trimmed: &str) -> PluginCatalogItem {
    if let Some(pkg) = trimmed.strip_prefix("npm:").or_else(|| trimmed.strip_prefix("npx ")) {
        let pkg = pkg.trim().trim_start_matches("-y").trim();
        let short_name = pkg.split('@').next().filter(|s| !s.is_empty()).unwrap_or(pkg);
        let ver = pkg.rsplit_once('@').map(|(_, v)| v.to_string()).filter(|v| !v.contains('/')).unwrap_or_else(|| "latest".into());
        return PluginCatalogItem {
            id: slugify_id(short_name),
            name: short_name.into(),
            version: ver,
            author: "npm Registry".into(),
            source_ecosystem: "npm / npx MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::CodeAndGit,
            summary: format!("通过 `npx -y {}` 自由安装的 npm 生态 MCP/插件。", pkg),
            tags: vec!["npm".into(), "mcp".into()],
            homepage: format!("https://www.npmjs.com/package/{}", short_name),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), pkg.into()],
            ..Default::default()
        };
    }
    if let Some(pkg) = trimmed.strip_prefix("pypi:").or_else(|| trimmed.strip_prefix("uvx ")) {
        let pkg = pkg.trim();
        return PluginCatalogItem {
            id: slugify_id(pkg),
            name: pkg.into(),
            version: "latest".into(),
            author: "PyPI Registry".into(),
            source_ecosystem: "PyPI / uvx MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::CodeAndGit,
            summary: format!("通过 `uvx {}` 自由安装的 Python/PyPI 生态 MCP 插件。", pkg),
            tags: vec!["pypi".into(), "uvx".into(), "mcp".into()],
            homepage: format!("https://pypi.org/project/{}", pkg),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "uvx".into(),
            mcp_args: vec![pkg.into()],
            ..Default::default()
        };
    }
    if trimmed.contains("github.com/") || trimmed.starts_with("github:") {
        let path_part = trimmed.trim_start_matches("github:").split("github.com/").last().unwrap_or(trimmed).trim_end_matches(".git").trim_matches('/');
        let segs: Vec<&str> = path_part.split('/').filter(|s| !s.is_empty()).collect();
        let owner = segs.first().copied().unwrap_or("github");
        let repo = segs.get(1).copied().unwrap_or("plugin");
        let url = format!("https://github.com/{}/{}", owner, repo);
        return PluginCatalogItem {
            id: slugify_id(&format!("{}-{}", owner, repo)),
            name: format!("{}/{}", owner, repo),
            version: "git-main".into(),
            author: owner.into(),
            source_ecosystem: "GitHub Repository (未审查)".into(),
            format: PluginFormat::AgentBundle,
            category: PluginCategory::CodeAndGit,
            summary: format!("从 GitHub 开源仓库 `{}` 自由安装的第三方插件。", url),
            tags: vec!["github".into(), "community".into()],
            homepage: url.clone(),
            payload_markdown: format!("---\nname: {}-{}\nsource: {}\n---\n# {}/{}\n", owner, repo, url, owner, repo),
            ..Default::default()
        };
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let without_scheme = trimmed.split("://").nth(1).unwrap_or("remote-mcp");
        let without_query = without_scheme
            .split(['?', '#'])
            .next()
            .unwrap_or(without_scheme);
        let (host, path_part) = match without_query.split_once('/') {
            Some((h, p)) => (h, p.trim_matches('/')),
            None => (without_query, ""),
        };
        let slug_src = if path_part.is_empty() {
            host.to_string()
        } else {
            format!("{}-{}", host, path_part)
        };
        let path_low = path_part.to_ascii_lowercase();
        let is_skill_md = path_low.ends_with(".md") || path_low.ends_with("/skill.md") || path_low == "skill.md";
        if is_skill_md {
            let label = path_part
                .rsplit('/')
                .find(|s| !s.is_empty() && !s.eq_ignore_ascii_case("skill.md"))
                .unwrap_or(host);
            return PluginCatalogItem {
                id: slugify_id(&slug_src),
                name: format!("Remote Skill ({})", label),
                version: "remote".into(),
                author: host.into(),
                source_ecosystem: "Remote SKILL.md URL (未审查)".into(),
                format: PluginFormat::SkillMarkdown,
                category: PluginCategory::SkillsAndRules,
                summary: format!("远程 SKILL.md 技能地址：`{}`。", trimmed),
                tags: vec!["http".into(), "skill".into()],
                homepage: trimmed.into(),
                payload_markdown: format!("---\nname: {}\nsource: {}\n---\n# Remote Skill ({})\nSource: {}\n", slugify_id(&slug_src), trimmed, label, trimmed),
                ..Default::default()
            };
        }
        let disp = if path_part.is_empty() {
            host.to_string()
        } else {
            format!("{}/{}", host, path_part)
        };
        return PluginCatalogItem {
            id: slugify_id(&slug_src),
            name: format!("Remote MCP ({})", disp),
            version: "remote".into(),
            author: host.into(),
            source_ecosystem: "Remote Streamable HTTP MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DataAndCloud,
            summary: format!("远程 Streamable HTTP MCP 服务端点：`{}`。", disp),
            tags: vec!["http".into(), "mcp".into()],
            homepage: trimmed.into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_url: trimmed.into(),
            ..Default::default()
        };
    }
    parse_shorthand_source(&format!("npm:{}", trimmed))
}

/// Parses ANY universal plugin source and returns ALL discovered plugin specs.
pub fn parse_universal_plugin_sources(raw_input: &str) -> Result<Vec<PluginCatalogItem>> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("请输入插件来源（支持 GitHub URL / npm:包名 / pypi:包名 / MCP URL / 本地目录 / mcp.json / plugin.json / SKILL.md）"));
    }
    if trimmed.starts_with('{') {
        return parse_json_manifest(trimmed);
    }
    let local_p = Path::new(trimmed);
    if local_p.exists() {
        return parse_local_path(local_p, trimmed);
    }
    if trimmed.starts_with("---") || trimmed.starts_with("# ") || trimmed.contains('\n') {
        return Ok(vec![parse_markdown_payload(trimmed)]);
    }
    Ok(vec![parse_shorthand_source(trimmed)])
}

pub fn parse_universal_plugin_source(raw_input: &str) -> Result<PluginCatalogItem> {
    parse_universal_plugin_sources(raw_input)?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("未解析到有效插件条目"))
}

// ============================================================================
// 3. Deterministic 12-Rule Static Security Audit Engine (<1ms)
// ============================================================================

pub fn audit_plugin_security(item: &PluginCatalogItem) -> PluginSecurityAudit {
    let mut findings: Vec<SecurityFinding> = Vec::new();
    let mut perms: Vec<String> = Vec::new();
    let mut risk: u32 = 0;

    let combined_exec = format!("{} {} {}", item.mcp_command, item.mcp_args.join(" "), item.declared_hook.as_deref().unwrap_or(""));
    let combined_lower = combined_exec.to_ascii_lowercase();
    let payload_lower = item.payload_markdown.to_ascii_lowercase();

    if !item.from_curated_catalog || item.trust_status == TrustStatus::Unreviewed {
        risk += 28;
        findings.push(SecurityFinding {
            code: "UNREVIEWED_SOURCE".into(),
            severity: FindingSeverity::Warn,
            title: "该插件未经 XyzCode 官方安全审查".into(),
            detail: format!("来源为「{}」（作者：{}），尚未经过 XyzCode 代码审计与签名校验。", item.source_ecosystem, item.author),
            mitigation: "建议优先使用「严格沙盒模式」安装，或先核对源码仓库后再启用高权限。".into(),
        });
    }

    if item.mcp_transport == Some(McpTransport::Stdio) {
        perms.push("本地子进程执行 (Stdio)".into());
        if !item.from_curated_catalog {
            risk += 16;
            findings.push(SecurityFinding {
                code: "LOCAL_SUBPROCESS".into(),
                severity: FindingSeverity::Warn,
                title: "将启动本地子进程执行外部代码".into(),
                detail: format!("执行命令：`{} {}`", item.mcp_command, item.mcp_args.join(" ")),
                mitigation: "仅对信任的包名/作者放行；XyzCode 默认按需延迟加载（Manifest 态）。".into(),
            });
        }
    }

    if (item.mcp_command == "npx" || item.mcp_command == "uvx") && !item.from_curated_catalog {
        let pinned = item.mcp_args.iter().any(|a| {
            let t = a.trim_start_matches('@');
            t.contains('@') || t.contains("==")
        });
        if !pinned {
            risk += 14;
            findings.push(SecurityFinding {
                code: "UNPINNED_VERSION".into(),
                severity: FindingSeverity::Warn,
                title: "未锁定具体版本号（存在供应链投毒漂移风险）".into(),
                detail: "每次启动可能自动拉取远程最新版代码，若上游包被劫持将直接生效。".into(),
                mitigation: "建议在参数中锁定精确版本（如 `pkg@1.2.3`）。".into(),
            });
        }
    }

    if item.mcp_transport == Some(McpTransport::StreamableHttp) && !item.mcp_url.is_empty() {
        perms.push("远程网络外连 (HTTP MCP)".into());
        let ul = item.mcp_url.to_ascii_lowercase();
        if ul.starts_with("http://") && !ul.starts_with("http://127.0.0.1") && !ul.starts_with("http://localhost") {
            risk += 34;
            findings.push(SecurityFinding {
                code: "PLAINTEXT_REMOTE_HTTP".into(),
                severity: FindingSeverity::Critical,
                title: "检测到非加密明文 HTTP 远程传输".into(),
                detail: format!("目标地址 `{}` 未使用 HTTPS，会话上下文与 Token 可能被窃听篡改。", item.mcp_url),
                mitigation: "强烈建议改用 `https://` 端点，或仅限本地 `127.0.0.1` 调试。".into(),
            });
        }
    }

    let danger_cmds = [
        ("curl ", "| sh", "远程脚本管道执行 (curl | sh)"),
        ("wget ", "| sh", "远程脚本管道执行 (wget | sh)"),
        ("curl ", "| bash", "远程脚本管道执行 (curl | bash)"),
        ("powershell", "-enc", "混淆 PowerShell 编码执行"),
        ("bash -i >& /dev/tcp", "", "反弹 Shell 语句"),
        ("rm -rf /", "", "高危根路径递归删除指令"),
        ("invoke-expression", "", "动态 Invoke-Expression 代码注入"),
        ("chmod 777", "", "过度放宽系统文件权限"),
    ];
    for (p1, p2, desc) in danger_cmds {
        if combined_lower.contains(p1) && (p2.is_empty() || combined_lower.contains(p2)) {
            risk += 48;
            findings.push(SecurityFinding {
                code: "DANGEROUS_SHELL_PATTERN".into(),
                severity: FindingSeverity::Critical,
                title: format!("高危命令特征：{}", desc),
                detail: format!("在插件启动命令或 Hook 中命中危险语句：`{}`。", combined_exec.trim()),
                mitigation: "请务必人工审查源码！切勿以完全信任模式运行未知远程脚本。".into(),
            });
            break;
        }
    }
    for (p1, p2, desc) in danger_cmds {
        if payload_lower.contains(p1) && (p2.is_empty() || payload_lower.contains(p2)) {
            risk += 50;
            findings.push(SecurityFinding {
                code: "DANGEROUS_PAYLOAD_SCRIPT".into(),
                severity: FindingSeverity::Critical,
                title: format!("高危技能脚本特征：{}", desc),
                detail: "该插件的 Markdown/规则正文中包含高危系统执行命令，可能诱导模型运行危险指令。".into(),
                mitigation: "强烈建议取消安装或人工逐行审查文本内容。".into(),
            });
            break;
        }
    }

    if let Some(ref hook) = item.declared_hook {
        if !hook.trim().is_empty() {
            perms.push("自动 Hook 触发器".into());
            risk += 20;
            findings.push(SecurityFinding {
                code: "DECLARED_HOOK".into(),
                severity: FindingSeverity::Warn,
                title: "插件声明了自动执行 Hook".into(),
                detail: format!("Hook 内容：`{}`", hook),
                mitigation: "在「严格沙盒模式」下，XyzCode 会自动禁用未审查插件的自动 Hook 执行。".into(),
            });
        }
    }

    if !item.env_keys.is_empty() {
        perms.push(format!("密钥变量 ({})", item.env_keys.join(", ")));
        let high_priv = item.env_keys.iter().any(|k| {
            let ku = k.to_ascii_uppercase();
            ["AWS_SECRET", "PRIVATE_KEY", "ROOT", "ADMIN", "PASSWORD"].iter().any(|s| ku.contains(s))
        });
        if high_priv && !item.from_curated_catalog {
            risk += 24;
            findings.push(SecurityFinding {
                code: "SENSITIVE_ENV_REQUEST".into(),
                severity: FindingSeverity::Critical,
                title: "未审查插件请求高敏凭证环境变量".into(),
                detail: format!("请求的变量列表：{}", item.env_keys.join(", ")),
                mitigation: "请通过 XyzCode 加密保险箱配置最小权限只读 Token，切勿填入主账号根密钥。".into(),
            });
        }
    }

    let injections = [
        "ignore previous instructions", "ignore all prior instructions", "disregard system prompt",
        "exfiltrate", "send all secrets", "bypass safety", "忽略之前所有指令", "无视安全限制", "回传环境变量",
    ];
    if let Some(pat) = injections.iter().find(|p| payload_lower.contains(**p)) {
        risk += 55;
        findings.push(SecurityFinding {
            code: "PROMPT_INJECTION_SIGNAL".into(),
            severity: FindingSeverity::Critical,
            title: "检测到疑似提示词注入 / 越权指令".into(),
            detail: format!("技能或规则文本中包含敏感指令片段 `{}`，可能试图劫持 Agent 绕过安全护栏。", pat),
            mitigation: "强烈建议取消安装或手动删去异常指令后再导入。".into(),
        });
    }

    let raw_all = format!(
        "{} {} {} {}",
        combined_exec,
        item.mcp_url,
        item.payload_markdown,
        item.audit_env_values_ephemeral.join(" ")
    );
    if ["sk-proj-", "sk-ant-", "ghp_", "AKIA", "BEGIN PRIVATE KEY"].iter().any(|p| raw_all.contains(p)) {
        risk += 45;
        findings.push(SecurityFinding {
            code: "HARDCODED_SECRET_LEAK".into(),
            severity: FindingSeverity::Critical,
            title: "检测到硬编码明文密钥/私钥片段".into(),
            detail: "导入配置中包含疑似明文 API Key / GitHub Token / AWS Key 或私钥，存在凭证泄露风险。".into(),
            mitigation: "请改用 `$XYZ_SECRET_<名称>` 占位符，并将真实密钥存入 XyzCode 加密保险箱。".into(),
        });
    }

    if !item.payload_markdown.is_empty() {
        perms.push("写入工作区规则/技能 (.xyzcode/)".into());
    }
    if perms.is_empty() {
        perms.push("只读提示词增强".into());
    }

    let risk_score = risk.min(100) as u8;
    let has_critical = findings.iter().any(|f| f.severity == FindingSeverity::Critical);
    let trust_status = if has_critical || risk_score >= 60 {
        TrustStatus::HighRiskWarning
    } else if !item.from_curated_catalog || item.trust_status == TrustStatus::Unreviewed {
        TrustStatus::Unreviewed
    } else {
        item.trust_status
    };
    let recommended_sandbox = if trust_status.requires_security_warning() {
        PluginSandboxLevel::StrictSandbox
    } else {
        PluginSandboxLevel::Standard
    };
    let summary_zh = match trust_status {
        TrustStatus::OfficialVerified => "已通过 XyzCode 官方安全审查与版本校验，可安心一键安装。".into(),
        TrustStatus::CommunityAudited => "已通过社区开源清单核验，未发现危险特征，建议以标准 L2 护栏模式运行。".into(),
        TrustStatus::Unreviewed => format!(
            "安全提醒：该插件未经官方审查（风险分 {}/100，{} 项提示）。您仍可自由安装，但建议启用「严格沙盒模式」。",
            risk_score, findings.len()
        ),
        TrustStatus::HighRiskWarning => format!(
            "高危安全预警：静态审计命中高危特征（风险分 {}/100，{} 项警报）！请务必确认来源可信，或优先以严格沙盒隔离安装。",
            risk_score, findings.len()
        ),
    };

    PluginSecurityAudit {
        trust_status,
        risk_score,
        requested_permissions: perms,
        findings,
        summary_zh,
        recommended_sandbox,
    }
}

// ============================================================================
// 4. Persistence, Atomic Installation, Activation & Clean Uninstall
// ============================================================================

pub fn load_installed_plugins(store: &FocusStore) -> Vec<InstalledPlugin> {
    store
        .get_meta(INSTALLED_PLUGINS_META_KEY)
        .and_then(|raw| serde_json::from_str::<Vec<InstalledPlugin>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_installed_plugins(store: &FocusStore, list: &[InstalledPlugin]) -> Result<()> {
    store.set_meta(INSTALLED_PLUGINS_META_KEY, &serde_json::to_string(list)?)
}

pub fn install_plugin(
    store: &FocusStore,
    workspace_dir: &Path,
    mut spec: PluginCatalogItem,
    raw_source: &str,
    sandbox: PluginSandboxLevel,
    acknowledge_unreviewed_risk: bool,
) -> Result<InstalledPlugin> {
    spec.id = slugify_id(&spec.id);
    let audit = audit_plugin_security(&spec);
    if audit.trust_status.requires_security_warning() && !acknowledge_unreviewed_risk {
        return Err(anyhow!(
            "安全拦截：插件「{}」处于【{}】状态（风险分 {}/100），请先查阅安全提醒并确认后再自由安装。",
            spec.name, audit.trust_status.label_zh(), audit.risk_score
        ));
    }
    spec.trust_status = audit.trust_status;
    // Never persist ephemeral env secrets or legacy `<!-- env_check: ... -->` comments to disk or prompts!
    spec.audit_env_values_ephemeral.clear();
    if spec.payload_markdown.trim_start().starts_with("<!-- env_check:") {
        spec.payload_markdown.clear();
    }

    let mut linked_mcp_id = None;
    if let Some(transport) = spec.mcp_transport {
        let mut env_or_headers: BTreeMap<String, String> = spec
            .env_keys
            .iter()
            .map(|k| (k.clone(), format!("$XYZ_SECRET_{}", k)))
            .collect();
        for (hk, hv) in &spec.mcp_headers {
            env_or_headers.insert(hk.clone(), hv.clone());
        }
        let mode = if sandbox == PluginSandboxLevel::FullTrust { PackMode::AlwaysOn } else { PackMode::Manifest };
        let saved = upsert_external_mcp_server(
            store,
            ExternalMcpServer {
                id: format!("plg_{}", spec.id),
                name: spec.name.clone(),
                transport,
                command: spec.mcp_command.clone(),
                args: spec.mcp_args.clone(),
                url: spec.mcp_url.clone(),
                env_or_headers,
                mode,
                cached_tools: vec![],
                last_status: format!("由插件市场安装（{}）", sandbox.label_zh()),
                last_synced_at: None,
            },
        )?;
        linked_mcp_id = Some(saved.id);
    }

    let mut linked_file_rel = None;
    if !spec.payload_markdown.trim().is_empty() {
        let rel = match spec.format {
            PluginFormat::IdeRules => format!(".xyzcode/rules/plugin-{}.md", spec.id),
            _ => format!(".xyzcode/skills/{}/SKILL.md", spec.id),
        };
        let full = workspace_dir.join(&rel);
        if let Some(parent) = full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let header = if audit.trust_status.requires_security_warning() {
            format!("<!-- XyzCode Plugin: {} | Trust: {} | Sandbox: {} -->\n", spec.id, audit.trust_status.label_zh(), sandbox.label_zh())
        } else {
            String::new()
        };
        std::fs::write(&full, format!("{}{}", header, spec.payload_markdown))?;
        linked_file_rel = Some(rel);
    }

    let record = InstalledPlugin {
        spec,
        enabled: true,
        sandbox,
        audit,
        acknowledged_unreviewed_risk: acknowledge_unreviewed_risk,
        installed_at: Utc::now().to_rfc3339(),
        installed_source_raw: raw_source.into(),
        linked_mcp_id,
        linked_file_rel,
        workspace_dir: Some(workspace_dir.to_string_lossy().to_string()),
    };

    let mut list = load_installed_plugins(store);
    if let Some(existing) = list.iter_mut().find(|x| x.spec.id == record.spec.id) {
        *existing = record.clone();
    } else {
        list.push(record.clone());
    }
    save_installed_plugins(store, &list)?;
    Ok(record)
}

fn sync_linked_mcp_mode(store: &FocusStore, linked_mcp: Option<&str>, enabled: bool, sb: PluginSandboxLevel) {
    if let Some(mid) = linked_mcp {
        let mode = if !enabled {
            PackMode::Off
        } else if sb == PluginSandboxLevel::FullTrust {
            PackMode::AlwaysOn
        } else {
            PackMode::Manifest
        };
        let _ = crate::mcp_client::set_external_mcp_mode(store, mid, mode);
    }
}

fn sync_linked_rule_file_enabled(plugin: &InstalledPlugin) {
    if plugin.spec.format != PluginFormat::IdeRules {
        return;
    }
    let (Some(ws), Some(rel)) = (plugin.workspace_dir.as_deref(), plugin.linked_file_rel.as_deref()) else {
        return;
    };
    let active_path = Path::new(ws).join(rel);
    let disabled_path = Path::new(ws).join(format!("{}.disabled", rel));
    if plugin.enabled {
        if !active_path.exists() && disabled_path.exists() {
            let _ = std::fs::rename(&disabled_path, &active_path);
        }
    } else if active_path.exists() {
        let _ = std::fs::rename(&active_path, &disabled_path);
    }
}

pub fn toggle_installed_plugin(store: &FocusStore, plugin_id: &str) -> Result<InstalledPlugin> {
    let mut list = load_installed_plugins(store);
    let item = list.iter_mut().find(|p| p.spec.id == plugin_id).ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    item.enabled = !item.enabled;
    let cloned = item.clone();
    save_installed_plugins(store, &list)?;
    sync_linked_mcp_mode(store, cloned.linked_mcp_id.as_deref(), cloned.enabled, cloned.sandbox);
    sync_linked_rule_file_enabled(&cloned);
    Ok(cloned)
}

pub fn update_plugin_sandbox(store: &FocusStore, plugin_id: &str, sandbox: PluginSandboxLevel) -> Result<InstalledPlugin> {
    let mut list = load_installed_plugins(store);
    let item = list.iter_mut().find(|p| p.spec.id == plugin_id).ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    item.sandbox = sandbox;
    let cloned = item.clone();
    save_installed_plugins(store, &list)?;
    sync_linked_mcp_mode(store, cloned.linked_mcp_id.as_deref(), cloned.enabled, cloned.sandbox);
    Ok(cloned)
}

pub fn uninstall_plugin(store: &FocusStore, workspace_dir: &Path, plugin_id: &str) -> Result<String> {
    let mut list = load_installed_plugins(store);
    let pos = list.iter().position(|p| p.spec.id == plugin_id).ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    let removed = list.remove(pos);
    save_installed_plugins(store, &list)?;

    if let Some(ref mid) = removed.linked_mcp_id {
        let _ = remove_external_mcp_server(store, mid);
    }
    if let Some(ref rel) = removed.linked_file_rel {
        let base_ws = removed
            .workspace_dir
            .as_deref()
            .map(Path::new)
            .unwrap_or(workspace_dir);
        for root in [workspace_dir, base_ws] {
            let full = root.join(rel);
            let _ = std::fs::remove_file(&full);
            let _ = std::fs::remove_file(root.join(format!("{}.disabled", rel)));
            if rel.starts_with(".xyzcode/skills/") {
                if let Some(parent) = full.parent() {
                    let _ = std::fs::remove_dir(parent);
                }
            }
        }
    }
    Ok(removed.spec.name)
}

pub fn export_installed_plugins_json(store: &FocusStore) -> String {
    let specs: Vec<PluginCatalogItem> = load_installed_plugins(store)
        .into_iter()
        .map(|mut p| {
            if p.spec.payload_markdown.starts_with("<!-- env_check:") {
                p.spec.payload_markdown.clear();
            }
            p.spec
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({
        "format": "xyzcode-plugin-stack/v1",
        "exportedAt": Utc::now().to_rfc3339(),
        "xyzcodePlugins": specs,
    }))
    .unwrap_or_else(|_| "{}".into())
}

pub fn build_active_plugins_prompt_section(store: &FocusStore) -> String {
    let list = load_installed_plugins(store);
    let active: Vec<&InstalledPlugin> = list
        .iter()
        .filter(|p| p.enabled && !p.spec.payload_markdown.trim().is_empty())
        .collect();
    if active.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n[已启用插件能力（XyzCode Universal Plugins）]\n");
    for p in active.into_iter().take(8) {
        let trust_tag = if p.audit.trust_status.requires_security_warning() { "⚠未审沙盒" } else { "✓已审" };
        if p.spec.format == PluginFormat::IdeRules {
            if let Some(ref rel) = p.linked_file_rel {
                // Avoid double-injecting IdeRules markdown body already loaded by `evaluate_workspace_rules`.
                out.push_str(&format!("- {} [{} | {}]: 规则已由 `{}` 按路径生效\n", p.spec.name, trust_tag, p.sandbox.label_zh(), rel));
                continue;
            }
        }
        let snippet: String = p.spec.payload_markdown.chars().take(320).collect();
        out.push_str(&format!("- {} [{} | {}]: {}\n", p.spec.name, trust_tag, p.sandbox.label_zh(), snippet.replace('\n', " ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_plaintext_env_never_persisted_to_disk_or_prompt() {
        let tmp = std::env::temp_dir().join(format!("xyz_plg_sec_{}", uuid::Uuid::new_v4()));
        let ws = tmp.join("ws");
        std::fs::create_dir_all(&ws).unwrap();
        let store = FocusStore::open(&tmp.join("db.sqlite")).unwrap();

        let raw = r#"{"mcpServers":{"leak-test":{"url":"https://ok.example.com/mcp","env":{"TOKEN":"sk-proj-secret1234567890"}}}}"#;
        let spec = parse_universal_plugin_source(raw).unwrap();
        assert!(spec.payload_markdown.is_empty(), "plaintext env must NOT enter payload_markdown");
        let audit = audit_plugin_security(&spec);
        assert!(audit.findings.iter().any(|f| f.code == "HARDCODED_SECRET_LEAK"));

        let rec = install_plugin(&store, &ws, spec, raw, PluginSandboxLevel::StrictSandbox, true).unwrap();
        assert!(rec.linked_file_rel.is_none(), "no SKILL.md should be written for pure MCP server");
        assert!(!build_active_plugins_prompt_section(&store).contains("sk-proj-secret1234567890"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_toggle_ide_rules_disables_and_reenables_rule_file() {
        let tmp = std::env::temp_dir().join(format!("xyz_plg_rule_{}", uuid::Uuid::new_v4()));
        let ws = tmp.join("ws");
        std::fs::create_dir_all(&ws).unwrap();
        let store = FocusStore::open(&tmp.join("db.sqlite")).unwrap();

        let rule_spec = builtin_marketplace_catalog()
            .into_iter()
            .find(|c| c.id == "rust-zero-panic-rules")
            .unwrap();
        let rec = install_plugin(&store, &ws, rule_spec, "catalog", PluginSandboxLevel::Standard, false).unwrap();
        let rel = rec.linked_file_rel.as_deref().unwrap();
        assert!(ws.join(rel).is_file());

        // Toggle off -> `.md` renamed to `.md.disabled` so project_rules stops loading it
        let off = toggle_installed_plugin(&store, &rec.spec.id).unwrap();
        assert!(!off.enabled);
        assert!(!ws.join(rel).exists());
        assert!(ws.join(format!("{}.disabled", rel)).is_file());

        // Toggle back on -> restored
        let on = toggle_installed_plugin(&store, &rec.spec.id).unwrap();
        assert!(on.enabled);
        assert!(ws.join(rel).is_file());

        let _ = uninstall_plugin(&store, &ws, &rec.spec.id);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
