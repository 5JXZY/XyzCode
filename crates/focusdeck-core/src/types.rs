//! Strongly-typed core domain models for XyzCode (100% Pure Rust).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const COORDINATOR_SESSION_ID: &str = "focusdeck-coordinator-main";
pub const DEFAULT_L2_MAX_CHARS: usize = 450;
pub const DEFAULT_SOFT_COMPACT_RATIO: f64 = 0.60;
pub const DEFAULT_TASK_TOKEN_HARD_CAP_TAU: u64 = 300_000;
pub const DEFAULT_DAILY_BUDGET_TAU: u64 = 2_000_000;

/// Weighted token cost constants (arXiv:2612.13801 Eq. 3): 1.0*uncached + 0.2*cached + 4.0*output
pub fn compute_weighted_tau(uncached_input: u64, cache_read: u64, output: u64) -> u64 {
    let tau = (uncached_input as f64) * 1.0 + (cache_read as f64) * 0.2 + (output as f64) * 4.0;
    tau.round() as u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionMode {
    /// K>=3 Always-On Steward: splits parallel work into isolated workers + L2 pyramid decisions.
    Steward,
    /// K=1 Direct Chat: zero coordination tax for quick single-thread fixes.
    Direct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    DeepSeek,
    MiniMax,
    Zhipu,
    OpenAI,
    Gemini,
    OpenRouter,
    SiliconFlow,
    Ollama,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderPreset {
    pub kind: ProviderKind,
    pub name: &'static str,
    pub tagline: &'static str,
    pub base_url: &'static str,
    pub default_model: &'static str,
    pub fast_model: &'static str,
    pub requires_key: bool,
}

pub fn provider_presets() -> Vec<ProviderPreset> {
    vec![
        ProviderPreset {
            kind: ProviderKind::DeepSeek,
            name: "DeepSeek",
            tagline: "高性价比主力推理与代码模型（原生前缀缓存优惠）",
            base_url: "https://api.deepseek.com/v1",
            default_model: "deepseek-chat",
            fast_model: "deepseek-chat",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::MiniMax,
            name: "MiniMax",
            tagline: "MiniMax M2.5 / M2.7 极速高吞吐与注意力引擎原厂生态",
            base_url: "https://api.minimaxi.com/v1",
            default_model: "MiniMax-M2.5",
            fast_model: "MiniMax-M2.5-highspeed",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::Zhipu,
            name: "智谱 GLM",
            tagline: "GLM-4-Plus / Flash 中文长上下文与强工具调用",
            base_url: "https://open.bigmodel.cn/api/paas/v4",
            default_model: "glm-4-plus",
            fast_model: "glm-4-flash",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::OpenAI,
            name: "OpenAI",
            tagline: "GPT-4.1 / GPT-4.1-mini / o4-mini 全能编码推理",
            base_url: "https://api.openai.com/v1",
            default_model: "gpt-4.1",
            fast_model: "gpt-4.1-mini",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::Gemini,
            name: "Google Gemini",
            tagline: "Gemini 2.5 Pro / Flash 超大上下文与高性价比后台执行",
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
            default_model: "gemini-2.5-pro",
            fast_model: "gemini-2.5-flash",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::OpenRouter,
            name: "OpenRouter",
            tagline: "一个 Key 聚合全球顶级开源与闭源模型",
            base_url: "https://openrouter.ai/api/v1",
            default_model: "deepseek/deepseek-chat-v3-0324",
            fast_model: "google/gemini-2.5-flash",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::SiliconFlow,
            name: "硅基流动",
            tagline: "国内直连高速 DeepSeek / Qwen / GLM 托管",
            base_url: "https://api.siliconflow.cn/v1",
            default_model: "deepseek-ai/DeepSeek-V3",
            fast_model: "Qwen/Qwen2.5-Coder-32B-Instruct",
            requires_key: true,
        },
        ProviderPreset {
            kind: ProviderKind::Ollama,
            name: "Ollama 本地离线",
            tagline: "零费用纯本地离线模型（Qwen2.5-Coder / DeepSeek-R1）",
            base_url: "http://127.0.0.1:11434/v1",
            default_model: "qwen2.5-coder:14b",
            fast_model: "qwen2.5-coder:7b",
            requires_key: false,
        },
        ProviderPreset {
            kind: ProviderKind::Custom,
            name: "自定义端点",
            tagline: "任意 vLLM / LiteLLM / OneAPI OpenAI 兼容网关",
            base_url: "",
            default_model: "",
            fast_model: "",
            requires_key: false,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningEffort {
    Off,
    #[default]
    Auto,
    Low,
    Medium,
    High,
    Max,
}

impl ReasoningEffort {
    pub fn all() -> &'static [Self] {
        &[
            Self::Off,
            Self::Auto,
            Self::Low,
            Self::Medium,
            Self::High,
            Self::Max,
        ]
    }

    pub fn as_api_str(&self) -> Option<&'static str> {
        match self {
            ReasoningEffort::Off => Some("none"),
            ReasoningEffort::Auto => None,
            ReasoningEffort::Low => Some("low"),
            ReasoningEffort::Medium => Some("medium"),
            ReasoningEffort::High => Some("high"),
            ReasoningEffort::Max => Some("xhigh"),
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            ReasoningEffort::Off => "关闭",
            ReasoningEffort::Auto => "自动",
            ReasoningEffort::Low => "轻量",
            ReasoningEffort::Medium => "标准",
            ReasoningEffort::High => "深度",
            ReasoningEffort::Max => "极限",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ReasoningEffort::Off => "思考:关闭",
            ReasoningEffort::Auto => "思考:自动",
            ReasoningEffort::Low => "思考:轻量",
            ReasoningEffort::Medium => "思考:标准",
            ReasoningEffort::High => "思考:深度",
            ReasoningEffort::Max => "思考:极限",
        }
    }

    pub fn desc(&self) -> &'static str {
        match self {
            ReasoningEffort::Off => "关闭深度思考，最低延迟极速响应",
            ReasoningEffort::Auto => "由模型按任务复杂度自适应决定",
            ReasoningEffort::Low => "轻度推理，兼顾响应速度与准确度",
            ReasoningEffort::Medium => "均衡思考深度，适合日常开发与分析",
            ReasoningEffort::High => "深度推理，适合复杂架构、排错与审查",
            ReasoningEffort::Max => "拉满思考预算，攻克高难度复杂问题",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            ReasoningEffort::Off => ReasoningEffort::Auto,
            ReasoningEffort::Auto => ReasoningEffort::Low,
            ReasoningEffort::Low => ReasoningEffort::Medium,
            ReasoningEffort::Medium => ReasoningEffort::High,
            ReasoningEffort::High => ReasoningEffort::Max,
            ReasoningEffort::Max => ReasoningEffort::Off,
        }
    }
}

/// First-class Workspace vs Full-Access vs Read-Only execution permission level selectable right in the chat bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    /// Default safe workspace mode: file access confined to current workspace + high-stakes command guard.
    #[default]
    WorkspaceDefault,
    /// Full autonomous access: allows cross-directory read/write & bypasses high-stakes confirmation prompts
    /// (still respects encrypted Vault & private key fence).
    FullAccess,
    /// Strict read-only planning & analysis mode: blocks file writes and shell execution.
    ReadOnly,
}

impl PermissionLevel {
    pub fn all() -> &'static [Self] {
        &[Self::WorkspaceDefault, Self::FullAccess, Self::ReadOnly]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorkspaceDefault => "workspace_default",
            Self::FullAccess => "full_access",
            Self::ReadOnly => "read_only",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim() {
            "full_access" | "full" => Self::FullAccess,
            "read_only" | "readonly" => Self::ReadOnly,
            _ => Self::WorkspaceDefault,
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            Self::WorkspaceDefault => "工作区",
            Self::FullAccess => "完全权限",
            Self::ReadOnly => "仅只读",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::WorkspaceDefault => "默认工作区权限",
            Self::FullAccess => "完全权限（全自主放行）",
            Self::ReadOnly => "仅只读（安全规划模式）",
        }
    }

    pub fn desc(&self) -> &'static str {
        match self {
            Self::WorkspaceDefault => "读写严格限定当前工作区，高危命令需拍板确认",
            Self::FullAccess => "允许跨目录读写与免确认执行命令（仍守密钥保险箱底线）",
            Self::ReadOnly => "仅阅读检索与分析，禁止修改任何文件或运行 Shell",
        }
    }
}

