//! Deterministic Task Oracle & Speculative Next-Move Queue (0 LLM Tokens, Pure Rust):
//! - Predicts honest `ETA P50 / P90` remaining time, expected Token cost, and `First-Pass %`
//!   from ComputeProfile, contract complexity, parallel checks, Dead-End tombstones & historical EWMA traces
//! - Self-calibrates MAE & accuracy after every completed task (stored in SQLite `meta`)
//! - Speculative Next-Move Queue: pre-queue Turn +1 / +2 with CPU-style conditional gates
//!   (`OnSuccess`, `OnFailFallback`, `DraftHold`) + automatic circuit-breaker freeze on high-stakes/drift

use crate::types::{ComputeProfile, DeadEndEntry, Task, TaskStatus, TaskTrace};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveCondition {
    /// 🟢 绿灯连招：本轮校验全绿通过时 0 秒无缝自动衔接执行
    OnSuccess,
    /// 🟡 失败兜底：本轮失败/卡壳时自动切入用户预排的 B 方案
    OnFailFallback,
    /// 🔵 思路暂存：本轮结束后保留为待一键确认的预置草稿
    DraftHold,
}

impl MoveCondition {
    pub fn all() -> [MoveCondition; 3] {
        [
            MoveCondition::OnSuccess,
            MoveCondition::OnFailFallback,
            MoveCondition::DraftHold,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            MoveCondition::OnSuccess => "绿灯自动连招",
            MoveCondition::OnFailFallback => "失败自动兜底",
            MoveCondition::DraftHold => "暂存待确认",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            MoveCondition::OnSuccess => "绿灯连招",
            MoveCondition::OnFailFallback => "失败兜底",
            MoveCondition::DraftHold => "暂存草稿",
        }
    }

