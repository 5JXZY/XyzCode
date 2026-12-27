//! FocusDeck Studio Pure-Rust Orchestrator — Unifying MiniMax Bunny Attention Engine,
//! All 7 Reverse-Thinking Goldmines, Orca Diff-Annotations & CLI Parity, and T3 Code Hidden Checkpoints.

use crate::agent::{
    detect_env_provider_keys, discover_cli_drivers, run_byok_agent, run_external_cli, ByokRequest,
};
use crate::git::{
    compact_hidden_checkpoints, compute_drift_diff_summary, compute_workspace_tree_sha,
    create_hidden_checkpoint, create_isolated_worktree, fork_worktree_from_commit,
    merge_and_cleanup_worktree, restore_hidden_checkpoint,
};
use crate::goldmines::{
    audit_git_diff_against_contract, compute_real_roi, diagnose_failure_layer,
    evaluate_honest_exit, generate_l5_proposal, run_harness_decay_audit,
    stage_permission_boundary, FailureContext, PipelineStage,
};
use crate::notify::{send_channel_message, send_desktop_popup};
use crate::professions::get_profession;
use crate::store::FocusStore;
use crate::tools::{detect_high_stakes, execute_sandboxed_shell};
use crate::types::{
    AtomicForkResult, ChatMessage, CheckpointGcReport, CliDriverInfo, ComputeProfile, ComputeSpec,
    ContinueMode, CustomWorkflow, DeadEndEntry, DecayAuditItem, DecoupledTelemetry,
    FailureDiagnosis, HonestExitKind, InteractionMode, L5Proposal, LedgerEntry,
    NotifyChannelConfig, OutboxItem, OutboxLevel, PortableSettings, ProviderConfig, ProviderKind,
    RealRoiSummary, ReasoningEffort, Task, TaskStatus, TaskTrace, TokenLedger, VerbatimRecallHit,
    WorkspaceDriftReport, COORDINATOR_SESSION_ID, DEFAULT_L2_MAX_CHARS,
    provider_presets,
};
use anyhow::Result;
use chrono::Utc;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::Instant;
use uuid::Uuid;

pub fn default_state_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".focusdeck-studio-rs")
}

pub struct FocusOrchestrator {
    pub state_dir: PathBuf,
    pub store: Arc<FocusStore>,
    pub coordinator_busy: AtomicBool,
    pub aci_chars_saved: AtomicU64,
    pub streaming_preview: Mutex<String>,
    pub live_heartbeat: Mutex<String>,
    pub terminal_history: Mutex<Vec<(String, String, i32)>>, // (command, full raw output, exit_code)
    pub cli_drivers: Mutex<Vec<CliDriverInfo>>,
}

impl FocusOrchestrator {
    pub fn open(state_dir: Option<PathBuf>, default_workspace: Option<PathBuf>) -> Result<Arc<Self>> {
        let dir = state_dir.unwrap_or_else(default_state_dir);
        std::fs::create_dir_all(&dir)?;
        let store = Arc::new(FocusStore::open(&dir.join("focusdeck.sqlite"))?);

        if store.get_meta("workspace_dir").is_none() {
            let ws = default_workspace
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            store.set_meta("workspace_dir", &ws.to_string_lossy())?;
        }
        if store.get_meta("interaction_mode").is_none() {
            store.set_meta("interaction_mode", "steward")?;
        }
        if store.get_meta("profession_id").is_none() {
            store.set_meta("profession_id", "fullstack")?;
        }

        // Seed welcome message in permanent continuous thread (NO "New Chat" button!)
        if store.list_messages(COORDINATOR_SESSION_ID, false, 1).is_empty() {
            let welcome = ChatMessage {
                id: "msg_welcome_0".into(),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: 1,
                role: "assistant".into(),
                content: [
                    "欢迎来到 FocusDeck Studio · 100% 纯 Rust 原生专注工作台 (v1.1.0 · MITNC-1.0)。",
                    "",
                    "• 零 Electron / 零 Node / 零 JS：单文件原生二进制，GPU 60fps 渲染，常驻内存 ~25 MB，0-Token 休眠待命。",
                    "• 永久单一主线（无「新建对话」按钮）：所有决策与原文自动落盘 SQLite WAL + FTS5，0.6E 后台软压跨月不丢。",
                    "• 全量内置 7 大逆向金矿：既有测试硬锁防作弊(#10) · 连续 2 轮收敛停滞检测(#08/#09) · 人机双轨 ACI 日志手术刀(#02) · 16 故障三层归因诊断器 · 规则防腐减法体检 · 打破致命三角隔离流水线 · 单次成功成本 ROI。",
                    "• 吸收 Orca & T3 Code 精华：Hidden Git Ref 隐式无痕检查点 · Diff 行级批注直发 Agent · 外部 CLI 统管 (dsh/codex/gemini/opencode) · 14 渠道提醒与 14 职业包。",
                ]
                .join("\n"),
                mode: InteractionMode::Steward,
                tool_calls: vec![],
                dispatched_task_ids: vec![],
                model_label: Some("FocusDeck Rust Engine".into()),
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            };
            let _ = store.append_message(&welcome);
        }

        let drivers = discover_cli_drivers();
        Ok(Arc::new(Self {
            state_dir: dir,
            store,
            coordinator_busy: AtomicBool::new(false),
            aci_chars_saved: AtomicU64::new(0),
            streaming_preview: Mutex::new(String::new()),
            live_heartbeat: Mutex::new(String::new()),
            terminal_history: Mutex::new(Vec::new()),
            cli_drivers: Mutex::new(drivers),
        }))
    }

    pub fn workspace_dir(&self) -> PathBuf {
        self.store
            .get_meta("workspace_dir")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }

    pub fn set_workspace_dir(&self, path: &Path) -> Result<()> {
        let s = path.to_string_lossy().to_string();
        self.store.set_meta("workspace_dir", &s)?;
        let mut recent = self.recent_workspaces();
        recent.retain(|p| !p.eq_ignore_ascii_case(&s));
        recent.insert(0, s);
        recent.truncate(8);
        let _ = self
            .store
            .set_meta("recent_workspaces", &serde_json::to_string(&recent)?);
        Ok(())
    }

    pub fn recent_workspaces(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .store
            .get_meta("recent_workspaces")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cur = self.workspace_dir().to_string_lossy().to_string();
        if !list.iter().any(|p| p.eq_ignore_ascii_case(&cur)) {
            list.insert(0, cur);
        }
        list
    }

    pub fn mode(&self) -> InteractionMode {
        match self.store.get_meta("interaction_mode").as_deref() {
            Some("direct") => InteractionMode::Direct,
            _ => InteractionMode::Steward,
        }
    }

    pub fn set_mode(&self, m: InteractionMode) -> Result<()> {
        let s = match m {
            InteractionMode::Direct => "direct",
            InteractionMode::Steward => "steward",
        };
        self.store.set_meta("interaction_mode", s)
    }

    pub fn profession_id(&self) -> String {
        self.store
            .get_meta("profession_id")
            .unwrap_or_else(|| "fullstack".into())
    }

    pub fn set_profession_id(&self, id: &str) -> Result<()> {
        let p = get_profession(id);
        self.store.set_meta("profession_id", p.id)
    }

    pub fn reasoning_effort(&self) -> ReasoningEffort {
        match self.store.get_meta("reasoning_effort").as_deref() {
            Some("low") => ReasoningEffort::Low,
            Some("medium") => ReasoningEffort::Medium,
            Some("high") => ReasoningEffort::High,
            _ => ReasoningEffort::Auto,
        }
    }

    pub fn set_reasoning_effort(&self, effort: ReasoningEffort) -> Result<()> {
        let s = match effort {
            ReasoningEffort::Auto => "auto",
            ReasoningEffort::Low => "low",
            ReasoningEffort::Medium => "medium",
            ReasoningEffort::High => "high",
        };
        self.store.set_meta("reasoning_effort", s)
    }