/// XyzCode Dotfiles-friendly portable settings (`~/.xyzcode/settings.json`, zero API secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableSettings {
    pub version: String,
    pub interaction_mode: InteractionMode,
    pub profession_id: String,
    pub reasoning_effort: ReasoningEffort,
    pub default_compute_spec: ComputeSpec,
    pub guardrails: GuardrailSettings,
    pub ui_dark_mode: bool,
    pub ui_split_ratio: f32,
    pub ui_sidebar_open: bool,
    pub ui_split_diff_open: bool,
    pub ui_inspector_open: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub default_model: String,
    pub fast_model: String,
    pub enabled: bool,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl ProviderConfig {
    pub fn masked_key(&self) -> String {
        let s = self.api_key.trim();
        if s.is_empty() {
            return "无 Key".to_string();
        }
        let chars: Vec<char> = s.chars().collect();
        if chars.len() <= 8 {
            return "••••••••".to_string();
        }
        let head: String = chars[..4].iter().collect();
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("{}••••{}", head, tail)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliDriverInfo {
    pub id: String,
    pub name: String,
    pub command: String,
    pub installed: bool,
    pub resolved_path: Option<String>,
    pub tagline: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub id: String,
    pub name: String,
    pub args_summary: String,
    pub result_summary: String,
    pub status: String, // running | done | blocked | error
    pub duration_ms: u64,
    pub raw_output_chars: usize,
    pub compressed_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub title: String,
    pub status: String, // pending | in_progress | done | failed
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRef {
    pub title: String,
    pub path: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TurnMetrics {
    pub weighted_tau: u64,
    pub prompt_tokens: u64,
    pub cached_tokens: u64,
    pub completion_tokens: u64,
    pub duration_ms: u64,
    #[serde(default)]
    pub hit_step_limit: bool,
}

impl TurnMetrics {
    pub fn cache_hit_pct(&self) -> u32 {
        let total_in = self.prompt_tokens.max(self.cached_tokens);
        if total_in == 0 {
            0
        } else {
            ((self.cached_tokens as f64 / total_in as f64) * 100.0).round() as u32
        }
    }

    /// Output throughput in tokens/sec (`tok/s`) for this turn.
    pub fn tokens_per_sec(&self) -> f64 {
        if self.duration_ms < 10 || self.completion_tokens == 0 {
            0.0
        } else {
            self.completion_tokens as f64 / (self.duration_ms as f64 / 1000.0)
        }
    }
}

/// Real-time & last-turn model throughput snapshot rendered right beside the bottom model switcher.
#[derive(Debug, Clone, Default)]
pub struct ModelSpeedSnapshot {
    pub tps: f64,
    pub is_live: bool,
    pub cache_hit_pct: u32,
    pub context_tokens: u64,
    pub context_window: u64,
    pub context_pct: u32,
    pub active_messages: usize,
    pub last_duration_ms: u64,
    pub last_completion_tokens: u64,
}

/// Formats token counts cleanly (`0`, `850`, `1.8k`, `128k`).
pub fn format_compact_tokens(n: u64) -> String {
    if n < 1_000 {
        n.to_string()
    } else if n < 10_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        format!("{}k", (n as f64 / 1_000.0).round() as u64)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub session_id: String,
    pub turn: u32,
    pub role: String, // user | assistant | system
    pub content: String,
    pub mode: InteractionMode,
    pub tool_calls: Vec<ToolCallRecord>,
    pub dispatched_task_ids: Vec<String>,
    pub model_label: Option<String>,
    #[serde(default)]
    pub reasoning_summary: Option<String>,
    #[serde(default)]
    pub plan_steps: Vec<PlanStep>,
    #[serde(default)]
    pub artifacts: Vec<ArtifactRef>,
    #[serde(default)]
    pub turn_metrics: Option<TurnMetrics>,
    pub compacted: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerbatimRecallHit {
    pub message_id: String,
    pub session_id: String,
    pub turn: u32,
    pub role: String,
    pub snippet: String,
    pub created_at: String,
    pub surrounding: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Queued,
    Running,
    Prechecking,
    Verifying,
    NeedsReview,
    Reworking,
    Stalled,
    Done,
    Failed,
    Stopped,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Queued => "queued",
            TaskStatus::Running => "running",
            TaskStatus::Prechecking => "prechecking",
            TaskStatus::Verifying => "verifying",
            TaskStatus::NeedsReview => "needs_review",
            TaskStatus::Reworking => "reworking",
            TaskStatus::Stalled => "stalled",
            TaskStatus::Done => "done",
            TaskStatus::Failed => "failed",
            TaskStatus::Stopped => "stopped",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            TaskStatus::Queued
                | TaskStatus::Running
                | TaskStatus::Prechecking
                | TaskStatus::Verifying
                | TaskStatus::Reworking
        )
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenLedger {
    pub uncached_input: u64,
    pub cache_read: u64,
    pub output: u64,
    pub weighted_tau: u64,
    pub requests: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeInfo {
    pub repo_cwd: String,
    pub worktree_path: String,
    pub branch: String,
    pub merged: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HonestExitKind {
    Success,
    Budget,
    Stall,
    HighStakesBlocked,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentLayer {
    Harness,
    Loop,
    Graph,
}

impl AgentLayer {
    pub fn label(&self) -> &'static str {
        match self {
            AgentLayer::Harness => "HARNESS (空间层)",
            AgentLayer::Loop => "LOOP (时间循环层)",
            AgentLayer::Graph => "GRAPH (结构编排层)",
        }
    }
}

/// Goldmine #4: 0-Token 16-Failure Root-Cause Diagnosis (XyzCode 16-failure catalog).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureDiagnosis {
    pub code: u8, // 1..=16
    pub layer: AgentLayer,
    pub title: String,
    pub evidence: String,
    pub one_click_cure: String,
}

/// F3 (Max Xu Durable FS + On-Demand OS): Explicitly declared compute attachment profile (never guessed!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputeProfile {
    /// L0: Pure Rust Workspace State API only (read/write/edit/list/search — 0 shell, 0 VM wake).
    FsDirect,
    /// L1: Sandboxed local OS shell attached on-demand per tool call.
    LocalShell,
    /// L2: Isolated Git Worktree (physical branch isolation for parallel tasks).
    IsolatedWorktree,
    /// L3: Remote SSH / Docker / GPU host explicitly attached for heavy compute (Blender/FFmpeg/CUDA).
    RemoteSshGpu,
}

impl Default for ComputeProfile {
    fn default() -> Self {
        ComputeProfile::IsolatedWorktree
    }
}

impl ComputeProfile {
    pub fn label(&self) -> &'static str {
        match self {
            ComputeProfile::FsDirect => "L0 · FS-Direct (零进程)",
            ComputeProfile::LocalShell => "L1 · 本机受控 Shell",
            ComputeProfile::IsolatedWorktree => "L2 · Worktree 物理隔离",
            ComputeProfile::RemoteSshGpu => "L3 · 远端 SSH / GPU",
        }
    }

    pub fn short_tag(&self) -> &'static str {
        match self {
            ComputeProfile::FsDirect => "L0 FS",
            ComputeProfile::LocalShell => "L1 Local",
            ComputeProfile::IsolatedWorktree => "L2 Worktree",
            ComputeProfile::RemoteSshGpu => "L3 SSH·GPU",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComputeSpec {
    #[serde(default)]
    pub profile: ComputeProfile,
    #[serde(default)]
    pub remote_target: Option<String>, // e.g. "gpu-box@10.0.0.8:/workspace"
    #[serde(default)]
    pub ssh_jump_host: Option<String>, // Optional SSH ProxyJump bastion (`user@bastion`)
    #[serde(default)]
    pub gpu_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub session_id: String,
    pub title: String,
    pub cwd: String,
    pub prompt: String,
    pub acceptance_criteria: String,
    pub expected_files: Vec<String>,
    pub check_commands: Vec<String>,
    pub status: TaskStatus,
    pub rework_count: u32,
    pub escalated: bool,
    pub defect_history: Vec<u32>,
    pub token_ledger: TokenLedger,
    pub token_cap_tau: u64,
    pub routed_model: String,
    #[serde(default)]
    pub compute_spec: ComputeSpec,
    pub worktree: Option<WorktreeInfo>,
    pub last_summary: String,
    pub last_diagnosis: Option<FailureDiagnosis>,
    pub live_heartbeat: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutboxLevel {
    L0,
    L1,
    L2,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxItem {
    pub id: String,
    pub level: OutboxLevel,
    pub kind: String, // delivery | decision | error | l5_proposal | brief
    pub task_id: Option<String>,
    pub title: String,
    pub summary: String,
    pub diagnosis: Option<FailureDiagnosis>,
    pub checkpoint_id: Option<String>,
    #[serde(default)]
    pub base_tree_sha: Option<String>,
    pub budget_fuse_tripped: bool,
    pub high_stakes_blocked: bool,
    pub status: String, // unread | acted | dismissed
    pub action_note: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: String,
    pub kind: String, // constraint | question
    pub content: String,
    pub status: String, // active | resolved
    pub hit_count: u32,
    pub last_hit_at: Option<String>,
    pub created_model: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadEndEntry {
    pub id: String,
    pub cwd: String,
    pub problem: String,
    pub attempted_approach: String,
    pub reason: String,
    pub hit_count: u32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCheckpoint {
    pub id: String,
    pub task_id: String,
    pub turn: u32,
    pub repo_cwd: String,
    pub ref_name: String,
    pub commit_hash: String,
    pub summary: String,
    pub changed_files: usize,
    #[serde(default)]
    pub pinned: bool,
    pub created_at: String,
}

/// F1: Atomic Turn + Workspace Filesystem Fork Result (fixes Pi Durable's conversation/FS split).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtomicForkResult {
    pub fork_session_id: String,
    pub source_turn: u32,
    pub messages_copied: usize,
    pub ledger_rules_copied: usize,
    pub checkpoint_id: Option<String>,
    pub worktree: Option<WorktreeInfo>,
    pub summary: String,
}

/// F2: External File Drift Detection while a task/compute is paused (W@v1 -> W@v2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceDriftReport {
    pub drifted: bool,
    pub base_tree_sha: String,
    pub current_tree_sha: String,
    pub changed_files: Vec<String>,
    pub diff_summary: String,
}

/// F2 (FIG. 03): Two explicit, honest continuation semantics after external workspace drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContinueMode {
    /// resume(A): Resume paused task bound to W@v1 on an isolated branch (never overwrites fresh main edits!).
    ResumeIsolatedV1,
    /// attach(W@v2): Start clean continuation attached to latest main W@v2 with injected v1->v2 diff summary.
    AttachLatestV2,
}

/// F4: North-Star Decoupled Telemetry (FS-Direct savings + Attach / Handoff latency).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecoupledTelemetry {
    pub fs_direct_calls: u64,
    pub compute_exec_calls: u64,
    pub fs_direct_ratio_pct: u32,
    pub avg_attach_ms: u64,
    pub avg_handoff_ms: u64,
    pub last_attach_ms: u64,
    pub last_handoff_ms: u64,
}

/// F5: GlideFS-inspired Flat Checkpoint GC Report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckpointGcReport {
    pub total_before: usize,
    pub kept: usize,
    pub pinned_kept: usize,
    pub pruned_refs: usize,
    pub git_gc_ran: bool,
    pub summary: String,
}

/// Goldmine #4: 5-Minute Readable Execution Trace Row (fuels Layer Doctor & L5 Evolution).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskTrace {
    pub id: String,
    pub task_id: String,
    pub step: String,
    pub attempt: u32,
    pub passed: bool,
    pub fail_code: Option<u8>,
    pub layer: Option<AgentLayer>,
    pub detail: String,
    pub weighted_tau: u64,
    pub duration_ms: u64,
    pub created_at: String,
}

/// Goldmine #5: Harness Decay Subtraction Audit item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecayAuditItem {
    pub target_id: String,
    pub target_kind: String, // ledger_rule | custom_workflow
    pub label: String,
    pub age_days: i64,
    pub hit_count: u32,
    pub recommendation: String,
}

/// Goldmine #5: L5 Self-Harness Improvement Proposal (always requires human L2 approval!).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct L5Proposal {
    pub id: String,
    pub top_failure_code: u8,
    pub occurrence_count: u32,
    pub layer: AgentLayer,
    pub pyramid_level: String, // Codebase | Static Check | Tool/Hook | Prose
    pub title: String,
    pub rationale: String,
    pub suggested_action: String,
    pub status: String, // pending | approved | dismissed
    pub created_at: String,
}

/// Goldmine #7: Cost per Successful Task (real ROI replacing naive per-token pricing).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RealRoiSummary {
    pub total_tasks: u32,
    pub accepted_tasks: u32,
    pub failed_or_stalled_tasks: u32,
    pub first_pass_rate_pct: u32,
    pub total_weighted_tau: u64,
    pub wasted_weighted_tau: u64,
    pub waste_ratio_pct: u32,
    pub avg_tau_per_accepted: u64,
    pub estimated_savings_vs_flagship_pct: u32,
    pub dead_end_prune_hits: u32,
    pub aci_chars_saved: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomWorkflow {
    pub id: String,
    pub title: String,
    pub profession_id: String,
    pub prompt_skeleton: String,
    pub acceptance_criteria: String,
    pub expected_files: Vec<String>,
    pub check_commands: Vec<String>,
    pub force_flagship: bool,
    pub use_count: u32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotifyChannelConfig {
    pub id: String,
    pub name: String,
    pub channel_type: String,
    pub enabled: bool,
    pub two_way_enabled: bool,
    pub config: HashMap<String, String>,
    pub created_at: String,
}

fn default_max_agent_steps() -> usize {
    25
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailSettings {
    pub auto_verify: bool,
    pub protect_existing_tests: bool,
    pub enforce_contract_files: bool,
    pub enforce_high_stakes: bool,
    pub auto_worktree_on_overlap: bool,
    pub max_auto_reworks: u32,
    #[serde(default = "default_max_agent_steps")]
    pub max_agent_steps: usize,
    pub task_token_hard_cap_tau: u64,
    pub soft_compact_ratio: f64,
    pub desktop_popup_enabled: bool,
    pub default_check_commands: Vec<String>,
}

impl Default for GuardrailSettings {
    fn default() -> Self {
        Self {
            auto_verify: false,
            protect_existing_tests: true,
            enforce_contract_files: true,
            enforce_high_stakes: true,
            auto_worktree_on_overlap: true,
            max_auto_reworks: 3,
            max_agent_steps: default_max_agent_steps(),
            task_token_hard_cap_tau: DEFAULT_TASK_TOKEN_HARD_CAP_TAU,
            soft_compact_ratio: DEFAULT_SOFT_COMPACT_RATIO,
            desktop_popup_enabled: true,
            default_check_commands: vec![],
        }
    }
}
