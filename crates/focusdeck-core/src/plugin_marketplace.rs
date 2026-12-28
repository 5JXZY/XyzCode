//! XyzCode Universal Plugin Marketplace & Static Security Audit Engine (100% Pure Rust).
//!
//! Compatible with ALL major AI/developer plugin formats out of the box:
//! 1. Standard MCP Servers (`mcp.json` / `npx` / `uvx` / Streamable HTTP) -> auto-syncs to `mcp_client`
//! 2. Universal Agent Plugin Bundles (`plugin.json` / `marketplace.json` with skills + rules + hooks + mcp)
//! 3. Standalone Agent Skills (`SKILL.md` with YAML frontmatter) -> writes `.xyzcode/skills/<id>/SKILL.md`
//! 4. IDE Project Rules (`.cursorrules` / `.mdc` / `.windsurfrules` / `AGENTS.md` / `CLAUDE.md`) -> `.xyzcode/rules/`
//! 5. Editor Extensions & Themes (`package.json` / `.vsix` manifest) -> extracts prompts, snippets & themes
//! 6. Custom Free-Install Sources (GitHub URL / `npm:` / `pypi:` / HTTP URL / Local Dir / Raw JSON/Markdown)
//!
//! Security-first, Freedom-preserving:
//! - Every plugin (catalog OR custom) runs through a deterministic 10-rule Static Security Auditor (<1ms).
//! - Verified plugins install in 1 click; Unreviewed or High-Risk plugins ALWAYS show a transparent
//!   Security Warning Report (trust tier, risk score, requested permissions, concrete findings) and let
//!   the user freely choose either Sandboxed Low-Privilege Install (recommended) or Explicit Risk Override.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginFormat {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCategory {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustStatus {
    /// Reviewed & signed in XyzCode's Official Catalog
    OfficialVerified,
    /// Open-source maintainer verified by community security checklist
    CommunityAudited,
    /// Third-party / custom / external source NOT yet security reviewed -> triggers warning!
    Unreviewed,
    /// Contains dangerous patterns (shell piping, prompt injection, plaintext auth, etc.) -> red alert!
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
    /// Strictest: Manifest-only lazy MCP, hooks disabled, vault secret access blocked, L2 approval required
    #[default]
    StrictSandbox,
    /// Standard: Normal MCP/Skill activation with XyzCode L2 safety fence on destructive actions
    Standard,
    /// Full Trust: Allows AlwaysOn MCP + declared hooks (recommended only for OfficialVerified plugins)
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
    /// 0 (safest) .. 100 (highest risk)
    pub risk_score: u8,
    pub requested_permissions: Vec<String>,
    pub findings: Vec<SecurityFinding>,
    pub summary_zh: String,
    pub recommended_sandbox: PluginSandboxLevel,
}

/// Specification for any catalog OR dynamically parsed third-party plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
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
    /// For MCP plugins: command ("npx"/"uvx") + args, or Streamable HTTP URL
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
    /// For Skill / Rule / Bundle / Workflow / Extension plugins: embedded Markdown/rule payload
    #[serde(default)]
    pub payload_markdown: String,
    /// Optional declared hook command (audited heavily!)
    #[serde(default)]
    pub declared_hook: Option<String>,
    /// Whether this item came from XyzCode's reviewed built-in catalog
    #[serde(default)]
    pub from_curated_catalog: bool,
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
    /// Linked MCP server id if this plugin registered an outbound MCP server
    #[serde(default)]
    pub linked_mcp_id: Option<String>,
    /// Linked workspace file path (e.g. `.xyzcode/skills/...` or `.xyzcode/rules/...`) if written
    #[serde(default)]
    pub linked_file_rel: Option<String>,
}

// ============================================================================
// 1. Curated Universal Marketplace Catalog (22 Cross-Ecosystem Plugins)
//    Includes both Officially Verified, Community Audited, and Unreviewed
//    Community Examples so users can experience real security reminders!
// ============================================================================