    pub fn save_provider(
        &self,
        kind: ProviderKind,
        name: String,
        base_url: String,
        api_key: String,
        default_model: String,
        fast_model: String,
        is_default: bool,
    ) -> Result<ProviderConfig> {
        let now = Utc::now().to_rfc3339();
        let existing = self.store.list_providers();
        let cfg = ProviderConfig {
            id: format!("prov_{}", &Uuid::new_v4().to_string()[..8]),
            kind,
            name: name.trim().to_string(),
            base_url: base_url.trim().trim_end_matches('/').to_string(),
            api_key: api_key.trim().to_string(),
            default_model: default_model.trim().to_string(),
            fast_model: fast_model.trim().to_string(),
            enabled: true,
            is_default: is_default || existing.is_empty(),
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.upsert_provider(&cfg)?;
        Ok(cfg)
    }

    /// Edits an existing provider in-place; leaving `api_key` blank preserves the previously saved key.
    #[allow(clippy::too_many_arguments)]
    pub fn update_provider(
        &self,
        id: &str,
        kind: ProviderKind,
        name: String,
        base_url: String,
        api_key: String,
        default_model: String,
        fast_model: String,
        is_default: bool,
    ) -> Result<ProviderConfig> {
        let existing = self
            .store
            .list_providers()
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("未找到提供商 {}", id))?;
        let final_key = if api_key.trim().is_empty() {
            existing.api_key
        } else {
            api_key.trim().to_string()
        };
        let cfg = ProviderConfig {
            id: existing.id,
            kind,
            name: name.trim().to_string(),
            base_url: base_url.trim().trim_end_matches('/').to_string(),
            api_key: final_key,
            default_model: default_model.trim().to_string(),
            fast_model: fast_model.trim().to_string(),
            enabled: existing.enabled,
            is_default,
            created_at: existing.created_at,
            updated_at: Utc::now().to_rfc3339(),
        };
        self.store.upsert_provider(&cfg)?;
        Ok(cfg)
    }