    pub fn from_cli(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "on_success" | "success" | "green" => Some(MoveCondition::OnSuccess),
            "on_fail" | "fail" | "fallback" => Some(MoveCondition::OnFailFallback),
            "hold" | "draft" | "draft_hold" => Some(MoveCondition::DraftHold),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveStatus {
    Pending,
    Dispatched,
    Frozen,
    Cancelled,
}

impl MoveStatus {
    pub fn label(self) -> &'static str {
        match self {
            MoveStatus::Pending => "待触发",
            MoveStatus::Dispatched => "已自动出招",
            MoveStatus::Frozen => "护栏熔断冻结",
            MoveStatus::Cancelled => "已撤回",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeculativeMove {
    pub id: String,
    /// Specific worker `task.id` OR `"coordinator"` for main continuous thread
    pub target_id: String,
    pub step_order: u32,
    pub condition: MoveCondition,
    pub status: MoveStatus,
    pub prompt: String,
    pub trigger_note: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OracleRiskLevel {
    Low,
    Medium,
    High,
}

impl OracleRiskLevel {
    pub fn label(self) -> &'static str {
        match self {
            OracleRiskLevel::Low => "稳健",
            OracleRiskLevel::Medium => "需留意",
            OracleRiskLevel::High => "高返工预警",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleCalibration {
    pub samples: u32,
    pub ewma_base_secs: f64,
    pub ewma_secs_per_file: f64,
    pub ewma_pass_rate: f64,
    pub mae_secs: f64,
    pub outcome_hits: u32,
}

impl Default for OracleCalibration {
    fn default() -> Self {
        Self {
            samples: 0,
            ewma_base_secs: 22.0,
            ewma_secs_per_file: 11.0,
            ewma_pass_rate: 0.82,
            mae_secs: 8.0,
            outcome_hits: 0,
        }
    }
}

impl OracleCalibration {
    /// Self-calibrates EWMA timing & outcome accuracy from a real completed task observation.
    pub fn record_observation(
        &mut self,
        predicted_p50_secs: u64,
        actual_secs: u64,
        file_count: usize,
        predicted_pass_pct: u32,
        actual_passed: bool,
    ) {
        let alpha = if self.samples < 4 { 0.35 } else { 0.18 };
        let actual_f = (actual_secs.max(3)) as f64;
        let files_f = (file_count.max(1)) as f64;

        // Decompose observed duration into base + per-file EWMA smoothly
        let implied_base = (actual_f * 0.55).clamp(6.0, 180.0);
        let implied_per_file = ((actual_f * 0.45) / files_f).clamp(3.0, 90.0);
        self.ewma_base_secs = self.ewma_base_secs * (1.0 - alpha) + implied_base * alpha;
        self.ewma_secs_per_file = self.ewma_secs_per_file * (1.0 - alpha) + implied_per_file * alpha;

        let obs_pass = if actual_passed { 1.0 } else { 0.0 };
        self.ewma_pass_rate = (self.ewma_pass_rate * (1.0 - alpha) + obs_pass * alpha).clamp(0.15, 0.98);

        let abs_err = (predicted_p50_secs as f64 - actual_f).abs();
        self.mae_secs = if self.samples == 0 {
            abs_err
        } else {
            self.mae_secs * (1.0 - alpha) + abs_err * alpha
        };

        let pred_pass = predicted_pass_pct >= 60;
        if pred_pass == actual_passed {
            self.outcome_hits += 1;
        }
        self.samples += 1;
    }

    pub fn accuracy_pct(&self) -> u32 {
        if self.samples == 0 {
            85
        } else {
            ((self.outcome_hits as f64 / self.samples as f64) * 100.0).round() as u32
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskPrediction {
    pub task_id: String,
    pub eta_p50_secs: u64,
    pub eta_p90_secs: u64,
    pub elapsed_secs: u64,
    pub remaining_p50_secs: u64,
    pub remaining_p90_secs: u64,
    pub progress_pct: u32,
    pub predicted_pass_pct: u32,
    pub expected_tau: u64,
    pub expected_files: usize,
    pub risk_level: OracleRiskLevel,
    pub risk_reasons: Vec<String>,
    pub expected_outcome: String,
    pub overtime_alert: bool,
}

/// Computes a 0-Token multi-factor prediction (ETA P50/P90, Expected Pass %, Token budget & Risk).
pub fn predict_task(
    task: &Task,
    traces: &[TaskTrace],
    dead_ends: &[DeadEndEntry],
    cal: &OracleCalibration,
) -> TaskPrediction {
    let profile_mult = match task.compute_spec.profile {
        ComputeProfile::FsDirect => 0.55,
        ComputeProfile::LocalShell => 1.0,
        ComputeProfile::IsolatedWorktree => 1.30,
        ComputeProfile::RemoteSshGpu => 1.75,
    };
    let model_mult = if task.escalated { 1.35 } else { 0.95 };
    let file_n = task.expected_files.len().max(1);
    let check_secs = (task.check_commands.len() as f64) * 9.0;
    let prompt_complexity = (task.prompt.chars().count() as f64 / 320.0).clamp(0.85, 2.2);

    // Factor in empirical median duration from historical traces when available
    let hist_avg_secs = if !traces.is_empty() {
        let sum: u64 = traces.iter().take(20).map(|t| (t.duration_ms / 1000).max(5)).sum();
        Some(sum as f64 / traces.len().min(20) as f64)
    } else {
        None
    };

    let raw_p50 = (cal.ewma_base_secs + cal.ewma_secs_per_file * (file_n as f64) + check_secs)
        * profile_mult
        * model_mult
        * prompt_complexity;
    let blended_p50 = match hist_avg_secs {
        Some(h) => raw_p50 * 0.65 + h * 0.35,
        None => raw_p50,
    };
    let eta_p50_secs = (blended_p50.round() as u64).clamp(8, 900);
    let spread = (1.55 + (task.rework_count as f64) * 0.20).min(2.2);
    let eta_p90_secs = ((eta_p50_secs as f64 * spread).round() as u64).max(eta_p50_secs + 10);

    // Elapsed seconds since task creation
    let elapsed_secs = DateTime::parse_from_rfc3339(&task.created_at)
        .map(|dt| (Utc::now() - dt.with_timezone(&Utc)).num_seconds().max(0) as u64)
        .unwrap_or(0);

    let (rem_p50, rem_p90, progress_pct) = if !task.status.is_active() {
        (0, 0, 100)
    } else {
        let r50 = eta_p50_secs.saturating_sub(elapsed_secs);
        let r90 = eta_p90_secs.saturating_sub(elapsed_secs).max(r50);
        let pct = (((elapsed_secs as f64 / eta_p50_secs.max(1) as f64) * 92.0).round() as u32).clamp(4, 94);
        (r50, r90, pct)
    };
    let overtime_alert = task.status.is_active() && elapsed_secs > eta_p90_secs;

    // Bayesian-inspired First-Pass Probability & Risk Reasons
    let mut pass_prob = cal.ewma_pass_rate;
    let mut risk_reasons = Vec::new();

    if task.rework_count > 0 {
        pass_prob -= 0.14 * (task.rework_count.min(3) as f64);
        risk_reasons.push(format!("已触发 {} 次返工", task.rework_count));
    }
    if file_n >= 5 {
        pass_prob -= 0.10;
        risk_reasons.push(format!("跨 {} 个契约文件改动，耦合面较大", file_n));
    }
    if task.check_commands.is_empty() {
        pass_prob -= 0.05;
        risk_reasons.push("未绑定并行 ALL 校验命令".into());
    } else {
        pass_prob += 0.04;
    }

    let prompt_low = task.prompt.to_lowercase();
    let dead_end_hits = dead_ends
        .iter()
        .filter(|d| {
            let k = d.problem.to_lowercase();
            !k.is_empty() && (prompt_low.contains(&k) || k.split_whitespace().any(|w| w.len() >= 4 && prompt_low.contains(w)))
        })
        .count();
    if dead_end_hits > 0 {
        pass_prob -= 0.12 * (dead_end_hits.min(2) as f64);
        risk_reasons.push(format!("命中 {} 条历史 Dead-End 避坑墓碑", dead_end_hits));
    }
    if overtime_alert {
        pass_prob -= 0.15;
        risk_reasons.push(format!("已超出 P90 预计耗时 ({}s)，建议留意是否卡壳", eta_p90_secs));
    }
    if task.status == TaskStatus::Stalled || task.status == TaskStatus::Failed {
        pass_prob = 0.22;
    } else if task.status == TaskStatus::Done {
        pass_prob = 1.0;
    }

    let predicted_pass_pct = (pass_prob.clamp(0.12, 0.99) * 100.0).round() as u32;
    let risk_level = if predicted_pass_pct >= 75 && !overtime_alert {
        OracleRiskLevel::Low
    } else if predicted_pass_pct >= 52 {
        OracleRiskLevel::Medium
    } else {
        OracleRiskLevel::High
    };

    let expected_tau = ((file_n as u64) * 6_500 + (task.check_commands.len() as u64) * 2_800 + 8_000)
        * if task.escalated { 2 } else { 1 };
    let expected_outcome = if risk_level == OracleRiskLevel::Low {
        format!(
            "预计改动 {} 文件 · 约 {:.1}k τ · 高概率一次绿灯",
            file_n,
            expected_tau as f64 / 1000.0
        )
    } else if risk_level == OracleRiskLevel::Medium {
        format!(
            "预计改动 {} 文件 · 约 {:.1}k τ · 建议预排 B 方案兜底",
            file_n,
            expected_tau as f64 / 1000.0
        )
    } else {
        format!(
            "高返工风险 · 预计 {:.1}k τ · 建议提前挂「失败兜底」或拆小任务",
            expected_tau as f64 / 1000.0
        )
    };

    TaskPrediction {
        task_id: task.id.clone(),
        eta_p50_secs,
        eta_p90_secs,
        elapsed_secs,
        remaining_p50_secs: rem_p50,
        remaining_p90_secs: rem_p90,
        progress_pct,
        predicted_pass_pct,
        expected_tau,
        expected_files: file_n,
        risk_level,
        risk_reasons,
        expected_outcome,
        overtime_alert,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextMoveDecision {
    /// Automatically execute this pre-queued speculative move right now (0s wait!)
    AutoDispatch(String),
    /// Circuit breaker tripped (high-stakes or contract violation): freeze all pending moves!
    FreezeAll(Vec<String>),
    /// User's pre-queued `DraftHold` move is ready for 1-click confirm
    ReadyDraft(String),
    /// No applicable speculative move queued
    None,
}

/// Evaluates the conditional branch gate on a task's pending speculative moves.
pub fn evaluate_next_speculative_move(
    moves: &[SpeculativeMove],
    turn_passed: bool,
    circuit_broken: bool,
) -> NextMoveDecision {
    let pending: Vec<&SpeculativeMove> = moves
        .iter()
        .filter(|m| m.status == MoveStatus::Pending)
        .collect();
    if pending.is_empty() {
        return NextMoveDecision::None;
    }

    if circuit_broken {
        return NextMoveDecision::FreezeAll(pending.into_iter().map(|m| m.id.clone()).collect());
    }

    if turn_passed {
        if let Some(m) = pending.iter().find(|m| m.condition == MoveCondition::OnSuccess) {
            return NextMoveDecision::AutoDispatch(m.id.clone());
        }
        if let Some(m) = pending.iter().find(|m| m.condition == MoveCondition::DraftHold) {
            return NextMoveDecision::ReadyDraft(m.id.clone());
        }
    } else if let Some(m) = pending.iter().find(|m| m.condition == MoveCondition::OnFailFallback) {
        return NextMoveDecision::AutoDispatch(m.id.clone());
    }

    NextMoveDecision::None
}

pub fn format_eta_range(p50: u64, p90: u64) -> String {
    let fmt = |s: u64| {
        if s >= 60 {
            format!("{}m{}s", s / 60, s % 60)
        } else {
            format!("{}s", s)
        }
    };
    if p50 == 0 && p90 == 0 {
        "已结束".into()
    } else {
        format!("{}–{}", fmt(p50), fmt(p90))
    }
}

/// Pre-Flight Draft Oracle (0 LLM Tokens): predicts ETA P50/P90, expected Token cost,
/// First-Pass probability, and concrete risk attribution BEFORE dispatching a task!
pub fn predict_draft_prompt(
    prompt: &str,
    expected_files: &[String],
    check_commands: &[String],
    profile: ComputeProfile,
    dead_ends: &[DeadEndEntry],
    cal: &OracleCalibration,
) -> TaskPrediction {
    let prompt_chars = prompt.chars().count();
    let lower = prompt.to_lowercase();
    let inferred_files = expected_files.len().max(if prompt_chars > 320 {
        4
    } else if prompt_chars > 140 {
        2
    } else {
        1
    });

    let profile_overhead = match profile {
        ComputeProfile::FsDirect => 4.0,
        ComputeProfile::LocalShell => 10.0,
        ComputeProfile::IsolatedWorktree => 16.0,
        ComputeProfile::RemoteSshGpu => 34.0,
    };
    let complexity_mult = if lower.contains("重构")
        || lower.contains("refactor")
        || lower.contains("迁移")
        || lower.contains("migrate")
        || lower.contains("并发")
    {
        1.32
    } else if lower.contains("修复") || lower.contains("fix") || lower.contains("bug") {
        1.08
    } else {
        1.0
    };

    let raw_p50 = ((cal.ewma_base_secs
        + (inferred_files as f64) * cal.ewma_secs_per_file
        + (check_commands.len() as f64) * 14.0
        + profile_overhead)
        * complexity_mult)
        .clamp(8.0, 900.0);
    let eta_p50_secs = raw_p50.round() as u64;
    let eta_p90_secs = ((raw_p50 * 1.48) + cal.mae_secs.min(60.0)).round() as u64;

    let mut pass_prob = cal.ewma_pass_rate;
    let mut risk_reasons = Vec::new();
    if inferred_files >= 4 {
        pass_prob -= 0.12;
        risk_reasons.push(format!("预计改动 {}+ 文件，建议开启 L2 Worktree 隔离或拆分为 2 个并行子任务", inferred_files));
    }
    if check_commands.is_empty() {
        pass_prob -= 0.06;
        risk_reasons.push("未指定自动校验命令（如 cargo test），建议补 1 条确定性验真命令提升一次通过率".into());
    }
    if complexity_mult > 1.2 {
        pass_prob -= 0.08;
        risk_reasons.push("涉及架构重构/迁移关键词，建议预先在预言机挂入「失败兜底」B 方案".into());
    }
    for de in dead_ends.iter().take(10) {
        let key = de.problem.to_lowercase();
        if key.chars().count() >= 4 && lower.contains(&key) {
            pass_prob -= 0.10;
            risk_reasons.push(format!("命中历史避坑墓碑：「{}」（避开：{}）", de.problem, de.attempted_approach));
            break;
        }
    }
    if risk_reasons.is_empty() {
        risk_reasons.push("契约范围清晰且未命中历史坑点，适合直接派发或绿灯自动连招".into());
    }

    let predicted_pass_pct = (pass_prob.clamp(0.18, 0.96) * 100.0).round() as u32;
    let risk_level = if predicted_pass_pct >= 74 {
        OracleRiskLevel::Low
    } else if predicted_pass_pct >= 54 {
        OracleRiskLevel::Medium
    } else {
        OracleRiskLevel::High
    };
    let expected_tau = (inferred_files as u64) * 6_500 + (check_commands.len() as u64) * 2_800 + 8_000;
    let expected_outcome = format!(
        "草案预估改动 {} 文件 · ~{:.1}k τ · {}",
        inferred_files,
        expected_tau as f64 / 1000.0,
        if risk_level == OracleRiskLevel::Low {
            "推荐直接启动并预排下一轮"
        } else if risk_level == OracleRiskLevel::Medium {
            "建议配 1 条失败兜底招式"
        } else {
            "建议先拆分再并发派发"
        }
    );

    TaskPrediction {
        task_id: "draft_preview".into(),
        eta_p50_secs,
        eta_p90_secs,
        elapsed_secs: 0,
        remaining_p50_secs: eta_p50_secs,
        remaining_p90_secs: eta_p90_secs,
        progress_pct: 0,
        predicted_pass_pct,
        expected_tau,
        expected_files: inferred_files,
        risk_level,
        risk_reasons,
        expected_outcome,
        overtime_alert: false,
    }
}

/// Curated multi-step speculative combo templates (1-click Step +1 / +2 pre-queue!).
#[derive(Debug, Clone, Copy)]
pub struct SpeculativeComboPreset {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub steps: &'static [(MoveCondition, &'static str)],
}

pub fn speculative_combo_presets() -> &'static [SpeculativeComboPreset] {
    &[
        SpeculativeComboPreset {
            title: "绿灯自测 + 交付简报",
            subtitle: "完工自动跑测试，全绿后整理变更摘要",
            steps: &[
                (MoveCondition::OnSuccess, "运行核心单测与构建校验，确保零警告、零回归。"),
                (MoveCondition::OnSuccess, "按 450 字金字塔格式输出本次修改文件清单、验证结果与风险点。"),
            ],
        },
        SpeculativeComboPreset {
            title: "安全推进 + 失败只读排查",
            subtitle: "成功继续收尾，失败自动切换只读定位根因",
            steps: &[
                (MoveCondition::OnSuccess, "复核 git diff 边界与边界条件，补充 1 个关键回归测试。"),
                (MoveCondition::OnFailFallback, "暂停修改，仅用只读工具定位报错根因并给出最小修复方案。"),
            ],
        },
        SpeculativeComboPreset {
            title: "实现联调 + 同步文档草稿",
            subtitle: "代码通过后暂存 README / 变更日志草稿待确认",
            steps: &[
                (MoveCondition::OnSuccess, "执行端到端冒烟验证，确认接口与交互链路全部正常。"),
                (MoveCondition::DraftHold, "起草本次功能升级的简明使用说明与变更记录（先预览待确认）。"),
            ],
        },
    ]
}