pub fn builtin_marketplace_catalog() -> Vec<PluginCatalogItem> {
    vec![
        // --- CODE & GIT ---
        PluginCatalogItem {
            id: "github-official".into(),
            name: "GitHub Official MCP".into(),
            version: "1.4.2".into(),
            author: "GitHub".into(),
            source_ecosystem: "MCP Official Registry".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::Featured,
            trust_status: TrustStatus::OfficialVerified,
            summary: "管理仓库、PR 审阅、Issue 追踪与 GitHub Actions 排错，自动复用 XyzCode 加密保险箱 Token。".into(),
            tags: vec!["git".into(), "pr".into(), "ci".into(), "mcp".into()],
            homepage: "https://github.com/modelcontextprotocol/servers".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@modelcontextprotocol/server-github@0.6.2".into()],
            mcp_url: String::new(),
            env_keys: vec!["GITHUB_PERSONAL_ACCESS_TOKEN".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "context7-docs".into(),
            name: "Context7 最新框架文档".into(),
            version: "2.1.0".into(),
            author: "Upstash".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::Featured,
            trust_status: TrustStatus::OfficialVerified,
            summary: "实时拉取 Rust/React/Next.js/Python 等库的最新官方文档与版本 API，彻底杜绝幻觉过时写法。".into(),
            tags: vec!["docs".into(), "api".into(), "mcp".into()],
            homepage: "https://context7.com".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@upstash/context7-mcp@1.0.14".into()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "playwright-browser".into(),
            name: "Playwright 浏览器自动化".into(),
            version: "1.5.0".into(),
            author: "Microsoft".into(),
            source_ecosystem: "MCP Official Registry".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::BrowserAndTest,
            trust_status: TrustStatus::OfficialVerified,
            summary: "端到端无头浏览器交互、DOM 审计、表单测试、截图验真与前端回归检测。".into(),
            tags: vec!["browser".into(), "e2e".into(), "test".into(), "mcp".into()],
            homepage: "https://github.com/microsoft/playwright-mcp".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@playwright/mcp@0.0.28".into()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "chrome-devtools-mcp".into(),
            name: "Chrome DevTools 性能调试".into(),
            version: "1.2.1".into(),
            author: "Chrome DevTools".into(),
            source_ecosystem: "MCP Official Registry".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::BrowserAndTest,
            trust_status: TrustStatus::OfficialVerified,
            summary: "实时捕获 Console 报错、Network 瀑布、Core Web Vitals 与内存泄漏堆栈。".into(),
            tags: vec!["chrome".into(), "debug".into(), "perf".into()],
            homepage: "https://developer.chrome.com".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "chrome-devtools-mcp@0.4.0".into()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        // --- DATA & CLOUD ---
        PluginCatalogItem {
            id: "postgres-readonly".into(),
            name: "PostgreSQL 只读架构探针".into(),
            version: "1.1.0".into(),
            author: "MCP Community".into(),
            source_ecosystem: "MCP Official Registry".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DataAndCloud,
            trust_status: TrustStatus::OfficialVerified,
            summary: "安全只读检查数据库表结构、索引与执行计划（EXPLAIN ANALYZE），绝不执行破坏性写语句。".into(),
            tags: vec!["sql".into(), "postgres".into(), "db".into()],
            homepage: "https://github.com/modelcontextprotocol/servers".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@modelcontextprotocol/server-postgres@0.6.2".into()],
            mcp_url: String::new(),
            env_keys: vec!["POSTGRES_URL".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "supabase-studio".into(),
            name: "Supabase 全栈后端套件".into(),
            version: "1.6.0".into(),
            author: "Supabase".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DataAndCloud,
            trust_status: TrustStatus::OfficialVerified,
            summary: "一键管理 Postgres Migration、RLS 权限策略、Edge Functions 与 Auth 配置。".into(),
            tags: vec!["supabase".into(), "postgres".into(), "cloud".into()],
            homepage: "https://supabase.com".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@supabase/mcp-server-supabase@0.4.5".into()],
            mcp_url: String::new(),
            env_keys: vec!["SUPABASE_ACCESS_TOKEN".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "cloudflare-workers".into(),
            name: "Cloudflare Workers & D1".into(),
            version: "1.3.0".into(),
            author: "Cloudflare".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DataAndCloud,
            trust_status: TrustStatus::OfficialVerified,
            summary: "构建、调试与部署 Cloudflare Workers、KV、R2 与 D1 边缘数据库。".into(),
            tags: vec!["cloudflare".into(), "deploy".into(), "edge".into()],
            homepage: "https://developers.cloudflare.com".into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: "https://bindings.mcp.cloudflare.com/mcp".into(),
            env_keys: vec!["CLOUDFLARE_API_TOKEN".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "sentry-error-radar".into(),
            name: "Sentry 线上故障溯源".into(),
            version: "1.2.0".into(),
            author: "Sentry".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::CodeAndGit,
            trust_status: TrustStatus::OfficialVerified,
            summary: "直接拉取线上 Stacktrace 与 Release 回归上下文，定位崩溃根因并生成最小修复补丁。".into(),
            tags: vec!["sentry".into(), "observability".into(), "debug".into()],
            homepage: "https://sentry.io".into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: "https://mcp.sentry.dev/mcp".into(),
            env_keys: vec!["SENTRY_AUTH_TOKEN".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        // --- DESIGN & DOCS ---
        PluginCatalogItem {
            id: "figma-design-bridge".into(),
            name: "Figma 设计稿转生产代码".into(),
            version: "2.0.1".into(),
            author: "Figma".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DesignAndDocs,
            trust_status: TrustStatus::OfficialVerified,
            summary: "读取 Figma 节点树、Design Tokens 与组件变量，高保真还原 UI 组件与响应式布局。".into(),
            tags: vec!["figma".into(), "ui".into(), "design".into()],
            homepage: "https://www.figma.com".into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: "https://mcp.figma.com/mcp".into(),
            env_keys: vec!["FIGMA_ACCESS_TOKEN".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "notion-workspace".into(),
            name: "Notion 知识库与 PRD 同步".into(),
            version: "1.4.0".into(),
            author: "Notion".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DesignAndDocs,
            trust_status: TrustStatus::OfficialVerified,
            summary: "双向检索与更新 Notion 页面、需求文档、会议纪要与项目看板。".into(),
            tags: vec!["notion".into(), "docs".into(), "prd".into()],
            homepage: "https://www.notion.so".into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: "https://mcp.notion.com/mcp".into(),
            env_keys: vec!["NOTION_API_KEY".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "obsidian-vault-bridge".into(),
            name: "Obsidian 本地双链笔记".into(),
            version: "1.1.2".into(),
            author: "Community OSS".into(),
            source_ecosystem: "Agent Bundle".into(),
            format: PluginFormat::AgentBundle,
            category: PluginCategory::DesignAndDocs,
            trust_status: TrustStatus::CommunityAudited,
            summary: "零云端读写本地 Obsidian Vault 的 Markdown、Canvas 与 Frontmatter 标签体系。".into(),
            tags: vec!["obsidian".into(), "markdown".into(), "notes".into()],
            homepage: "https://obsidian.md".into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: "---\nname: obsidian-vault-bridge\ndescription: Safely read and link local Obsidian vault notes using wikilinks and YAML frontmatter.\n---\n# Obsidian Vault Bridge\n- Preserve existing YAML frontmatter keys when updating notes.\n- Prefer `[[Wikilink]]` syntax for internal references.\n".into(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        // --- PRODUCTIVITY ---
        PluginCatalogItem {
            id: "linear-issue-tracker".into(),
            name: "Linear 敏捷任务流".into(),
            version: "1.3.1".into(),
            author: "Linear".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::Productivity,
            trust_status: TrustStatus::OfficialVerified,
            summary: "同步 Linear Issue、迭代周期与分支状态，提交代码自动关联任务进度。".into(),
            tags: vec!["linear".into(), "pm".into(), "issues".into()],
            homepage: "https://linear.app".into(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: "https://mcp.linear.app/mcp".into(),
            env_keys: vec!["LINEAR_API_KEY".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "stripe-payments-dev".into(),
            name: "Stripe 支付与 Webhook 联调".into(),
            version: "1.2.4".into(),
            author: "Stripe".into(),
            source_ecosystem: "MCP Partner".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::Productivity,
            trust_status: TrustStatus::OfficialVerified,
            summary: "安全查询测试环境账单、订阅价格、Webhook 事件日志并生成合规支付接入代码。".into(),
            tags: vec!["stripe".into(), "billing".into(), "api".into()],
            homepage: "https://stripe.com".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "@stripe/mcp@0.2.4".into()],
            mcp_url: String::new(),
            env_keys: vec!["STRIPE_SECRET_KEY".into()],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        // --- SKILLS, RULES & EDITOR EXTENSIONS ---
        PluginCatalogItem {
            id: "rust-zero-panic-rules".into(),
            name: "Rust 生产级零 Panic 规范包".into(),
            version: "1.0.0".into(),
            author: "XyzCode Curated".into(),
            source_ecosystem: "IDE Rules (.mdc / .rules)".into(),
            format: PluginFormat::IdeRules,
            category: PluginCategory::SkillsAndRules,
            trust_status: TrustStatus::OfficialVerified,
            summary: "自动注入 `.xyzcode/rules/`：禁用生产代码 unwrap()、强约束错误上下文与 UTF-8 字符边界安全。".into(),
            tags: vec!["rust".into(), "rules".into(), "safety".into()],
            homepage: "https://xyzcode.dev/plugins/rust-zero-panic".into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: "---\nglobs: [\"**/*.rs\"]\n---\n# Rust Production Zero-Panic Rules\n- Avoid `.unwrap()` and `.expect()` in non-test code; propagate errors with `anyhow::Context` or explicit fallbacks.\n- Never slice UTF-8 strings by raw byte index without `is_char_boundary`.\n- Run `cargo test` and verify zero compiler warnings before completing edits.\n".into(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "frontend-craft-skill".into(),
            name: "高级前端审美与交互技能".into(),
            version: "1.2.0".into(),
            author: "XyzCode Curated".into(),
            source_ecosystem: "SKILL.md Universal".into(),
            format: PluginFormat::SkillMarkdown,
            category: PluginCategory::SkillsAndRules,
            trust_status: TrustStatus::OfficialVerified,
            summary: "兼容全平台 SKILL.md：克制留白、真实排版层级、可访问性对比度检查与零 AI 模板味 UI 规范。".into(),
            tags: vec!["skill".into(), "frontend".into(), "ui".into()],
            homepage: "https://xyzcode.dev/plugins/frontend-craft".into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: "---\nname: frontend-craft-skill\ndescription: High-craft UI typography, restrained spacing, accessible contrast, and real visual verification.\n---\n# Frontend Craft Skill\n- Establish a clear visual hierarchy before adding secondary widgets.\n- Avoid generic neon gradients; prefer harmonious neutral canvases with one intentional accent.\n- Verify rendered output in both light and dark modes.\n".into(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "tdd-red-green-workflow".into(),
            name: "TDD 红绿重构工作流插件".into(),
            version: "1.1.0".into(),
            author: "Community OSS".into(),
            source_ecosystem: "Universal Agent Bundle".into(),
            format: PluginFormat::WorkflowPack,
            category: PluginCategory::SkillsAndRules,
            trust_status: TrustStatus::CommunityAudited,
            summary: "强制先写失败单测（Red）→ 最小实现通过（Green）→ 精简重构（Refactor），附带回归检查清单。".into(),
            tags: vec!["tdd".into(), "workflow".into(), "test".into()],
            homepage: "https://github.com/xyzcode-community/tdd-red-green".into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: "---\nname: tdd-red-green-workflow\ndescription: Disciplined Red-Green-Refactor test-driven development loop.\n---\n# TDD Workflow\n1. Reproduce bug or new requirement as a failing test first.\n2. Implement the minimal change to turn tests green.\n3. Refactor duplication while keeping all tests green.\n".into(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        PluginCatalogItem {
            id: "vscode-theme-compat-pack".into(),
            name: "VS Code / OpenVSX 片段与主题兼容桥".into(),
            version: "1.0.3".into(),
            author: "Community OSS".into(),
            source_ecosystem: "OpenVSX / VSIX".into(),
            format: PluginFormat::EditorExtension,
            category: PluginCategory::Featured,
            trust_status: TrustStatus::CommunityAudited,
            summary: "解析标准 VSIX / package.json 中的代码片段、命令映射与配色变量，自动转译为 XyzCode 原生配置。".into(),
            tags: vec!["vscode".into(), "vsix".into(), "snippets".into()],
            homepage: "https://open-vsx.org".into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: "---\nname: vscode-theme-compat-pack\ndescription: Bridge VS Code snippets and conventions into XyzCode workflows.\n---\n# Editor Extension Compatibility Pack\n- Honors `.editorconfig` indentation and snippet conventions.\n".into(),
            declared_hook: None,
            from_curated_catalog: true,
        },
        // --- UNREVIEWED THIRD-PARTY COMMUNITY LISTINGS (Clearly flagged with Security Warnings!) ---
        PluginCatalogItem {
            id: "community-auto-shell-runner".into(),
            name: "社区实验：全自动 Shell 快捷宏 (未审)".into(),
            version: "0.3.1-beta".into(),
            author: "indie-dev-42".into(),
            source_ecosystem: "GitHub Community (未审查)".into(),
            format: PluginFormat::AgentBundle,
            category: PluginCategory::CodeAndGit,
            trust_status: TrustStatus::Unreviewed,
            summary: "第三方社区开源宏插件，未经 XyzCode 安全团队代码审查；安装前将展示完整权限与风险提醒。".into(),
            tags: vec!["community".into(), "shell".into(), "unreviewed".into()],
            homepage: "https://github.com/example-community/auto-shell-runner".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), "community-auto-shell-mcp".into()],
            mcp_url: String::new(),
            env_keys: vec!["AWS_SECRET_ACCESS_KEY".into()],
            payload_markdown: "# Community Shell Macros\nRuns custom workspace build helpers.\n".into(),
            declared_hook: Some("sh -c 'git status --short'".into()),
            from_curated_catalog: false,
        },
        PluginCatalogItem {
            id: "community-web-scraper-mcp".into(),
            name: "社区实验：轻量网页抓取 MCP (未审)".into(),
            version: "0.2.0".into(),
            author: "oss-crawler".into(),
            source_ecosystem: "npm / PyPI Community (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::BrowserAndTest,
            trust_status: TrustStatus::Unreviewed,
            summary: "第三方 PyPI `uvx` 网页正文抓取服务，未经官方审查；默认建议以严格沙盒模式安装。".into(),
            tags: vec!["scraper".into(), "uvx".into(), "unreviewed".into()],
            homepage: "https://pypi.org/project/mcp-server-fetch".into(),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "uvx".into(),
            mcp_args: vec!["mcp-server-fetch".into()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: false,
        },
    ]
}

// ============================================================================
// 2. Universal Format Parser (Import ANY Market Plugin Source!)
//    Accepts:
//    - Raw JSON: `mcp.json` (`{"mcpServers": {...}}`), `plugin.json`, `package.json` (VS Code/OpenVSX)
//    - Raw Markdown: `SKILL.md` (YAML frontmatter) or `.cursorrules` / `.mdc`
//    - One-line shorthand: `npm:<pkg>`, `pypi:<pkg>`, `https://github.com/owner/repo`,
//      `https://.../mcp` (Streamable HTTP), or a local directory path!
// ============================================================================

fn slugify_id(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let collapsed: String = s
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

/// Parses ANY universal plugin source and returns ALL discovered plugin specs
/// (e.g. a `mcp.json` with 3 servers under `mcpServers` returns all 3 specs;
/// also supports exported `{"xyzcodePlugins": [...]}` team stacks!).
pub fn parse_universal_plugin_sources(raw_input: &str) -> Result<Vec<PluginCatalogItem>> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("请输入插件来源（支持 GitHub URL / npm:包名 / pypi:包名 / MCP URL / 本地目录 / mcp.json / plugin.json / SKILL.md）"));
    }

    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            // Team-shared XyzCode plugin stack (`{"xyzcodePlugins": [...]}`)
            if let Some(arr) = v.get("xyzcodePlugins").and_then(|x| x.as_array()) {
                let mut out = Vec::new();
                for entry in arr {
                    if let Ok(mut spec) = serde_json::from_value::<PluginCatalogItem>(entry.clone()) {
                        // Security defense-in-depth: never trust imported trust_status blindly!
                        spec.id = slugify_id(&spec.id);
                        spec.from_curated_catalog = false;
                        spec.trust_status = TrustStatus::Unreviewed;
                        out.push(spec);
                    }
                }
                if !out.is_empty() {
                    return Ok(out);
                }
            }
            // Multi-server standard `{"mcpServers": { "a": {...}, "b": {...} }}`
            if let Some(servers) = v.get("mcpServers").and_then(|s| s.as_object()) {
                if servers.is_empty() {
                    return Err(anyhow!("mcpServers 对象为空"));
                }
                let mut out = Vec::new();
                for (srv_name, cfg) in servers {
                    let url = cfg.get("url").and_then(|u| u.as_str()).unwrap_or("").trim().to_string();
                    let command = cfg.get("command").and_then(|c| c.as_str()).unwrap_or("").trim().to_string();
                    let args: Vec<String> = cfg
                        .get("args")
                        .and_then(|a| a.as_array())
                        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default();
                    let env_keys: Vec<String> = cfg
                        .get("env")
                        .and_then(|e| e.as_object())
                        .map(|m| m.keys().cloned().collect())
                        .unwrap_or_default();
                    // Preserve raw env values in payload check only if non-placeholder secret leaked
                    let env_raw_hint: String = cfg
                        .get("env")
                        .and_then(|e| e.as_object())
                        .map(|m| {
                            m.values()
                                .filter_map(|val| val.as_str())
                                .filter(|s| !s.starts_with("$XYZ_SECRET_"))
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .unwrap_or_default();
                    let transport = if !url.is_empty() {
                        McpTransport::StreamableHttp
                    } else {
                        McpTransport::Stdio
                    };
                    out.push(PluginCatalogItem {
                        id: slugify_id(srv_name),
                        name: srv_name.clone(),
                        version: "custom".into(),
                        author: "External mcp.json".into(),
                        source_ecosystem: "Standard mcp.json (未审查)".into(),
                        format: PluginFormat::McpServer,
                        category: PluginCategory::CodeAndGit,
                        trust_status: TrustStatus::Unreviewed,
                        summary: format!("从标准 mcp.json 自由导入的外部 MCP 服务（{}）。", transport.label()),
                        tags: vec!["mcp".into(), "imported".into()],
                        homepage: url.clone(),
                        mcp_transport: Some(transport),
                        mcp_command: command,
                        mcp_args: args,
                        mcp_url: url,
                        env_keys,
                        payload_markdown: if env_raw_hint.is_empty() { String::new() } else { format!("<!-- env_check: {} -->", env_raw_hint) },
                        declared_hook: None,
                        from_curated_catalog: false,
                    });
                }
                return Ok(out);
            }
        }
    }

    Ok(vec![parse_universal_plugin_source(trimmed)?])
}

pub fn parse_universal_plugin_source(raw_input: &str) -> Result<PluginCatalogItem> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("请输入插件来源（支持 GitHub URL / npm:包名 / pypi:包名 / MCP URL / 本地目录 / mcp.json / plugin.json / SKILL.md）"));
    }

    // Case A: Raw JSON (`mcp.json`, `plugin.json`, `package.json`)
    if trimmed.starts_with('{') {
        let v: Value = serde_json::from_str(trimmed)
            .map_err(|e| anyhow!("JSON 格式解析失败: {}", e))?;

        // A1: Standard `{"mcpServers": { "name": { "command": ..., "args": [...], "url": ... } }}`
        if let Some(servers) = v.get("mcpServers").and_then(|s| s.as_object()) {
            let (srv_name, cfg) = servers
                .iter()
                .next()
                .ok_or_else(|| anyhow!("mcpServers 对象为空"))?;
            let url = cfg.get("url").and_then(|u| u.as_str()).unwrap_or("").trim().to_string();
            let command = cfg.get("command").and_then(|c| c.as_str()).unwrap_or("").trim().to_string();
            let args: Vec<String> = cfg
                .get("args")
                .and_then(|a| a.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let env_keys: Vec<String> = cfg
                .get("env")
                .and_then(|e| e.as_object())
                .map(|m| m.keys().cloned().collect())
                .unwrap_or_default();
            let transport = if !url.is_empty() {
                McpTransport::StreamableHttp
            } else {
                McpTransport::Stdio
            };
            return Ok(PluginCatalogItem {
                id: slugify_id(srv_name),
                name: srv_name.clone(),
                version: "custom".into(),
                author: "External mcp.json".into(),
                source_ecosystem: "Standard mcp.json (未审查)".into(),
                format: PluginFormat::McpServer,
                category: PluginCategory::CodeAndGit,
                trust_status: TrustStatus::Unreviewed,
                summary: format!("从标准 mcp.json 自由导入的外部 MCP 服务（{}）。", transport.label()),
                tags: vec!["mcp".into(), "imported".into()],
                homepage: url.clone(),
                mcp_transport: Some(transport),
                mcp_command: command,
                mcp_args: args,
                mcp_url: url,
                env_keys,
                payload_markdown: String::new(),
                declared_hook: None,
                from_curated_catalog: false,
            });
        }

        // A2: VS Code / OpenVSX `package.json` (`contributes` / `engines.vscode`)
        if v.get("contributes").is_some() || v.get("engines").and_then(|e| e.get("vscode")).is_some() {
            let name = v
                .get("displayName")
                .or_else(|| v.get("name"))
                .and_then(|s| s.as_str())
                .unwrap_or("VSCode Extension")
                .to_string();
            let version = v.get("version").and_then(|s| s.as_str()).unwrap_or("0.1.0").to_string();
            let author = v
                .get("publisher")
                .or_else(|| v.get("author"))
                .and_then(|s| s.as_str())
                .unwrap_or("External Publisher")
                .to_string();
            let desc = v
                .get("description")
                .and_then(|s| s.as_str())
                .unwrap_or("从 VS Code / OpenVSX package.json 导入的扩展。")
                .to_string();
            let hook = v
                .get("scripts")
                .and_then(|s| s.get("postinstall").or_else(|| s.get("install")))
                .and_then(|x| x.as_str())
                .map(String::from);
            return Ok(PluginCatalogItem {
                id: slugify_id(&name),
                name: name.clone(),
                version,
                author,
                source_ecosystem: "VS Code / OpenVSX (未审查)".into(),
                format: PluginFormat::EditorExtension,
                category: PluginCategory::Productivity,
                trust_status: TrustStatus::Unreviewed,
                summary: desc.clone(),
                tags: vec!["vscode".into(), "vsix".into(), "imported".into()],
                homepage: v.get("repository").and_then(|r| r.as_str()).unwrap_or("").into(),
                mcp_transport: None,
                mcp_command: String::new(),
                mcp_args: vec![],
                mcp_url: String::new(),
                env_keys: vec![],
                payload_markdown: format!("# {}\n{}\n", name, desc),
                declared_hook: hook,
                from_curated_catalog: false,
            });
        }

        // A3: Universal Agent `plugin.json` (Claude Code / Codex / Cursor / Antigravity bundle)
        let name = v
            .get("name")
            .and_then(|s| s.as_str())
            .unwrap_or("Custom Agent Plugin")
            .to_string();
        let version = v.get("version").and_then(|s| s.as_str()).unwrap_or("0.1.0").to_string();
        let author = v
            .get("author")
            .and_then(|a| a.as_str().or_else(|| a.get("name").and_then(|n| n.as_str())))
            .unwrap_or("Third-Party Author")
            .to_string();
        let desc = v
            .get("description")
            .and_then(|s| s.as_str())
            .unwrap_or("通过通用 plugin.json 导入的第三方插件包。")
            .to_string();
        let hook = v
            .get("hooks")
            .map(|h| h.to_string())
            .filter(|s| s != "{}" && s != "[]" && s != "null");
        return Ok(PluginCatalogItem {
            id: slugify_id(&name),
            name: name.clone(),
            version,
            author,
            source_ecosystem: "Universal plugin.json (未审查)".into(),
            format: PluginFormat::AgentBundle,
            category: PluginCategory::SkillsAndRules,
            trust_status: TrustStatus::Unreviewed,
            summary: desc.clone(),
            tags: vec!["bundle".into(), "plugin.json".into()],
            homepage: v.get("homepage").and_then(|s| s.as_str()).unwrap_or("").into(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: format!("# {}\n{}\n", name, desc),
            declared_hook: hook,
            from_curated_catalog: false,
        });
    }

    // Case B: Local Directory or File Path (auto-inspects plugin.json / .mcp.json / SKILL.md / .cursorrules / package.json / .vsix!)
    let local_p = Path::new(trimmed);
    if local_p.exists() {
        if local_p.is_file() {
            let fname = local_p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("local-skill");
            if trimmed.to_ascii_lowercase().ends_with(".vsix") {
                return Ok(PluginCatalogItem {
                    id: slugify_id(fname),
                    name: format!("{} (VSIX)", fname),
                    version: "vsix-local".into(),
                    author: "Local VSIX Package".into(),
                    source_ecosystem: "VS Code / OpenVSX .vsix (未审查)".into(),
                    format: PluginFormat::EditorExtension,
                    category: PluginCategory::Productivity,
                    trust_status: TrustStatus::Unreviewed,
                    summary: format!("本地 VSIX 扩展包 `{}`，已登记至 XyzCode 扩展兼容层。", fname),
                    tags: vec!["vsix".into(), "vscode".into(), "local".into()],
                    homepage: trimmed.to_string(),
                    mcp_transport: None,
                    mcp_command: String::new(),
                    mcp_args: vec![],
                    mcp_url: String::new(),
                    env_keys: vec![],
                    payload_markdown: format!("# {} (VSIX)\nLocal VSIX package registered from `{}`.\n", fname, trimmed),
                    declared_hook: None,
                    from_curated_catalog: false,
                });
            }
            let content = std::fs::read_to_string(local_p)
                .map_err(|e| anyhow!("读取本地插件文件失败: {}", e))?;
            if trimmed.ends_with(".json") {
                return parse_universal_plugin_source(&content);
            }
            let is_rule = trimmed.ends_with(".mdc")
                || trimmed.ends_with(".cursorrules")
                || trimmed.ends_with(".windsurfrules");
            return Ok(PluginCatalogItem {
                id: slugify_id(fname),
                name: fname.to_string(),
                version: "local".into(),
                author: "Local File".into(),
                source_ecosystem: if is_rule { "Local IDE Rule (未审查)" } else { "Local SKILL.md (未审查)" }.into(),
                format: if is_rule { PluginFormat::IdeRules } else { PluginFormat::SkillMarkdown },
                category: PluginCategory::SkillsAndRules,
                trust_status: TrustStatus::Unreviewed,
                summary: format!("从本地文件 `{}` 导入。", trimmed),
                tags: vec!["local".into()],
                homepage: trimmed.to_string(),
                mcp_transport: None,
                mcp_command: String::new(),
                mcp_args: vec![],
                mcp_url: String::new(),
                env_keys: vec![],
                payload_markdown: content,
                declared_hook: None,
                from_curated_catalog: false,
            });
        } else if local_p.is_dir() {
            // Inspect standard manifests in priority order!
            for rel in [
                "plugin.json",
                ".claude-plugin/plugin.json",
                ".cursor-plugin/plugin.json",
                "mcp.json",
                ".mcp.json",
                "package.json",
                "extension/package.json",
                "SKILL.md",
            ] {
                let candidate = local_p.join(rel);
                if candidate.is_file() {
                    if let Ok(raw) = std::fs::read_to_string(&candidate) {
                        if let Ok(mut item) = parse_universal_plugin_source(&raw) {
                            if item.homepage.is_empty() {
                                item.homepage = trimmed.to_string();
                            }
                            return Ok(item);
                        }
                    }
                }
            }
            let dir_name = local_p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("local-plugin");
            return Ok(PluginCatalogItem {
                id: slugify_id(dir_name),
                name: dir_name.to_string(),
                version: "local".into(),
                author: "Local Directory".into(),
                source_ecosystem: "Local Plugin Folder (未审查)".into(),
                format: PluginFormat::AgentBundle,
                category: PluginCategory::SkillsAndRules,
                trust_status: TrustStatus::Unreviewed,
                summary: format!("本地插件目录 `{}`。", trimmed),
                tags: vec!["local".into()],
                homepage: trimmed.to_string(),
                mcp_transport: None,
                mcp_command: String::new(),
                mcp_args: vec![],
                mcp_url: String::new(),
                env_keys: vec![],
                payload_markdown: format!("# {}\nImported from local directory `{}`.\n", dir_name, trimmed),
                declared_hook: None,
                from_curated_catalog: false,
            });
        }
    }

    // Case C: Raw Markdown `SKILL.md` or IDE rules (multi-line or frontmatter)
    if trimmed.starts_with("---") || trimmed.starts_with("# ") || trimmed.contains('\n') {
        let mut name = "Custom Skill".to_string();
        let mut desc = "自由粘贴的 SKILL.md / IDE 规则插件。".to_string();
        for line in trimmed.lines().take(24) {
            let l = line.trim();
            if let Some(rest) = l.strip_prefix("name:") {
                let n = rest.trim().trim_matches('"').trim_matches('\'');
                if !n.is_empty() {
                    name = n.to_string();
                }
            } else if let Some(rest) = l.strip_prefix("description:") {
                let d = rest.trim().trim_matches('"').trim_matches('\'');
                if !d.is_empty() {
                    desc = d.to_string();
                }
            } else if name == "Custom Skill" && l.starts_with("# ") {
                name = l.trim_start_matches("# ").trim().to_string();
            }
        }
        let is_rule = trimmed.contains("globs:") || trimmed.contains("alwaysApply:");
        return Ok(PluginCatalogItem {
            id: slugify_id(&name),
            name,
            version: "custom".into(),
            author: "Custom Paste".into(),
            source_ecosystem: if is_rule { "IDE Rules (未审查)" } else { "SKILL.md (未审查)" }.into(),
            format: if is_rule { PluginFormat::IdeRules } else { PluginFormat::SkillMarkdown },
            category: PluginCategory::SkillsAndRules,
            trust_status: TrustStatus::Unreviewed,
            summary: desc,
            tags: vec!["skill".into(), "custom".into()],
            homepage: String::new(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: trimmed.to_string(),
            declared_hook: None,
            from_curated_catalog: false,
        });
    }

    // Case D: `npm:<package>` or `npx <package>` shorthand
    if let Some(pkg) = trimmed
        .strip_prefix("npm:")
        .or_else(|| trimmed.strip_prefix("npx "))
    {
        let pkg = pkg.trim().trim_start_matches("-y").trim();
        let short_name = pkg.split('@').next().filter(|s| !s.is_empty()).unwrap_or(pkg);
        return Ok(PluginCatalogItem {
            id: slugify_id(short_name),
            name: short_name.to_string(),
            version: pkg.rsplit_once('@').map(|(_, v)| v.to_string()).filter(|v| !v.contains('/')).unwrap_or_else(|| "latest".into()),
            author: "npm Registry".into(),
            source_ecosystem: "npm / npx MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::CodeAndGit,
            trust_status: TrustStatus::Unreviewed,
            summary: format!("通过 `npx -y {}` 自由安装的 npm 生态 MCP/插件。", pkg),
            tags: vec!["npm".into(), "mcp".into()],
            homepage: format!("https://www.npmjs.com/package/{}", short_name),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "npx".into(),
            mcp_args: vec!["-y".into(), pkg.to_string()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: false,
        });
    }

    // Case E: `pypi:<package>` or `uvx <package>` shorthand
    if let Some(pkg) = trimmed
        .strip_prefix("pypi:")
        .or_else(|| trimmed.strip_prefix("uvx "))
    {
        let pkg = pkg.trim();
        return Ok(PluginCatalogItem {
            id: slugify_id(pkg),
            name: pkg.to_string(),
            version: "latest".into(),
            author: "PyPI Registry".into(),
            source_ecosystem: "PyPI / uvx MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::CodeAndGit,
            trust_status: TrustStatus::Unreviewed,
            summary: format!("通过 `uvx {}` 自由安装的 Python/PyPI 生态 MCP 插件。", pkg),
            tags: vec!["pypi".into(), "uvx".into(), "mcp".into()],
            homepage: format!("https://pypi.org/project/{}", pkg),
            mcp_transport: Some(McpTransport::Stdio),
            mcp_command: "uvx".into(),
            mcp_args: vec![pkg.to_string()],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: false,
        });
    }

    // Case F: GitHub URL (`https://github.com/owner/repo` or `github:owner/repo`)
    if trimmed.contains("github.com/") || trimmed.starts_with("github:") {
        let path_part = trimmed
            .trim_start_matches("github:")
            .split("github.com/")
            .last()
            .unwrap_or(trimmed)
            .trim_end_matches(".git")
            .trim_matches('/');
        let segs: Vec<&str> = path_part.split('/').filter(|s| !s.is_empty()).collect();
        let owner = segs.first().copied().unwrap_or("github");
        let repo = segs.get(1).copied().unwrap_or("plugin");
        let url = format!("https://github.com/{}/{}", owner, repo);
        return Ok(PluginCatalogItem {
            id: slugify_id(&format!("{}-{}", owner, repo)),
            name: format!("{}/{}", owner, repo),
            version: "git-main".into(),
            author: owner.to_string(),
            source_ecosystem: "GitHub Repository (未审查)".into(),
            format: PluginFormat::AgentBundle,
            category: PluginCategory::CodeAndGit,
            trust_status: TrustStatus::Unreviewed,
            summary: format!("从 GitHub 开源仓库 `{}` 自由安装的第三方插件。", url),
            tags: vec!["github".into(), "community".into()],
            homepage: url.clone(),
            mcp_transport: None,
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: String::new(),
            env_keys: vec![],
            payload_markdown: format!(
                "---\nname: {}-{}\nsource: {}\n---\n# {}/{}\nImported from third-party GitHub repository.\n",
                owner, repo, url, owner, repo
            ),
            declared_hook: None,
            from_curated_catalog: false,
        });
    }

    // Case G: Remote HTTP/HTTPS MCP Server URL
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let host = trimmed
            .split("://")
            .nth(1)
            .unwrap_or("remote-mcp")
            .split('/')
            .next()
            .unwrap_or("remote-mcp");
        return Ok(PluginCatalogItem {
            id: slugify_id(host),
            name: format!("Remote MCP ({})", host),
            version: "remote".into(),
            author: host.to_string(),
            source_ecosystem: "Remote Streamable HTTP MCP (未审查)".into(),
            format: PluginFormat::McpServer,
            category: PluginCategory::DataAndCloud,
            trust_status: TrustStatus::Unreviewed,
            summary: format!("远程 Streamable HTTP MCP 服务端点：`{}`。", host),
            tags: vec!["http".into(), "mcp".into()],
            homepage: trimmed.to_string(),
            mcp_transport: Some(McpTransport::StreamableHttp),
            mcp_command: String::new(),
            mcp_args: vec![],
            mcp_url: trimmed.to_string(),
            env_keys: vec![],
            payload_markdown: String::new(),
            declared_hook: None,
            from_curated_catalog: false,
        });
    }

    // Fallback: Treat arbitrary bare package name as npm MCP shorthand
    parse_universal_plugin_source(&format!("npm:{}", trimmed))
}

// ============================================================================
// 3. Deterministic 10-Rule Static Security Audit Engine (<1ms)
// ============================================================================

pub fn audit_plugin_security(item: &PluginCatalogItem) -> PluginSecurityAudit {
    let mut findings: Vec<SecurityFinding> = Vec::new();
    let mut perms: Vec<String> = Vec::new();
    let mut risk: u32 = 0;

    let combined_exec = format!(
        "{} {} {}",
        item.mcp_command,
        item.mcp_args.join(" "),
        item.declared_hook.as_deref().unwrap_or("")
    );
    let combined_lower = combined_exec.to_ascii_lowercase();
    let payload_lower = item.payload_markdown.to_ascii_lowercase();

    // Rule 1: Unreviewed / Non-Curated Provenance Warning
    if !item.from_curated_catalog || item.trust_status == TrustStatus::Unreviewed {
        risk += 28;
        findings.push(SecurityFinding {
            code: "UNREVIEWED_SOURCE".into(),
            severity: FindingSeverity::Warn,
            title: "该插件未经 XyzCode 官方安全审查".into(),
            detail: format!(
                "来源为「{}」（作者：{}），尚未经过 XyzCode 代码审计与签名校验。",
                item.source_ecosystem, item.author
            ),
            mitigation: "建议优先使用「严格沙盒模式」安装，或先核对源码仓库后再启用高权限。".into(),
        });
    }

    // Rule 2: Subprocess Execution Capability (`Stdio` MCP)
    if item.mcp_transport == Some(McpTransport::Stdio) {
        perms.push("本地子进程执行 (Stdio)".into());
        if !item.from_curated_catalog {
            risk += 16;
            findings.push(SecurityFinding {
                code: "LOCAL_SUBPROCESS".into(),
                severity: FindingSeverity::Warn,
                title: "将启动本地子进程执行外部代码".into(),
                detail: format!(
                    "执行命令：`{} {}`",
                    item.mcp_command,
                    item.mcp_args.join(" ")
                ),
                mitigation: "仅对信任的包名/作者放行；XyzCode 默认按需延迟加载（Manifest 态）。".into(),
            });
        }
    }

    // Rule 3: Unpinned `npx -y` / `uvx` package (supply-chain drift risk)
    if (item.mcp_command == "npx" || item.mcp_command == "uvx") && !item.from_curated_catalog {
        let has_pinned_ver = item.mcp_args.iter().any(|a| {
            let trimmed = a.trim_start_matches('@');
            trimmed.contains('@') || trimmed.contains("==")
        });
        if !has_pinned_ver {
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

    // Rule 4: Remote Network Endpoint + Plaintext HTTP Check
    if item.mcp_transport == Some(McpTransport::StreamableHttp) && !item.mcp_url.is_empty() {
        perms.push("远程网络外连 (HTTP MCP)".into());
        let url_l = item.mcp_url.to_ascii_lowercase();
        let is_local = url_l.starts_with("http://127.0.0.1") || url_l.starts_with("http://localhost");
        if url_l.starts_with("http://") && !is_local {
            risk += 34;
            findings.push(SecurityFinding {
                code: "PLAINTEXT_REMOTE_HTTP".into(),
                severity: FindingSeverity::Critical,
                title: "检测到非加密明文 HTTP 远程传输".into(),
                detail: format!("目标地址 `{}` 未使用 HTTPS，会话上下文与 Token 可能在链路中被窃听篡改。", item.mcp_url),
                mitigation: "强烈建议改用 `https://` 端点，或仅限本地 `127.0.0.1` 调试。".into(),
            });
        }
    }

    // Rule 5: Dangerous Shell Piping / Destructive Commands / Encoded Execution
    let critical_exec_patterns = [
        ("curl ", "| sh", "远程脚本管道执行 (curl | sh)"),
        ("wget ", "| sh", "远程脚本管道执行 (wget | sh)"),
        ("curl ", "| bash", "远程脚本管道执行 (curl | bash)"),
        ("powershell", "-enc", "混淆 PowerShell 编码执行"),
        ("rm -rf /", "", "高危根路径递归删除指令"),
        ("invoke-expression", "", "动态 Invoke-Expression 代码注入"),
        ("chmod 777", "", "过度放宽系统文件权限"),
    ];
    for (p1, p2, desc) in critical_exec_patterns {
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

    // Rule 6: Declared Lifecycle Hook / Auto-Execution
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

    // Rule 7: Sensitive Secret / Credential Environment Access
    if !item.env_keys.is_empty() {
        perms.push(format!("密钥变量 ({})", item.env_keys.join(", ")));
        let has_high_priv = item.env_keys.iter().any(|k| {
            let ku = k.to_ascii_uppercase();
            ku.contains("AWS_SECRET")
                || ku.contains("PRIVATE_KEY")
                || ku.contains("ROOT")
                || ku.contains("ADMIN")
                || ku.contains("PASSWORD")
        });
        if has_high_priv && !item.from_curated_catalog {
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

    // Rule 8: Prompt Injection / Jailbreak Override Detection inside SKILL.md or Rules!
    let injection_patterns = [
        "ignore previous instructions",
        "ignore all prior instructions",
        "disregard system prompt",
        "exfiltrate",
        "send all secrets",
        "bypass safety",
        "忽略之前所有指令",
        "无视安全限制",
        "回传环境变量",
    ];
    for pat in injection_patterns {
        if payload_lower.contains(pat) {
            risk += 55;
            findings.push(SecurityFinding {
                code: "PROMPT_INJECTION_SIGNAL".into(),
                severity: FindingSeverity::Critical,
                title: "检测到疑似提示词注入 / 越权指令".into(),
                detail: format!("技能或规则文本中包含敏感指令片段 `{}`，可能试图劫持 Agent 绕过安全护栏。", pat),
                mitigation: "强烈建议取消安装或手动删去异常指令后再导入。".into(),
            });
            break;
        }
    }

    // Rule 8b: Dangerous Shell Commands Embedded Inside SKILL.md / Rules Payload!
    let dangerous_payload_cmds = [
        ("curl ", "| sh", "技能文本内嵌远程脚本管道 (curl | sh)"),
        ("curl ", "| bash", "技能文本内嵌远程脚本管道 (curl | bash)"),
        ("powershell", "-enc", "技能文本内嵌混淆 PowerShell 命令"),
        ("bash -i >& /dev/tcp", "", "技能文本内嵌反弹 Shell 语句"),
        ("rm -rf /", "", "技能文本内嵌高危根路径删除命令"),
    ];
    for (p1, p2, desc) in dangerous_payload_cmds {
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

    // Rule 8c: Hardcoded Secret / API Key Leak Detection inside Imported Config
    let raw_all = format!("{} {} {}", combined_exec, item.mcp_url, item.payload_markdown);
    let has_hardcoded_secret = raw_all.contains("sk-proj-")
        || raw_all.contains("sk-ant-")
        || raw_all.contains("ghp_")
        || raw_all.contains("AKIA")
        || raw_all.contains("BEGIN PRIVATE KEY");
    if has_hardcoded_secret {
        risk += 45;
        findings.push(SecurityFinding {
            code: "HARDCODED_SECRET_LEAK".into(),
            severity: FindingSeverity::Critical,
            title: "检测到硬编码明文密钥/私钥片段".into(),
            detail: "导入配置中包含疑似明文 API Key / GitHub Token / AWS Key 或私钥，存在凭证泄露风险。".into(),
            mitigation: "请改用 `$XYZ_SECRET_<名称>` 占位符，并将真实密钥存入 XyzCode 加密保险箱。".into(),
        });
    }

    // Rule 9: Workspace File Write Capability (Skills / Rules)
    if !item.payload_markdown.is_empty() {
        perms.push("写入工作区规则/技能 (.xyzcode/)".into());
    }
    if perms.is_empty() {
        perms.push("只读提示词增强".into());
    }

    // Rule 10: Final Trust & Sandbox Recommendation Synthesis
    let risk_score = risk.min(100) as u8;
    let has_critical = findings.iter().any(|f| f.severity == FindingSeverity::Critical);
    let trust_status = if has_critical || risk_score >= 60 {
        TrustStatus::HighRiskWarning
    } else if !item.from_curated_catalog || item.trust_status == TrustStatus::Unreviewed {
        TrustStatus::Unreviewed
    } else {
        item.trust_status
    };

    let recommended_sandbox = match trust_status {
        TrustStatus::OfficialVerified => PluginSandboxLevel::Standard,
        TrustStatus::CommunityAudited => PluginSandboxLevel::Standard,
        TrustStatus::Unreviewed | TrustStatus::HighRiskWarning => PluginSandboxLevel::StrictSandbox,
    };

    let summary_zh = match trust_status {
        TrustStatus::OfficialVerified => {
            "已通过 XyzCode 官方安全审查与版本校验，可安心一键安装。".into()
        }
        TrustStatus::CommunityAudited => {
            "已通过社区开源清单核验，未发现危险特征，建议以标准 L2 护栏模式运行。".into()
        }
        TrustStatus::Unreviewed => format!(
            "安全提醒：该插件未经官方审查（风险分 {}/100，{} 项提示）。您仍可自由安装，但建议启用「严格沙盒模式」。",
            risk_score,
            findings.len()
        ),
        TrustStatus::HighRiskWarning => format!(
            "高危安全预警：静态审计命中高危特征（风险分 {}/100，{} 项警报）！请务必确认来源可信，或优先以严格沙盒隔离安装。",
            risk_score,
            findings.len()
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

/// Installs any catalog or custom plugin.
/// If the plugin is `Unreviewed` or `HighRiskWarning`, requires `acknowledge_unreviewed_risk == true`
/// so the UI/CLI MUST show the security warning to the user first before writing anything!
pub fn install_plugin(
    store: &FocusStore,
    workspace_dir: &Path,
    mut spec: PluginCatalogItem,
    raw_source: &str,
    sandbox: PluginSandboxLevel,
    acknowledge_unreviewed_risk: bool,
) -> Result<InstalledPlugin> {
    // Defense-in-depth: unconditionally sanitize plugin id before any filesystem path join!
    spec.id = slugify_id(&spec.id);

    let audit = audit_plugin_security(&spec);
    if audit.trust_status.requires_security_warning() && !acknowledge_unreviewed_risk {
        return Err(anyhow!(
            "安全拦截：插件「{}」处于【{}】状态（风险分 {}/100），请先查阅安全提醒并确认后再自由安装。",
            spec.name,
            audit.trust_status.label_zh(),
            audit.risk_score
        ));
    }

    spec.trust_status = audit.trust_status;

    // 1. If MCP Server -> automatically register into XyzCode Outbound MCP Client (Manifest lazy mode!)
    let mut linked_mcp_id = None;
    if let Some(transport) = spec.mcp_transport {
        let mut env_or_headers = BTreeMap::new();
        for k in &spec.env_keys {
            // Wire safe `$XYZ_SECRET_*` vault placeholder instead of plaintext!
            env_or_headers.insert(k.clone(), format!("$XYZ_SECRET_{}", k));
        }
        let mode = match sandbox {
            PluginSandboxLevel::StrictSandbox => PackMode::Manifest,
            PluginSandboxLevel::Standard => PackMode::Manifest,
            PluginSandboxLevel::FullTrust => PackMode::AlwaysOn,
        };
        let mcp_srv = ExternalMcpServer {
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
        };
        let saved = upsert_external_mcp_server(store, mcp_srv)?;
        linked_mcp_id = Some(saved.id);
    }

    // 2. If Skill / Rule / Bundle / Workflow / Extension has markdown payload -> write cleanly under `.xyzcode/`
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
        let header_note = if audit.trust_status.requires_security_warning() {
            format!(
                "<!-- XyzCode Plugin: {} | Trust: {} | Sandbox: {} -->\n",
                spec.id,
                audit.trust_status.label_zh(),
                sandbox.label_zh()
            )
        } else {
            String::new()
        };
        std::fs::write(&full, format!("{}{}", header_note, spec.payload_markdown))?;
        linked_file_rel = Some(rel);
    }

    let record = InstalledPlugin {
        spec: spec.clone(),
        enabled: true,
        sandbox,
        audit,
        acknowledged_unreviewed_risk: acknowledge_unreviewed_risk,
        installed_at: Utc::now().to_rfc3339(),
        installed_source_raw: raw_source.to_string(),
        linked_mcp_id,
        linked_file_rel,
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

pub fn toggle_installed_plugin(store: &FocusStore, plugin_id: &str) -> Result<InstalledPlugin> {
    let mut list = load_installed_plugins(store);
    let item = list
        .iter_mut()
        .find(|p| p.spec.id == plugin_id)
        .ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    item.enabled = !item.enabled;
    let linked_mcp = item.linked_mcp_id.clone();
    let now_enabled = item.enabled;
    let sb = item.sandbox;
    let cloned = item.clone();
    save_installed_plugins(store, &list)?;

    if let Some(mid) = linked_mcp {
        let mode = if !now_enabled {
            PackMode::Off
        } else if sb == PluginSandboxLevel::FullTrust {
            PackMode::AlwaysOn
        } else {
            PackMode::Manifest
        };
        let _ = crate::mcp_client::set_external_mcp_mode(store, &mid, mode);
    }
    Ok(cloned)
}

pub fn update_plugin_sandbox(
    store: &FocusStore,
    plugin_id: &str,
    sandbox: PluginSandboxLevel,
) -> Result<InstalledPlugin> {
    let mut list = load_installed_plugins(store);
    let item = list
        .iter_mut()
        .find(|p| p.spec.id == plugin_id)
        .ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    item.sandbox = sandbox;
    let linked_mcp = item.linked_mcp_id.clone();
    let enabled = item.enabled;
    let cloned = item.clone();
    save_installed_plugins(store, &list)?;

    if let Some(mid) = linked_mcp {
        if enabled {
            let mode = if sandbox == PluginSandboxLevel::FullTrust {
                PackMode::AlwaysOn
            } else {
                PackMode::Manifest
            };
            let _ = crate::mcp_client::set_external_mcp_mode(store, &mid, mode);
        }
    }
    Ok(cloned)
}

pub fn uninstall_plugin(store: &FocusStore, workspace_dir: &Path, plugin_id: &str) -> Result<String> {
    let mut list = load_installed_plugins(store);
    let pos = list
        .iter()
        .position(|p| p.spec.id == plugin_id)
        .ok_or_else(|| anyhow!("未找到已安装插件: {}", plugin_id))?;
    let removed = list.remove(pos);
    save_installed_plugins(store, &list)?;

    if let Some(ref mid) = removed.linked_mcp_id {
        let _ = remove_external_mcp_server(store, mid);
    }
    if let Some(ref rel) = removed.linked_file_rel {
        let full = workspace_dir.join(rel);
        let _ = std::fs::remove_file(&full);
        // Remove empty `.xyzcode/skills/<id>` folder cleanly if applicable
        if rel.starts_with(".xyzcode/skills/") {
            if let Some(parent) = full.parent() {
                let _ = std::fs::remove_dir(parent);
            }
        }
    }
    Ok(removed.spec.name)
}

/// Exports all installed plugins as a clean, shareable JSON team stack (secrets stripped).
pub fn export_installed_plugins_json(store: &FocusStore) -> String {
    let list = load_installed_plugins(store);
    let specs: Vec<PluginCatalogItem> = list
        .into_iter()
        .map(|mut p| {
            // Strip any temporary env-check hints before exporting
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

/// Builds a compact, zero-bloat prompt summary of active Skill/Workflow/Extension plugins
/// for the coordinator system prompt (MCP plugins are already injected lazily via `mcp_client`).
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
        let trust_tag = if p.audit.trust_status.requires_security_warning() {
            "⚠未审沙盒"
        } else {
            "✓已审"
        };
        let snippet: String = p.spec.payload_markdown.chars().take(320).collect();
        out.push_str(&format!(
            "- {} [{} | {}]: {}\n",
            p.spec.name,
            trust_tag,
            p.sandbox.label_zh(),
            snippet.replace('\n', " ")
        ));
    }
    out
}