    /// One-click switch default flagship BYOK provider.
    pub fn set_default_provider(&self, id: &str) -> Result<ProviderConfig> {
        let mut target = self
            .store
            .list_providers()
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("未找到提供商 {}", id))?;
        target.is_default = true;
        target.enabled = true;
        target.updated_at = Utc::now().to_rfc3339();
        self.store.upsert_provider(&target)?;
        Ok(target)
    }

    /// Scans local environment variables (`DEEPSEEK_API_KEY`, `OPENAI_API_KEY`, etc.) and imports them cleanly.
    pub fn import_env_providers(&self) -> Result<Vec<String>> {
        let found = detect_env_provider_keys();
        let presets = provider_presets();
        let existing = self.store.list_providers();
        let mut imported = Vec::new();
        for (kind, var_name, key) in found {
            let Some(preset) = presets.iter().find(|p| p.kind == kind) else { continue };
            if let Some(prev) = existing.iter().find(|p| p.kind == kind) {
                let _ = self.update_provider(
                    &prev.id,
                    kind,
                    prev.name.clone(),
                    prev.base_url.clone(),
                    key,
                    prev.default_model.clone(),
                    prev.fast_model.clone(),
                    prev.is_default,
                )?;
                imported.push(format!("{} (更新自 {})", prev.name, var_name));
            } else {
                let is_first = self.store.list_providers().is_empty();
                let _ = self.save_provider(
                    kind,
                    preset.name.to_string(),
                    preset.base_url.to_string(),
                    key,
                    preset.default_model.to_string(),
                    preset.fast_model.to_string(),
                    is_first,
                )?;
                imported.push(format!("{} (导入自 {})", preset.name, var_name));
            }
        }
        Ok(imported)
    }

    /// Orca Dotfiles Parity: exports sanitized preferences (zero API keys) to `~/.focusdeck-studio-rs/settings.json` or custom path.
    pub fn export_portable_settings(&self, custom_path: Option<&Path>) -> Result<PathBuf> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("settings.json"));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let settings = PortableSettings {
            version: "1.1.0".into(),
            interaction_mode: self.mode(),
            profession_id: self.profession_id(),
            reasoning_effort: self.reasoning_effort(),
            default_compute_spec: self.default_compute_spec(),
            guardrails: self.store.get_guardrails(),
            ui_dark_mode: self.store.get_meta("ui_dark_mode").map(|v| v != "0").unwrap_or(true),
            ui_split_ratio: self
                .store
                .get_meta("ui_split_ratio")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.50)
                .clamp(0.32, 0.72),
            ui_sidebar_open: self.store.get_meta("ui_sidebar_open").map(|v| v != "0").unwrap_or(true),
            ui_split_diff_open: self.store.get_meta("ui_split_diff_open").map(|v| v != "0").unwrap_or(true),
            ui_inspector_open: self.store.get_meta("ui_inspector_open").map(|v| v != "0").unwrap_or(true),
        };
        std::fs::write(&path, serde_json::to_string_pretty(&settings)?)?;
        Ok(path)
    }

    /// Orca Dotfiles Parity: imports sanitized preferences from `settings.json`.
    pub fn import_portable_settings(&self, custom_path: Option<&Path>) -> Result<PortableSettings> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("settings.json"));
        let raw = std::fs::read_to_string(&path)?;
        let s: PortableSettings = serde_json::from_str(&raw)?;
        self.set_mode(s.interaction_mode)?;
        self.set_profession_id(&s.profession_id)?;
        self.set_reasoning_effort(s.reasoning_effort)?;
        self.set_default_compute_spec(&s.default_compute_spec)?;
        self.store.save_guardrails(&s.guardrails)?;
        let _ = self.store.set_meta("ui_dark_mode", if s.ui_dark_mode { "1" } else { "0" });
        let _ = self.store.set_meta("ui_split_ratio", &format!("{:.3}", s.ui_split_ratio.clamp(0.32, 0.72)));
        let _ = self.store.set_meta("ui_sidebar_open", if s.ui_sidebar_open { "1" } else { "0" });
        let _ = self.store.set_meta("ui_split_diff_open", if s.ui_split_diff_open { "1" } else { "0" });
        let _ = self.store.set_meta("ui_inspector_open", if s.ui_inspector_open { "1" } else { "0" });
        Ok(s)
    }

    pub fn add_ledger_rule(&self, kind: &str, content: &str) -> Result<LedgerEntry> {
        let model_label = self
            .store
            .get_default_provider()
            .map(|p| format!("{}/{}", p.name, p.default_model));
        let entry = LedgerEntry {
            id: format!("led_{}", &Uuid::new_v4().to_string()[..8]),
            kind: kind.to_string(),
            content: content.trim().to_string(),
            status: "active".into(),
            hit_count: 0,
            last_hit_at: None,
            created_model: model_label,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_ledger(&entry)?;
        Ok(entry)
    }

    pub fn resolve_ledger_rule(&self, id: &str) -> Result<()> {
        for mut e in self.store.list_ledger(true) {
            if e.id == id {
                e.status = "resolved".into();
                self.store.save_ledger(&e)?;
                break;
            }
        }
        Ok(())
    }

    pub fn add_dead_end(&self, problem: &str, approach: &str, reason: &str) -> Result<DeadEndEntry> {
        let entry = DeadEndEntry {
            id: format!("de_{}", &Uuid::new_v4().to_string()[..8]),
            cwd: self.workspace_dir().to_string_lossy().to_string(),
            problem: problem.trim().to_string(),
            attempted_approach: approach.trim().to_string(),
            reason: reason.trim().to_string(),
            hit_count: 0,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_dead_end(&entry)?;
        Ok(entry)
    }

    pub fn default_compute_spec(&self) -> ComputeSpec {
        self.store
            .get_meta("default_compute_spec")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn set_default_compute_spec(&self, spec: &ComputeSpec) -> Result<()> {
        self.store
            .set_meta("default_compute_spec", &serde_json::to_string(spec)?)
    }

    pub fn get_decoupled_telemetry(&self) -> DecoupledTelemetry {
        self.store.compute_decoupled_telemetry()
    }

    /// F3/F4: First-class Pure Rust L0 FS-Direct file reader (0 shell / 0 VM wake + path traversal guard).
    pub fn read_workspace_file_fs_direct(&self, rel_path: &str, max_chars: usize) -> Result<String, String> {
        let cwd = self.workspace_dir();
        let clean = rel_path.trim().trim_matches('"').trim_start_matches("./").trim_start_matches(".\\");
        if clean.is_empty() || clean.contains("..") {
            return Err("非法路径：禁止目录穿越 (..)".into());
        }
        let target = cwd.join(clean);
        let canon_root = std::fs::canonicalize(&cwd).map_err(|e| format!("工作区不可访问: {}", e))?;
        let canon_target = std::fs::canonicalize(&target).map_err(|e| format!("文件不存在: {}", e))?;
        if !canon_target.starts_with(&canon_root) {
            return Err("安全拦截：禁止读取工作区之外的文件".into());
        }
        let txt = std::fs::read_to_string(&canon_target).map_err(|e| format!("读取失败: {}", e))?;
        self.store.record_telemetry("fs_direct", "L0 FS", 0, 0);
        Ok(txt.chars().take(max_chars).collect())
    }

    /// Expands `@path/to/file` mentions in a prompt using L0 FS-Direct zero-shell reads.
    pub fn expand_at_mentions_fs_direct(&self, text: &str) -> (String, Vec<String>) {
        let mut attached = Vec::new();
        let mut blocks = Vec::new();
        for tok in text.split_whitespace() {
            if let Some(raw) = tok.strip_prefix('@') {
                let candidate = raw.trim_end_matches(|c: char| matches!(c, ',' | '.' | ';' | ':' | ')' | ']' | '，' | '。'));
                if candidate.is_empty() || attached.contains(&candidate.to_string()) || attached.len() >= 4 {
                    continue;
                }
                if let Ok(body) = self.read_workspace_file_fs_direct(candidate, 4000) {
                    attached.push(candidate.to_string());
                    blocks.push(format!("### @{} (FS-Direct)\n```\n{}\n```", candidate, body));
                }
            }
        }
        if blocks.is_empty() {
            (text.to_string(), attached)
        } else {
            (format!("{}\n\n---\n[FS-Direct 引用文件上下文]\n{}", text, blocks.join("\n\n")), attached)
        }
    }

    /// Fast bounded workspace file list (for Orca `@` autocomplete popup).
    pub fn list_workspace_files_flat(&self, max_files: usize) -> Vec<String> {
        let cwd = self.workspace_dir();
        let mut out = Vec::new();
        fn walk(root: &Path, dir: &Path, depth: usize, max_files: usize, out: &mut Vec<String>) {
            if depth > 4 || out.len() >= max_files {
                return;
            }
            let ignored = [".git", "target", "node_modules", "dist", ".focusdeck-worktrees"];
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                if out.len() >= max_files {
                    break;
                }
                let name = e.file_name().to_string_lossy().to_string();
                if ignored.contains(&name.as_str()) {
                    continue;
                }
                let p = e.path();
                if p.is_dir() {
                    walk(root, &p, depth + 1, max_files, out);
                } else if let Ok(rel) = p.strip_prefix(root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        walk(&cwd, &cwd, 0, max_files, &mut out);
        out
    }

    pub fn run_terminal(&self, command: &str) -> (i32, String) {
        self.run_terminal_with_spec(command, &self.default_compute_spec())
    }

    /// F3 & F4: Executes shell command according to explicit ComputeSpec and measures Attach + Handoff latency.
    pub fn run_terminal_with_spec(&self, command: &str, spec: &ComputeSpec) -> (i32, String) {
        if spec.profile == ComputeProfile::FsDirect {
            let msg = "[L0 FS-Direct 模式] 当前显式声明为仅 Workspace 状态读写（零 Shell / 零 VM 唤醒）；如需执行命令请切至 L1/L2/L3 算力档位。".to_string();
            self.store.record_telemetry("fs_direct", "fs_direct", 0, 0);
            if let Ok(mut hist) = self.terminal_history.lock() {
                hist.insert(0, (command.to_string(), msg.clone(), 0));
                hist.truncate(25);
            }
            return (0, msg);
        }

        let t0 = Instant::now();
        let g = self.store.get_guardrails();
        let effective_cmd = if spec.profile == ComputeProfile::RemoteSshGpu {
            if let Some(ref host) = spec.remote_target {
                let h = host.trim();
                if !h.is_empty() {
                    format!("ssh {} \"{}\"", h, command.replace('"', "\\\""))
                } else {
                    command.to_string()
                }
            } else {
                command.to_string()
            }
        } else {
            command.to_string()
        };
        let attach_ms = t0.elapsed().as_millis() as u64;
        let out = execute_sandboxed_shell(&self.workspace_dir(), &effective_cmd, g.enforce_high_stakes);
        let t_handoff = Instant::now();
        let code = if out.ok { 0 } else { 1 };
        if let Ok(mut hist) = self.terminal_history.lock() {
            hist.insert(0, (effective_cmd, out.raw_output_for_human.clone(), code));
            hist.truncate(25);
        }
        let handoff_ms = t_handoff.elapsed().as_millis().max(1) as u64;
        self.store.record_telemetry(
            "compute_exec",
            spec.profile.short_tag(),
            attach_ms.max(1),
            handoff_ms,
        );
        (code, out.raw_output_for_human)
    }

    /// Orca-inspired feature: Leave a review note on an exact changed Diff line and send straight to the agent!
    pub async fn send_diff_line_annotation(
        self: &Arc<Self>,
        file_path: &str,
        line_text: &str,
        note: &str,
    ) -> Result<ChatMessage> {
        let prompt = format!(
            "[Diff 行级批注精修]\n目标文件: `{}`\n对应改动行: `{}`\n人工审阅意见: {}\n请仅针对此批注做最小精确修正，不要修改其他无关代码或既有测试。",
            file_path,
            line_text.trim(),
            note.trim()
        );
        self.send_chat(&prompt, None, None).await
    }

    /// Permanent continuous Coordinator / Direct Chat entrypoint.
    pub async fn send_chat(
        self: &Arc<Self>,
        content: &str,
        external_cli: Option<&str>,
        command_id: Option<&str>,
    ) -> Result<ChatMessage> {
        if let Some(cid) = command_id {
            if !self.store.claim_command(cid, "chat") {
                let latest = self.store.list_messages(COORDINATOR_SESSION_ID, false, 1);
                if let Some(m) = latest.into_iter().last() {
                    return Ok(m);
                }
            }
        }

        let mode = self.mode();
        let cwd = self.workspace_dir();
        let turn = self.store.next_turn(COORDINATOR_SESSION_ID);
        let user_msg = ChatMessage {
            id: format!("msg_{}", &Uuid::new_v4().to_string()[..8]),
            session_id: COORDINATOR_SESSION_ID.into(),
            turn,
            role: "user".into(),
            content: content.trim().to_string(),
            mode,
            tool_calls: vec![],
            dispatched_task_ids: vec![],
            model_label: None,
            compacted: false,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.append_message(&user_msg)?;

        // Automatic SQLite FTS5 verbatim recall before LLM call!
        let recall_hits = self
            .store
            .search_recall(content, Some(COORDINATOR_SESSION_ID), 2)
            .into_iter()
            .filter(|h| h.message_id != user_msg.id)
            .take(3)
            .collect::<Vec<_>>();

        self.coordinator_busy.store(true, Ordering::SeqCst);
        if let Ok(mut sp) = self.streaming_preview.lock() {
            sp.clear();
        }

        // L0 FS-Direct: expand any `@path/to/file` mentions with zero shell wake
        let (enriched_prompt, _attached_files) = self.expand_at_mentions_fs_direct(content);

        let result_msg = if let Some(cli_id) = external_cli.filter(|s| !s.is_empty()) {
            let res = run_external_cli(cli_id, &cwd, &enriched_prompt);
            ChatMessage {
                id: format!("msg_{}", &Uuid::new_v4().to_string()[..8]),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: self.store.next_turn(COORDINATOR_SESSION_ID),
                role: "assistant".into(),
                content: match res {
                    Ok(txt) => txt,
                    Err(e) => format!("[外部 CLI 错误] {}", e),
                },
                mode,
                tool_calls: vec![],
                dispatched_task_ids: vec![],
                model_label: Some(format!("CLI: {}", cli_id)),
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            }
        } else if let Some(provider) = self.store.get_default_provider() {
            let g = self.store.get_guardrails();
            let prof = get_profession(&self.profession_id());
            let ledger = self.store.list_ledger(true);
            for rule in &ledger {
                self.store.bump_ledger_hit(&rule.id);
            }
            let dead_ends = self.store.list_dead_ends();
            let sys_prompt = build_coordinator_system_prompt(mode, &cwd, prof.name, prof.hard_constraints, &ledger, &dead_ends, &recall_hits);

            let mut history: Vec<(String, String)> = self
                .store
                .list_messages(COORDINATOR_SESSION_ID, true, 24)
                .into_iter()
                .filter(|m| m.id != "msg_welcome_0")
                .map(|m| (m.role, m.content))
                .collect();
            if let Some(last) = history.last_mut() {
                if last.0 == "user" && enriched_prompt.len() > content.len() {
                    last.1 = enriched_prompt.clone();
                }
            }

            let model_name = provider.default_model.clone();
            let effort = self.reasoning_effort();
            let label = match effort.as_api_str() {
                Some(e) => format!("{}/{} ({})", provider.name, model_name, e),
                None => format!("{}/{}", provider.name, model_name),
            };
            let req = ByokRequest {
                provider,
                model: model_name,
                reasoning_effort: effort.as_api_str().map(String::from),
                cwd: cwd.clone(),
                system_prompt: sys_prompt,
                history,
                read_only: false,
                allow_shell: true,
                allow_dispatch: mode == InteractionMode::Steward,
                enforce_guardrails: g.enforce_high_stakes,
                protect_existing_tests: g.protect_existing_tests,
                max_steps: if mode == InteractionMode::Direct { 14 } else { 10 },
                token_cap_tau: g.task_token_hard_cap_tau,
            };

            let orch_ref = Arc::clone(self);
            let res = run_byok_agent(
                req,
                |delta| {
                    if let Ok(mut sp) = orch_ref.streaming_preview.lock() {
                        sp.push_str(delta);
                    }
                },
                |beat| {
                    if let Ok(mut hb) = orch_ref.live_heartbeat.lock() {
                        *hb = beat.to_string();
                    }
                },
            )
            .await;

            self.aci_chars_saved.fetch_add(res.aci_chars_saved, Ordering::Relaxed);

            // F4: Record FS-Direct vs Compute-Exec decoupled telemetry for every tool call
            for tc in &res.tool_calls {
                if matches!(
                    tc.name.as_str(),
                    "read_file" | "write_file" | "edit_file" | "glob_files" | "grep_files"
                ) {
                    self.store.record_telemetry("fs_direct", "L0 FS", 0, 0);
                } else if tc.name == "run_shell" {
                    let attach = (tc.duration_ms / 4).clamp(1, 50);
                    let handoff = (tc.duration_ms / 10).clamp(1, 20);
                    self.store.record_telemetry("compute_exec", "L1 Local", attach, handoff);
                }
            }

            // Spawn any background tasks requested by Steward tool calls
            let mut dispatched_ids = Vec::new();
            for d in res.dispatches {
                if let Ok(t) = self.dispatch_task(
                    &d.title,
                    &d.prompt,
                    &d.acceptance_criteria,
                    d.expected_files,
                    vec![],
                    false,
                    None,
                    None,
                ) {
                    dispatched_ids.push(t.id);
                }
            }

            // Capture Hidden Git Ref Checkpoint in Direct mode after file edits
            if mode == InteractionMode::Direct && res.ok {
                if let Some(ckpt) = create_hidden_checkpoint(&cwd, COORDINATOR_SESSION_ID, turn, content) {
                    let _ = self.store.add_checkpoint(&ckpt);
                }
            }

            // Auto 0.6E soft compaction when active thread grows past 32 messages
            if self.store.list_messages(COORDINATOR_SESSION_ID, true, 100).len() >= 32 {
                self.store.soft_compact(COORDINATOR_SESSION_ID, 12);
            }

            ChatMessage {
                id: format!("msg_{}", &Uuid::new_v4().to_string()[..8]),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: self.store.next_turn(COORDINATOR_SESSION_ID),
                role: "assistant".into(),
                content: if res.ok {
                    res.content
                } else {
                    format!("{}\n\n[提示] {}", res.content, res.error.unwrap_or_default())
                },
                mode,
                tool_calls: res.tool_calls,
                dispatched_task_ids: dispatched_ids,
                model_label: Some(label),
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            }
        } else {
            ChatMessage {
                id: format!("msg_{}", &Uuid::new_v4().to_string()[..8]),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: self.store.next_turn(COORDINATOR_SESSION_ID),
                role: "assistant".into(),
                content: "尚未配置 BYOK 模型 API Key。请点击左侧「模型 & CLI」选择 DeepSeek / MiniMax / 智谱 GLM / OpenAI / Ollama 填入 Key 即可立刻开工！".into(),
                mode,
                tool_calls: vec![],
                dispatched_task_ids: vec![],
                model_label: Some("FocusDeck System".into()),
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            }
        };

        self.store.append_message(&result_msg)?;
        self.coordinator_busy.store(false, Ordering::SeqCst);
        if let Ok(mut sp) = self.streaming_preview.lock() {
            sp.clear();
        }
        if let Ok(mut hb) = self.live_heartbeat.lock() {
            hb.clear();
        }
        Ok(result_msg)
    }

    /// Dispatches a background isolated Worker task (with explicit ComputeSpec, Worktree isolation & 7 Goldmines).
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_task(
        self: &Arc<Self>,
        title: &str,
        prompt: &str,
        acceptance_criteria: &str,
        expected_files: Vec<String>,
        check_commands: Vec<String>,
        force_flagship: bool,
        external_cli: Option<String>,
        command_id: Option<&str>,
    ) -> Result<Task> {
        let spec = self.default_compute_spec();
        self.dispatch_task_with_compute(
            title,
            prompt,
            acceptance_criteria,
            expected_files,
            check_commands,
            force_flagship,
            external_cli,
            spec,
            command_id,
        )
    }

    /// F3: Dispatch Worker with explicitly declared ComputeSpec (L0 FS-Direct / L1 Local / L2 Worktree / L3 SSH·GPU).
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_task_with_compute(
        self: &Arc<Self>,
        title: &str,
        prompt: &str,
        acceptance_criteria: &str,
        expected_files: Vec<String>,
        check_commands: Vec<String>,
        force_flagship: bool,
        external_cli: Option<String>,
        compute_spec: ComputeSpec,
        command_id: Option<&str>,
    ) -> Result<Task> {
        if let Some(cid) = command_id {
            if !self.store.claim_command(cid, "dispatch") {
                if let Some(existing) = self.store.list_tasks().into_iter().next() {
                    return Ok(existing);
                }
            }
        }

        let cwd = self.workspace_dir();
        let g = self.store.get_guardrails();
        let now = Utc::now().to_rfc3339();
        let id = format!("task_{}", &Uuid::new_v4().to_string()[..8]);

        // Pre-dispatch High-Stakes Redline Guard
        if g.enforce_high_stakes {
            if let Some(reason) = detect_high_stakes(prompt) {
                let diag = diagnose_failure_layer(&FailureContext {
                    tampered_tests: &[],
                    out_of_contract_files: &[],
                    defect_history: &[],
                    max_tool_raw_chars: 0,
                    budget_fuse_tripped: false,
                    high_stakes_blocked: true,
                    error_message: &reason,
                    overlapping_workspace: false,
                });
                let task = Task {
                    id: id.clone(),
                    session_id: format!("sess_{}", id),
                    title: title.trim().to_string(),
                    cwd: cwd.to_string_lossy().to_string(),
                    prompt: prompt.to_string(),
                    acceptance_criteria: acceptance_criteria.to_string(),
                    expected_files,
                    check_commands,
                    status: TaskStatus::NeedsReview,
                    rework_count: 0,
                    escalated: false,
                    defect_history: vec![],
                    token_ledger: TokenLedger::default(),
                    token_cap_tau: g.task_token_hard_cap_tau,
                    routed_model: "高危红线拦截".into(),
                    compute_spec: compute_spec.clone(),
                    worktree: None,
                    last_summary: format!("高危红线拦截：{}", reason),
                    last_diagnosis: Some(diag.clone()),
                    live_heartbeat: None,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                self.store.save_task(&task)?;
                self.emit_l2_card(
                    "decision",
                    Some(task.id.clone()),
                    &format!("高危红线拦截：{}", task.title),
                    &format!("派单前命中红线：{}\n→ 确认安全后点击「拍板放行」或「忽略中止」", reason),
                    Some(diag),
                    None,
                    false,
                    true,
                )?;
                return Ok(task);
            }
        }

        // F3 & F4: Attach Git Worktree on explicit L2 profile or overlapping tasks (#16 defense!), measuring attach latency
        let overlapping = self
            .store
            .list_tasks()
            .iter()
            .any(|t| t.status.is_active() && Path::new(&t.cwd) == cwd);
        let t_attach = Instant::now();
        let want_wt = compute_spec.profile == ComputeProfile::IsolatedWorktree
            || (g.auto_worktree_on_overlap && overlapping);
        let worktree = if want_wt && compute_spec.profile != ComputeProfile::FsDirect {
            create_isolated_worktree(&cwd, &id)
        } else {
            None
        };
        if worktree.is_some() {
            let attach_ms = t_attach.elapsed().as_millis().max(1) as u64;
            self.store
                .record_telemetry("compute_exec", compute_spec.profile.short_tag(), attach_ms, 2);
        } else if compute_spec.profile == ComputeProfile::FsDirect {
            self.store.record_telemetry("fs_direct", "L0 FS", 0, 0);
        }
        let task_cwd = worktree
            .as_ref()
            .map(|w| w.worktree_path.clone())
            .unwrap_or_else(|| cwd.to_string_lossy().to_string());

        let routed_model = if let Some(ref cli) = external_cli {
            format!("CLI:{}", cli)
        } else if let Some(p) = self.store.get_default_provider() {
            let m = if force_flagship || p.fast_model.is_empty() {
                &p.default_model
            } else {
                &p.fast_model
            };
            format!("{}/{}", p.name, m)
        } else {
            "未配置模型".into()
        };

        let merged_checks = if check_commands.is_empty() {
            g.default_check_commands.clone()
        } else {
            check_commands
        };

        let task = Task {
            id: id.clone(),
            session_id: format!("sess_{}", id),
            title: title.trim().to_string(),
            cwd: task_cwd,
            prompt: prompt.to_string(),
            acceptance_criteria: acceptance_criteria.to_string(),
            expected_files,
            check_commands: merged_checks,
            status: TaskStatus::Queued,
            rework_count: 0,
            escalated: force_flagship,
            defect_history: vec![],
            token_ledger: TokenLedger::default(),
            token_cap_tau: g.task_token_hard_cap_tau,
            routed_model,
            compute_spec,
            worktree,
            last_summary: "已进入后台隔离执行池...".into(),
            last_diagnosis: None,
            live_heartbeat: Some("排队等待启动".into()),
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.save_task(&task)?;

        // Spawn onto tokio async pool (non-blocking UI!)
        let orch = Arc::clone(self);
        let tid = task.id.clone();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                orch.run_worker_lifecycle(&tid, external_cli, None).await;
            });
        }

        Ok(task)
    }

    pub async fn run_worker_lifecycle(
        self: &Arc<Self>,
        task_id: &str,
        external_cli: Option<String>,
        rework_feedback: Option<String>,
    ) {
        let Some(mut task) = self.store.get_task(task_id) else { return };
        let g = self.store.get_guardrails();
        let started = Instant::now();

        task.status = if rework_feedback.is_some() {
            TaskStatus::Reworking
        } else {
            TaskStatus::Running
        };
        task.live_heartbeat = Some("后台 Worker 执行中...".into());
        task.updated_at = Utc::now().to_rfc3339();
        let _ = self.store.save_task(&task);

        let cwd = PathBuf::from(&task.cwd);
        let dead_ends = self.store.list_dead_ends();
        let de_block = if dead_ends.is_empty() {
            String::new()
        } else {
            let lines: Vec<String> = dead_ends
                .iter()
                .take(4)
                .map(|d| format!("- 避开「{}」（场景：{}，原因：{}）", d.attempted_approach, d.problem, d.reason))
                .collect();
            format!("\n\n【Dead-End 负样本墓碑（禁止重复踩坑）】\n{}", lines.join("\n"))
        };

        let full_prompt = match &rework_feedback {
            Some(fb) => format!("{}\n\n[上轮校验失败精确反馈]\n{}{}", task.prompt, fb, de_block),
            None => format!("{}{}", task.prompt, de_block),
        };

        let mut max_raw_chars = 0usize;
        let mut budget_tripped = false;
        let mut blocked_hs: Option<String> = None;
        let mut run_text = String::new();
        let mut run_err: Option<String> = None;

        // Goldmine #6: Fix stage boundary (never sees raw untrusted external inbox)
        let fix_boundary = stage_permission_boundary(PipelineStage::Fix);

        if let Some(ref cli) = external_cli {
            match run_external_cli(cli, &cwd, &full_prompt) {
                Ok(out) => run_text = out,
                Err(e) => run_err = Some(e),
            }
        } else if let Some(provider) = self.store.get_default_provider() {
            let model = if task.escalated || provider.fast_model.is_empty() {
                provider.default_model.clone()
            } else {
                provider.fast_model.clone()
            };
            let prof = get_profession(&self.profession_id());
            let effort = self.reasoning_effort();
            let req = ByokRequest {
                provider,
                model,
                reasoning_effort: effort.as_api_str().map(String::from),
                cwd: cwd.clone(),
                system_prompt: format!(
                    "你是 FocusDeck Studio 后台隔离执行器（职业规范：{}）。直接修改代码并运行验证，严禁修改 Git HEAD 中已有的旧测试文件。",
                    prof.name
                ),
                history: vec![("user".into(), full_prompt)],
                read_only: fix_boundary.read_only,
                allow_shell: fix_boundary.allow_shell,
                allow_dispatch: false,
                enforce_guardrails: g.enforce_high_stakes,
                protect_existing_tests: g.protect_existing_tests,
                max_steps: 12,
                token_cap_tau: task.token_cap_tau,
            };
            let res = run_byok_agent(req, |_| {}, |_| {}).await;
            task.token_ledger.uncached_input += res.usage.uncached_input;
            task.token_ledger.cache_read += res.usage.cache_read;
            task.token_ledger.output += res.usage.output;
            task.token_ledger.weighted_tau += res.usage.weighted_tau;
            task.token_ledger.requests += res.usage.requests;
            max_raw_chars = res.max_raw_tool_chars;
            budget_tripped = res.budget_fuse_tripped;
            blocked_hs = res.blocked_high_stakes;
            run_text = res.content;
            run_err = res.error;
            self.aci_chars_saved.fetch_add(res.aci_chars_saved, Ordering::Relaxed);

            // F4: Record FS-Direct vs Compute-Exec decoupled telemetry for every tool call
            for tc in &res.tool_calls {
                if matches!(
                    tc.name.as_str(),
                    "read_file" | "write_file" | "edit_file" | "glob_files" | "grep_files"
                ) {
                    self.store.record_telemetry("fs_direct", "L0 FS", 0, 0);
                } else if tc.name == "run_shell" {
                    let attach = (tc.duration_ms / 4).clamp(1, 50);
                    let handoff = (tc.duration_ms / 10).clamp(1, 20);
                    self.store.record_telemetry("compute_exec", "L1 Local", attach, handoff);
                }
            }
        } else {
            run_err = Some("未配置可用的 BYOK 模型提供商，请先在「模型 & CLI」填入 API Key。".into());
        }

        // Capture Hidden Git Ref Checkpoint after turn
        let ckpt = create_hidden_checkpoint(&cwd, &task.id, task.rework_count + 1, &task.title);
        if let Some(ref c) = ckpt {
            let _ = self.store.add_checkpoint(c);
        }

        // Step 1: Deterministic Verify (Goldmine #1 Dual-Side Contract & Existing-Test Lock + Goldmine #2 Parallel ALL Checks)
        task.status = TaskStatus::Prechecking;
        task.live_heartbeat = Some("Step 1/2: 契约越界 + 防作弊测试锁 + 并行 ALL 机检".into());
        let _ = self.store.save_task(&task);

        let diff_audit = audit_git_diff_against_contract(
            &cwd,
            &task.expected_files,
            g.protect_existing_tests,
            g.enforce_contract_files,
        );

        let mut defects: Vec<String> = Vec::new();
        for t in &diff_audit.tampered_existing_tests {
            defects.push(format!("[Loop #10] 检测到篡改既有测试文件: {}", t));
        }
        for o in &diff_audit.out_of_contract_files {
            defects.push(format!("[Harness #01] 修改了契约外文件: {}", o));
        }
        for p in &diff_audit.placeholder_hits {
            defects.push(format!("发现未实现占位符: {}", p));
        }
        if let Some(ref err) = run_err {
            defects.push(err.clone());
        }

        // Run all configured verification commands in parallel (Join = ALL, cures #09 Oscillation!)
        if !task.check_commands.is_empty() && blocked_hs.is_none() && !budget_tripped {
            let mut handles = Vec::new();
            for cmd in task.check_commands.clone() {
                let c_cwd = cwd.clone();
                let enf = g.enforce_high_stakes;
                handles.push(tokio::task::spawn_blocking(move || {
                    (cmd.clone(), execute_sandboxed_shell(&c_cwd, &cmd, enf))
                }));
            }
            for h in handles {
                if let Ok((cmd, out)) = h.await {
                    max_raw_chars = max_raw_chars.max(out.raw_chars);
                    if !out.ok {
                        defects.push(format!(
                            "校验命令 `{}` 失败:\n{}",
                            cmd,
                            out.output_for_model.chars().take(360).collect::<String>()
                        ));
                    }
                }
            }
        }

        let defect_count = defects.len() as u32;
        task.defect_history.push(defect_count);

        let exit = if blocked_hs.is_some() {
            Some(HonestExitKind::HighStakesBlocked)
        } else {
            evaluate_honest_exit(
                defect_count,
                &task.defect_history,
                task.rework_count,
                g.max_auto_reworks,
                task.token_ledger.weighted_tau,
                task.token_cap_tau,
            )
        };

        let passed = exit == Some(HonestExitKind::Success);
        let diagnosis = if passed {
            None
        } else {
            Some(diagnose_failure_layer(&FailureContext {
                tampered_tests: &diff_audit.tampered_existing_tests,
                out_of_contract_files: &diff_audit.out_of_contract_files,
                defect_history: &task.defect_history,
                max_tool_raw_chars: max_raw_chars,
                budget_fuse_tripped: budget_tripped,
                high_stakes_blocked: blocked_hs.is_some(),
                error_message: &defects.join(" | "),
                overlapping_workspace: false,
            }))
        };

        // Record 5-minute readable Execution Trace (Goldmine #4 & #5 fuel!)
        let _ = self.store.add_trace(&TaskTrace {
            id: format!("tr_{}", &Uuid::new_v4().to_string()[..8]),
            task_id: task.id.clone(),
            step: "verify".into(),
            attempt: task.rework_count + 1,
            passed,
            fail_code: diagnosis.as_ref().map(|d| d.code),
            layer: diagnosis.as_ref().map(|d| d.layer),
            detail: if passed {
                format!("通过全部校验，变动 {} 文件", diff_audit.changed_files.len())
            } else {
                defects.first().cloned().unwrap_or_else(|| "校验未通过".into())
            },
            weighted_tau: task.token_ledger.weighted_tau,
            duration_ms: started.elapsed().as_millis() as u64,
            created_at: Utc::now().to_rfc3339(),
        });

        // If no honest exit yet => L0 Silent Auto-Rework (with Auto-Escalation after 1st rework!)
        if exit.is_none() {
            task.rework_count += 1;
            task.escalated = true;
            task.status = TaskStatus::Reworking;
            task.last_diagnosis = diagnosis;
            task.last_summary = format!("L0 自动升模返工 #{}：{}", task.rework_count, defects.first().cloned().unwrap_or_default());
            task.updated_at = Utc::now().to_rfc3339();
            let _ = self.store.save_task(&task);
            let next_fb = defects.join("\n");
            Box::pin(self.run_worker_lifecycle(task_id, external_cli, Some(next_fb))).await;
            return;
        }

        // Auto-record Dead-End tombstone on STALL so future runs never repeat the dead route!
        if exit == Some(HonestExitKind::Stall) {
            let _ = self.add_dead_end(
                &task.title,
                &format!("连续 {} 轮修复未收敛 ({:?})", task.defect_history.len(), task.defect_history),
                &defects.first().cloned().unwrap_or_default(),
            );
        }

        task.status = match exit {
            Some(HonestExitKind::Stall) => TaskStatus::Stalled,
            Some(HonestExitKind::Error) => TaskStatus::Failed,
            _ => TaskStatus::NeedsReview,
        };
        task.live_heartbeat = None;
        task.last_diagnosis = diagnosis.clone();

        let headline = match exit {
            Some(HonestExitKind::Success) => format!("验收通过：{}", task.title),
            Some(HonestExitKind::Stall) => format!("收敛停滞止损 (STALL)：{}", task.title),
            Some(HonestExitKind::Budget) => format!("预算熔断 (BUDGET)：{}", task.title),
            Some(HonestExitKind::HighStakesBlocked) => format!("高危红线拦截：{}", task.title),
            _ => format!("需人工拍板：{}", task.title),
        };
        let mut summary = format!("{}\n", headline);
        if !diff_audit.changed_files.is_empty() {
            summary.push_str(&format!("· 改动 {} 个文件: {}\n", diff_audit.changed_files.len(), diff_audit.changed_files.iter().take(4).cloned().collect::<Vec<_>>().join(", ")));
        }
        if let Some(ref d) = diagnosis {
            summary.push_str(&format!("· [三层诊断] {} · {}\n· [根治建议] {}\n", d.layer.label(), d.title, d.one_click_cure));
        }
        if !run_text.trim().is_empty() {
            summary.push_str(&format!("· 汇报: {}\n", run_text.trim().chars().take(140).collect::<String>()));
        }
        let capped: String = summary.chars().take(DEFAULT_L2_MAX_CHARS).collect();
        task.last_summary = capped.clone();
        task.updated_at = Utc::now().to_rfc3339();
        let _ = self.store.save_task(&task);

        let _ = self.emit_l2_card(
            if passed { "delivery" } else { "decision" },
            Some(task.id.clone()),
            &headline,
            &capped,
            diagnosis,
            ckpt.map(|c| c.id),
            budget_tripped,
            blocked_hs.is_some(),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_l2_card(
        &self,
        kind: &str,
        task_id: Option<String>,
        title: &str,
        summary: &str,
        diagnosis: Option<FailureDiagnosis>,
        checkpoint_id: Option<String>,
        budget_fuse_tripped: bool,
        high_stakes_blocked: bool,
    ) -> Result<OutboxItem> {
        let now = Utc::now().to_rfc3339();
        let cwd = self.workspace_dir();
        let base_tree_sha = compute_workspace_tree_sha(&cwd);
        // F2: Ensure a W@v1 Hidden Checkpoint is bound whenever a task pauses for L2 approval
        let final_ckpt_id = if checkpoint_id.is_some() {
            checkpoint_id
        } else if let Some(ckpt) = create_hidden_checkpoint(
            &cwd,
            task_id.as_deref().unwrap_or("l2"),
            0,
            &format!("W@v1 pause: {}", title),
        ) {
            let cid = ckpt.id.clone();
            let _ = self.store.add_checkpoint(&ckpt);
            Some(cid)
        } else {
            None
        };

        let item = OutboxItem {
            id: format!("out-{}", &Uuid::new_v4().to_string()[..8]),
            level: OutboxLevel::L2,
            kind: kind.to_string(),
            task_id,
            title: title.to_string(),
            summary: summary.chars().take(DEFAULT_L2_MAX_CHARS).collect(),
            diagnosis,
            checkpoint_id: final_ckpt_id,
            base_tree_sha,
            budget_fuse_tripped,
            high_stakes_blocked,
            status: "unread".into(),
            action_note: None,
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.save_outbox(&item)?;

        let g = self.store.get_guardrails();
        if g.desktop_popup_enabled {
            let _ = send_desktop_popup(&item.title, &item.summary);
        }
        // Push to enabled external channels asynchronously if runtime exists
        let channels = self.store.list_notify_channels();
        if !channels.is_empty() {
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                let t = item.title.clone();
                let b = item.summary.clone();
                handle.spawn(async move {
                    for ch in channels.into_iter().filter(|c| c.enabled) {
                        let _ = send_channel_message(&ch, &t, &b).await;
                    }
                });
            }
        }
        Ok(item)
    }

    pub fn act_outbox(
        self: &Arc<Self>,
        outbox_id: &str,
        decision: &str, // approve | rework | dismiss
        note: &str,
    ) -> Result<String> {
        let Some(mut item) = self.store.get_outbox(outbox_id) else {
            return Ok("未找到该拍板卡片".into());
        };
        item.status = if decision == "dismiss" { "dismissed" } else { "acted" }.into();
        item.action_note = Some(note.to_string());
        item.updated_at = Utc::now().to_rfc3339();
        self.store.save_outbox(&item)?;

        if let Some(tid) = item.task_id.clone() {
            if let Some(mut task) = self.store.get_task(&tid) {
                match decision {
                    "approve" => {
                        let mut extra = String::new();
                        if let Some(ref mut wt) = task.worktree {
                            if !wt.merged {
                                match merge_and_cleanup_worktree(wt, &format!("focusdeck: {}", task.title)) {
                                    Ok(m) => {
                                        wt.merged = true;
                                        extra = format!("；{}", m);
                                    }
                                    Err(e) => extra = format!("；Worktree 合并提示: {}", e),
                                }
                            }
                        }
                        task.status = TaskStatus::Done;
                        task.updated_at = Utc::now().to_rfc3339();
                        self.store.save_task(&task)?;
                        return Ok(format!("已拍板放行「{}」{}", task.title, extra));
                    }
                    "rework" => {
                        task.rework_count += 1;
                        task.escalated = true;
                        task.status = TaskStatus::Reworking;
                        self.store.save_task(&task)?;
                        let orch = Arc::clone(self);
                        let fb = if note.trim().is_empty() {
                            "用户打回升模返工，请重新核查全部验收标准。".to_string()
                        } else {
                            note.trim().to_string()
                        };
                        if let Ok(handle) = tokio::runtime::Handle::try_current() {
                            handle.spawn(async move {
                                orch.run_worker_lifecycle(&tid, None, Some(fb)).await;
                            });
                        }
                        return Ok(format!("已打回并升模返工「{}」", task.title));
                    }
                    _ => {
                        task.status = TaskStatus::Stopped;
                        self.store.save_task(&task)?;
                        return Ok(format!("已忽略并止损「{}」", task.title));
                    }
                }
            }
        }
        Ok("已处理".into())
    }

    pub fn grant_budget(self: &Arc<Self>, task_id: &str, delta_tau: u64) -> Result<String> {
        let Some(mut task) = self.store.get_task(task_id) else {
            return Ok("未找到任务".into());
        };
        task.token_cap_tau = task.token_cap_tau.max(task.token_ledger.weighted_tau) + delta_tau;
        task.status = TaskStatus::Queued;
        self.store.save_task(&task)?;
        let orch = Arc::clone(self);
        let tid = task.id.clone();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                orch.run_worker_lifecycle(&tid, None, Some("用户已批准扩容预算，请从当前进度继续完成。".into()))
                    .await;
            });
        }
        Ok(format!("已为「{}」扩容 +{}K τ 并恢复执行", task.title, delta_tau / 1000))
    }

    pub fn rollback_checkpoint(&self, checkpoint_id: &str) -> Result<String, String> {
        let ckpts = self.store.list_checkpoints(None);
        let Some(ckpt) = ckpts.into_iter().find(|c| c.id == checkpoint_id) else {
            return Err("未找到指定隐式检查点".into());
        };
        restore_hidden_checkpoint(&ckpt)
    }

    // ---- F1: Atomic Turn + Workspace Filesystem Fork ----

    pub fn atomic_fork_at_turn(&self, turn: u32) -> Result<AtomicForkResult, String> {
        let cwd = self.workspace_dir();
        let fork_session_id = format!("fork-t{}-{}", turn, &Uuid::new_v4().to_string()[..6]);
        let (messages_copied, ledger_rules_copied) = self
            .store
            .fork_conversation_as_of(COORDINATOR_SESSION_ID, turn, &fork_session_id)
            .map_err(|e| format!("分叉对话状态失败: {}", e))?;

        // Find checkpoint matching this turn, or capture a clean current hidden snapshot
        let ckpts = self.store.list_checkpoints(None);
        let matched = ckpts
            .into_iter()
            .find(|c| c.turn == turn)
            .or_else(|| {
                create_hidden_checkpoint(&cwd, COORDINATOR_SESSION_ID, turn, &format!("Atomic Fork Turn #{}", turn))
                    .map(|c| {
                        let _ = self.store.add_checkpoint(&c);
                        c
                    })
            });

        let t0 = Instant::now();
        let (checkpoint_id, worktree) = if let Some(ckpt) = matched {
            let wt = fork_worktree_from_commit(&cwd, &ckpt.commit_hash, &format!("t{}", turn)).ok();
            if wt.is_some() {
                self.store.record_telemetry(
                    "compute_exec",
                    "L2 Fork",
                    t0.elapsed().as_millis().max(1) as u64,
                    2,
                );
            }
            (Some(ckpt.id), wt)
        } else {
            (None, None)
        };

        let summary = match &worktree {
            Some(wt) => format!(
                "已从 Turn #{} 原子分叉：复制 {} 条对话 + {} 条账本规则，并挂载隔离 Worktree 分支 {}",
                turn, messages_copied, ledger_rules_copied, wt.branch
            ),
            None => format!(
                "已从 Turn #{} 分叉对话与账本状态（{} 条消息 / {} 条规则）",
                turn, messages_copied, ledger_rules_copied
            ),
        };
        Ok(AtomicForkResult {
            fork_session_id,
            source_turn: turn,
            messages_copied,
            ledger_rules_copied,
            checkpoint_id,
            worktree,
            summary,
        })
    }

    // ---- F2: Pause Drift Detection & Dual-Semantic Continuation (FIG. 03) ----

    pub fn check_outbox_drift(&self, outbox_id: &str) -> Option<WorkspaceDriftReport> {
        let item = self.store.get_outbox(outbox_id)?;
        let base_sha = item.base_tree_sha?;
        let cwd = self.workspace_dir();
        let current_sha = compute_workspace_tree_sha(&cwd)?;
        let drifted = current_sha != base_sha;
        let (changed_files, diff_summary) = if drifted {
            if let Some(ref cid) = item.checkpoint_id {
                if let Some(ckpt) = self.store.list_checkpoints(None).into_iter().find(|c| &c.id == cid) {
                    compute_drift_diff_summary(&cwd, &ckpt.commit_hash)
                } else {
                    (vec![], "主干工作区在暂停期间发生了外部修改。".into())
                }
            } else {
                (vec![], "主干工作区在暂停期间发生了外部修改。".into())
            }
        } else {
            (vec![], String::new())
        };
        Some(WorkspaceDriftReport {
            drifted,
            base_tree_sha: base_sha,
            current_tree_sha: current_sha,
            changed_files,
            diff_summary,
        })
    }

    /// F2 (FIG. 03): Explicitly executes either `resume(W@v1)` on an isolated branch OR `attach(W@v2)` on latest main.
    pub fn continue_outbox_with_semantics(
        self: &Arc<Self>,
        outbox_id: &str,
        mode: ContinueMode,
        note: &str,
    ) -> Result<String> {
        let Some(mut item) = self.store.get_outbox(outbox_id) else {
            return Ok("未找到该拍板卡片".into());
        };
        let drift = self.check_outbox_drift(outbox_id);
        item.status = "acted".into();
        item.action_note = Some(format!("{:?}: {}", mode, note));
        item.updated_at = Utc::now().to_rfc3339();
        self.store.save_outbox(&item)?;

        let cwd = self.workspace_dir();
        match mode {
            ContinueMode::ResumeIsolatedV1 => {
                // Fork an isolated Worktree at W@v1 checkpoint so main W@v2 edits are NEVER overwritten!
                let ckpt = item
                    .checkpoint_id
                    .as_deref()
                    .and_then(|cid| self.store.list_checkpoints(None).into_iter().find(|c| c.id == cid));
                let wt_info = if let Some(c) = ckpt {
                    fork_worktree_from_commit(&cwd, &c.commit_hash, "resume-v1").ok()
                } else {
                    create_isolated_worktree(&cwd, &item.id)
                };

                if let Some(tid) = item.task_id.clone() {
                    if let Some(mut task) = self.store.get_task(&tid) {
                        if let Some(ref wt) = wt_info {
                            task.cwd = wt.worktree_path.clone();
                            task.worktree = Some(wt.clone());
                        }
                        task.rework_count += 1;
                        task.status = TaskStatus::Reworking;
                        task.updated_at = Utc::now().to_rfc3339();
                        self.store.save_task(&task)?;

                        let orch = Arc::clone(self);
                        let fb = format!(
                            "[resume(W@v1) 隔离分支续跑] 你正在 W@v1 隔离分支上续跑，主干 W@v2 的外部新修改已受物理保护不会被覆盖。用户指示：{}",
                            if note.trim().is_empty() { "继续完成原任务" } else { note.trim() }
                        );
                        if let Ok(handle) = tokio::runtime::Handle::try_current() {
                            handle.spawn(async move {
                                orch.run_worker_lifecycle(&tid, None, Some(fb)).await;
                            });
                        }
                    }
                }
                Ok(match wt_info {
                    Some(wt) => format!("已按 resume(W@v1) 语义在隔离分支 {} 续跑，主干 W@v2 新改动零覆盖！", wt.branch),
                    None => "已按 resume(W@v1) 语义恢复隔离续跑。".into(),
                })
            }
            ContinueMode::AttachLatestV2 => {
                let diff_note = drift
                    .as_ref()
                    .map(|d| format!("暂停期间主干外部变更 ({:?}):\n{}", d.changed_files, d.diff_summary))
                    .unwrap_or_else(|| "主干已更新至 W@v2".into());

                if let Some(tid) = item.task_id.clone() {
                    if let Some(mut task) = self.store.get_task(&tid) {
                        task.cwd = cwd.to_string_lossy().to_string();
                        task.rework_count += 1;
                        task.status = TaskStatus::Reworking;
                        task.updated_at = Utc::now().to_rfc3339();
                        self.store.save_task(&task)?;

                        let orch = Arc::clone(self);
                        let fb = format!(
                            "[attach(W@v2) 挂载最新主干重接]\n{}\n用户指示：{}",
                            diff_note,
                            if note.trim().is_empty() { "请基于最新 W@v2 主干文件继续推进，切勿依赖旧内存假设。" } else { note.trim() }
                        );
                        if let Ok(handle) = tokio::runtime::Handle::try_current() {
                            handle.spawn(async move {
                                orch.run_worker_lifecycle(&tid, None, Some(fb)).await;
                            });
                        }
                    }
                }
                Ok(format!(
                    "已按 attach(W@v2) 语义挂载最新主干重接（已自动注入 {} 处外部变更摘要）！",
                    drift.map(|d| d.changed_files.len()).unwrap_or(0)
                ))
            }
        }
    }

    // ---- F5: GlideFS-Inspired Flat Checkpoint GC ----

    pub fn toggle_checkpoint_pin(&self, checkpoint_id: &str) -> Result<bool> {
        self.store.toggle_checkpoint_pin(checkpoint_id)
    }

    pub fn run_checkpoint_flat_gc(&self, keep_latest: usize, run_git_gc: bool) -> CheckpointGcReport {
        let cwd = self.workspace_dir();
        let all = self.store.list_checkpoints(None);
        let (pruned_ids, report) = compact_hidden_checkpoints(&cwd, &all, keep_latest, run_git_gc);
        if !pruned_ids.is_empty() {
            let _ = self.store.delete_checkpoints_by_ids(&pruned_ids);
        }
        report
    }

    // ---- Goldmine #5: Harness Decay Audit & L5 Self-Harness Proposal ----

    pub fn run_decay_audit(&self) -> Vec<DecayAuditItem> {
        let model_label = self
            .store
            .get_default_provider()
            .map(|p| format!("{}/{}", p.name, p.default_model))
            .unwrap_or_else(|| "default".into());
        run_harness_decay_audit(&self.store.list_ledger(true), &self.store.list_workflows(), &model_label)
    }

    pub fn trigger_l5_evolution(&self) -> Option<L5Proposal> {
        let traces = self.store.list_traces(200);
        let prop = generate_l5_proposal(&traces)?;
        let _ = self.store.save_l5_proposal(&prop);
        let _ = self.emit_l2_card(
            "l5_proposal",
            None,
            &format!("L5 护栏自进化提案：{}", prop.title),
            &format!(
                "金字塔层级：{}\n依据：{}\n建议动作：{}\n（仅由人类在 L2 拍板决定是否采纳，Agent 绝不自改护栏）",
                prop.pyramid_level, prop.rationale, prop.suggested_action
            ),
            None,
            None,
            false,
            false,
        );
        Some(prop)
    }

    // ---- Goldmine #7: Real Cost-per-Accepted-Task ROI & Zero-Token Digest ----

    pub fn compute_roi(&self) -> RealRoiSummary {
        let tasks = self.store.list_tasks();
        let de_hits: u32 = self.store.list_dead_ends().iter().map(|d| d.hit_count).sum();
        compute_real_roi(&tasks, de_hits, self.aci_chars_saved.load(Ordering::Relaxed))
    }

    pub fn generate_zero_token_digest(&self) -> String {
        let tasks = self.store.list_tasks();
        let roi = self.compute_roi();
        let done: Vec<&Task> = tasks.iter().filter(|t| t.status == TaskStatus::Done).collect();
        let review = tasks.iter().filter(|t| t.status == TaskStatus::NeedsReview).count();
        let stalled = tasks.iter().filter(|t| t.status == TaskStatus::Stalled).count();
        let mut md = format!(
            "# FocusDeck Studio 零 Token 工作日报 ({})\n\n",
            Utc::now().format("%Y-%m-%d")
        );
        md.push_str(&format!(
            "- 已验收交付：**{}** 项 · 待拍板 L2：**{}** 项 · 收敛停滞止损：**{}** 项\n",
            done.len(),
            review,
            stalled
        ));
        md.push_str(&format!(
            "- 一次通过率：**{}%** · 单次成功真实成本：**{} τ/项** · 浪费率：**{}%** · ACI 日志压缩节省：**{} chars**\n\n",
            roi.first_pass_rate_pct, roi.avg_tau_per_accepted, roi.waste_ratio_pct, roi.aci_chars_saved
        ));
        md.push_str("## 已完成交付清单\n");
        if done.is_empty() {
            md.push_str("- 今日暂无已拍板完结任务。\n");
        } else {
            for t in done.iter().take(15) {
                md.push_str(&format!("- [x] **{}** ({} · {} τ)\n", t.title, t.routed_model, t.token_ledger.weighted_tau));
            }
        }
        md
    }

    pub fn save_notify_channel(
        &self,
        name: String,
        channel_type: String,
        two_way: bool,
        config: HashMap<String, String>,
    ) -> Result<NotifyChannelConfig> {
        let ch = NotifyChannelConfig {
            id: format!("ch_{}", &Uuid::new_v4().to_string()[..8]),
            name,
            channel_type,
            enabled: true,
            two_way_enabled: two_way,
            config,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_notify_channel(&ch)?;
        Ok(ch)
    }

    pub fn save_custom_workflow(
        &self,
        title: String,
        prompt: String,
        criteria: String,
        expected_files: Vec<String>,
        check_commands: Vec<String>,
        force_flagship: bool,
    ) -> Result<CustomWorkflow> {
        let wf = CustomWorkflow {
            id: format!("wf_{}", &Uuid::new_v4().to_string()[..8]),
            title,
            profession_id: self.profession_id(),
            prompt_skeleton: prompt,
            acceptance_criteria: criteria,
            expected_files,
            check_commands,
            force_flagship,
            use_count: 0,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_workflow(&wf)?;
        Ok(wf)
    }
}

fn build_coordinator_system_prompt(
    mode: InteractionMode,
    cwd: &Path,
    profession_name: &str,
    hard_constraints: &[&str],
    ledger: &[LedgerEntry],
    dead_ends: &[DeadEndEntry],
    recall_hits: &[VerbatimRecallHit],
) -> String {
    let mode_desc = match mode {
        InteractionMode::Direct => "【单线直聊模式 (K=1)】直接用工具高效完成修改与回答，零协调税，不要拆单绕弯。",
        InteractionMode::Steward => "【常驻管家模式 (K>=3)】简单问题直接作答；涉及多条独立并行任务时调用 `dispatch_background_task` 派发给隔离 Worker，汇报控制在 450 字金字塔结论以内。",
    };
    let mut parts = vec![
        format!("你是 FocusDeck Studio (纯 Rust 原生专注工作台) 常驻 AI 管家，当前职业场景：{}。", profession_name),
        format!("当前工作区：{}", cwd.to_string_lossy()),
        mode_desc.to_string(),
        format!("【职业硬约束】\n{}", hard_constraints.iter().map(|c| format!("- {}", c)).collect::<Vec<_>>().join("\n")),
    ];
    if !ledger.is_empty() {
        let lines: Vec<String> = ledger
            .iter()
            .take(16)
            .map(|e| format!("- [{}] {}", if e.kind == "constraint" { "约束70%" } else { "待决30%" }, e.content))
            .collect();
        parts.push(format!("【70/30 工作状态账本】\n{}", lines.join("\n")));
    }
    if !dead_ends.is_empty() {
        let lines: Vec<String> = dead_ends
            .iter()
            .take(6)
            .map(|d| format!("- {}：避开「{}」（{}）", d.problem, d.attempted_approach, d.reason))
            .collect();
        parts.push(format!("【Dead-End 负样本墓碑（严禁重复踩坑）】\n{}", lines.join("\n")));
    }
    if !recall_hits.is_empty() {
        let lines: Vec<String> = recall_hits
            .iter()
            .map(|h| format!("- [Turn #{}] {}", h.turn, h.snippet))
            .collect();
        parts.push(format!("【SQLite FTS5 跨期原文回查命中】\n{}", lines.join("\n")));
    }
    parts.join("\n\n")
}
