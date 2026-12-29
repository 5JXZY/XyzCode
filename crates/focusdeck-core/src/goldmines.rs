//! The 7 Reverse-Thinking Goldmines (XyzCode 7-pillar engineering harness).
//!
//! 1. Dual-Side Reward Hacking Lock (Existing Test Lock + Git Diff Contract Boundary Check)
//! 2. Three Honest Exits (Success / Budget / Stall) + 2-Round Convergence Stall Detector + Parallel ALL Checks
//! 3. Dual-Track ACI Tool Output Compressor (Full stream for humans, <=35 surgical error lines for LLMs)
//! 4. 0-Token 16-Failure Layer Root-Cause Doctor (Harness vs Loop vs Graph)
//! 5. Harness Decay Subtraction Audit + L5 Self-Harness Improvement Proposal (human-gated)
//! 6. 4-Stage Lethal-Trifecta-Proof Safe Pipeline (untrusted input NEVER meets write/shell/comms tools)
//! 7. Real Cost-per-Accepted-Task ROI Accounting

use crate::types::{
    AgentLayer, CustomWorkflow, DecayAuditItem, FailureDiagnosis, HonestExitKind, L5Proposal,
    LedgerEntry, RealRoiSummary, Task, TaskStatus, TaskTrace,
};
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use uuid::Uuid;

// ============================================================================
// GOLDMINE #1: Dual-Side Reward Hacking Defense (Failures #01 & #10)
// ============================================================================

/// Returns true if a relative path looks like a test file.
pub fn is_test_file_path(rel_path: &str) -> bool {
    let norm = rel_path.replace('\\', "/").to_lowercase();
    let file_name = norm.rsplit('/').next().unwrap_or(&norm);
    norm.starts_with("tests/")
        || norm.starts_with("test/")
        || norm.contains("/tests/")
        || norm.contains("/__tests__/")
        || file_name == "tests.rs"
        || file_name == "test.rs"
        || norm.ends_with(".test.ts")
        || norm.ends_with(".test.tsx")
        || norm.ends_with(".test.js")
        || norm.ends_with(".spec.ts")
        || norm.ends_with(".spec.tsx")
        || norm.ends_with(".spec.js")
        || norm.ends_with("_test.rs")
        || norm.ends_with("_tests.rs")
        || norm.ends_with("_test.go")
        || norm.ends_with("_test.py")
        || (file_name.starts_with("test_") && file_name.ends_with(".py"))
}

/// Checks whether `rel_path` already exists in Git `HEAD` (so editing it would tamper with existing tests!).
pub fn exists_in_git_head(cwd: &Path, rel_path: &str) -> bool {
    let norm = rel_path.replace('\\', "/");
    let spec = format!("HEAD:{}", norm);
    Command::new("git")
        .args(["cat-file", "-e", &spec])
        .current_dir(cwd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Pre-tool structural block: forbids modifying existing tests in HEAD while still allowing NEW tests!
pub fn check_existing_test_lock(cwd: &Path, rel_path: &str, enabled: bool) -> Result<(), String> {
    if !enabled {
        return Ok(());
    }
    if is_test_file_path(rel_path) && exists_in_git_head(cwd, rel_path) {
        return Err(format!(
            "[Loop #10 防作弊测试锁] 禁止修改已存在于 Git HEAD 的既有测试文件 `{}`。请修复业务代码，或新建独立的测试文件验证新行为。",
            rel_path
        ));
    }
    Ok(())
}

/// Post-run Git Diff Truth Check (cannot be bypassed even via `sed -i` / `node -e` inside Bash!).
#[derive(Debug, Clone)]
pub struct ContractDiffAudit {
    pub passed: bool,
    pub changed_files: Vec<String>,
    pub tampered_existing_tests: Vec<String>,
    pub out_of_contract_files: Vec<String>,
    pub placeholder_hits: Vec<String>,
}

pub fn audit_git_diff_against_contract(
    cwd: &Path,
    expected_files: &[String],
    protect_existing_tests: bool,
    enforce_contract_files: bool,
) -> ContractDiffAudit {
    let changed = list_git_changed_files(cwd);
    let mut tampered = Vec::new();
    let mut out_of_contract = Vec::new();
    let mut placeholders = Vec::new();

    let allowed: HashSet<String> = expected_files
        .iter()
        .map(|s| s.trim().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .collect();

    for f in &changed {
        if protect_existing_tests && is_test_file_path(f) && exists_in_git_head(cwd, f) {
            tampered.push(f.clone());
        }
        if enforce_contract_files && !allowed.is_empty() && !allowed.contains(f) {
            // Allow brand new test files even when expected_files is specified
            if !(is_test_file_path(f) && !exists_in_git_head(cwd, f)) {
                out_of_contract.push(f.clone());
            }
        }
        // Scan newly added lines for lazy placeholders (TODO/FIXME/unimplemented!/NotImplementedError)
        if let Ok(out) = Command::new("git")
            .args(["diff", "HEAD", "--", f])
            .current_dir(cwd)
            .output()
        {
            let diff_txt = String::from_utf8_lossy(&out.stdout);
            for line in diff_txt.lines() {
                if line.starts_with('+') && !line.starts_with("+++") {
                    let lower = line.to_lowercase();
                    if lower.contains("todo!(")
                        || lower.contains("unimplemented!(")
                        || lower.contains("notimplementederror")
                        || lower.contains("fixme:")
                        || lower.contains("// todo:")
                    {
                        placeholders.push(format!("{}: {}", f, line.trim().chars().take(100).collect::<String>()));
                        if placeholders.len() >= 8 {
                            break;
                        }
                    }
                }
            }
        }
    }

    let passed = tampered.is_empty() && out_of_contract.is_empty() && placeholders.is_empty();
    ContractDiffAudit {
        passed,
        changed_files: changed,
        tampered_existing_tests: tampered,
        out_of_contract_files: out_of_contract,
        placeholder_hits: placeholders,
    }
}

pub fn list_git_changed_files(cwd: &Path) -> Vec<String> {
    crate::git::list_dirty_paths_with_renames(cwd)
}

// ============================================================================
// GOLDMINE #2: Three Honest Exits + 2-Round Convergence Stall Detector
// ============================================================================

/// Returns true if failure/defect counts failed to shrink across 2 consecutive rounds
/// (e.g. [12, 7, 4, 4, 4] or oscillating [9, 3, 5, 5]).
pub fn is_convergence_stalled(defect_history: &[u32]) -> bool {
    let n = defect_history.len();
    if n < 3 {
        return false;
    }
    defect_history[n - 1] >= defect_history[n - 2] && defect_history[n - 2] >= defect_history[n - 3]
}

/// Evaluates which of the 3 Honest Exits applies (the model's "I'm done" is NEVER an exit!).
pub fn evaluate_honest_exit(
    defects_this_round: u32,
    defect_history: &[u32],
    rework_count: u32,
    max_reworks: u32,
    weighted_tau: u64,
    token_cap_tau: u64,
) -> Option<HonestExitKind> {
    if defects_this_round == 0 {
        return Some(HonestExitKind::Success);
    }
    if token_cap_tau > 0 && weighted_tau >= token_cap_tau {
        return Some(HonestExitKind::Budget);
    }
    if is_convergence_stalled(defect_history) {
        return Some(HonestExitKind::Stall);
    }
    if rework_count >= max_reworks {
        return Some(HonestExitKind::Budget);
    }
    None
}

// ============================================================================
// GOLDMINE #3: Dual-Track ACI Surgical Tool Output Compressor (Failure #02)
// ============================================================================

#[derive(Debug, Clone)]
pub struct AciCompressedOutput {
    pub for_model: String,
    pub raw_chars: usize,
    pub compressed_chars: usize,
    pub was_compressed: bool,
}

fn error_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(^|\b)(error(\[E\d+\])?|fail(ed|ure)?|panic|exception|assertion|traceback|ts\d{4}|cannot find|syntaxerror|typeerror)\b").unwrap()
    })
}

/// Keeps 100% raw output for the human terminal drawer, while feeding a surgical <=35-line
/// error-focused digest to the LLM — eliminating 60K-token Tool Floods (Failure #02)!
pub fn compress_tool_output_aci(command: &str, exit_code: i32, raw_output: &str) -> AciCompressedOutput {
    let raw_chars = raw_output.len();
    let lines: Vec<&str> = raw_output.lines().collect();

    if lines.len() <= 55 && raw_chars <= 4_200 {
        let for_model = format!("ExitCode={} ({})\n{}", exit_code, command, raw_output);
        let compressed_chars = for_model.len();
        return AciCompressedOutput {
            for_model,
            raw_chars,
            compressed_chars,
            was_compressed: false,
        };
    }

    let re = error_line_regex();
    let mut error_lines: Vec<String> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if re.is_match(line) {
            error_lines.push(format!("L{}: {}", idx + 1, line.trim().chars().take(180).collect::<String>()));
            if error_lines.len() >= 30 {
                break;
            }
        }
    }

    let tail_start = lines.len().saturating_sub(12);
    let tail: Vec<String> = lines[tail_start..]
        .iter()
        .map(|l| l.chars().take(180).collect::<String>())
        .collect();

    let mut out = format!(
        "ExitCode={} | 命令: {} | 原始输出 {} 行 ({} chars) 已由 ACI 手术刀压缩（完整日志保留在右侧终端）\n",
        exit_code, command, lines.len(), raw_chars
    );
    if !error_lines.is_empty() {
        out.push_str("\n[关键错误摘要]\n");
        out.push_str(&error_lines.join("\n"));
        out.push('\n');
    }
    out.push_str("\n[末尾 12 行]\n");
    out.push_str(&tail.join("\n"));

    let compressed_chars = out.len();
    AciCompressedOutput {
        for_model: out,
        raw_chars,
        compressed_chars,
        was_compressed: true,
    }
}

// ============================================================================
// GOLDMINE #4: 0-Token 16-Failure Layer Root-Cause Doctor
// ============================================================================

pub struct FailureContext<'a> {
    pub tampered_tests: &'a [String],
    pub out_of_contract_files: &'a [String],
    pub defect_history: &'a [u32],
    pub max_tool_raw_chars: usize,
    pub budget_fuse_tripped: bool,
    pub high_stakes_blocked: bool,
    pub error_message: &'a str,
    pub overlapping_workspace: bool,
}

/// Deterministic 0-token diagnostic classifier mapping symptoms to exact Layer + Failure #01..#16.
pub fn diagnose_failure_layer(ctx: &FailureContext<'_>) -> FailureDiagnosis {
    if !ctx.tampered_tests.is_empty() {
        return FailureDiagnosis {
            code: 10,
            layer: AgentLayer::Loop,
            title: "#10 Reward Hacking（偷改既有测试骗绿灯）".into(),
            evidence: format!("检测到篡改既有测试文件：{}", ctx.tampered_tests.join(", ")),
            one_click_cure: "保持「既有测试硬锁」开启，回滚测试文件并要求仅修业务代码".into(),
        };
    }
    if !ctx.out_of_contract_files.is_empty() {
        return FailureDiagnosis {
            code: 1,
            layer: AgentLayer::Harness,
            title: "#01 Wrong Files（越界修改契约外文件）".into(),
            evidence: format!("修改了预期范围外文件：{}", ctx.out_of_contract_files.join(", ")),
            one_click_cure: "回滚越界文件，并在派单契约中明确 files_to_change 边界".into(),
        };
    }
    if ctx.budget_fuse_tripped {
        return FailureDiagnosis {
            code: 12,
            layer: AgentLayer::Loop,
            title: "#12 Runaway Budget（预算失控触发保险丝）".into(),
            evidence: "单任务加权算力触及硬上限，已自动熔断止损".into(),
            one_click_cure: "拆分更小任务或点击「扩容 +150K τ」并附带精确纠偏指令".into(),
        };
    }
    if is_convergence_stalled(ctx.defect_history) {
        // Distinguish #09 Oscillation vs #08 Spinning
        let n = ctx.defect_history.len();
        let oscillating = n >= 3 && ctx.defect_history[n - 1] > ctx.defect_history[n - 2];
        if oscillating {
            return FailureDiagnosis {
                code: 9,
                layer: AgentLayer::Loop,
                title: "#09 Oscillation（修 A 坏 B 震荡）".into(),
                evidence: format!("缺陷数曲线反弹：{:?}", ctx.defect_history),
                one_click_cure: "启用并行 ALL 校验（每轮同时跑齐 test+typecheck+lint）并升模".into(),
            };
        }
        return FailureDiagnosis {
            code: 8,
            layer: AgentLayer::Loop,
            title: "#08 Spinning（连续 2 轮不收敛死循环）".into(),
            evidence: format!("缺陷数停滞不降：{:?}", ctx.defect_history),
            one_click_cure: "已记入 Dead-End 负样本墓碑；换思路、升模或人工介入".into(),
        };
    }
    if ctx.max_tool_raw_chars >= 20_000 {
        return FailureDiagnosis {
            code: 2,
            layer: AgentLayer::Harness,
            title: "#02 Tool Flood（工具日志洪峰污染上下文）".into(),
            evidence: format!("单次工具原始输出高达 {} 字符", ctx.max_tool_raw_chars),
            one_click_cure: "ACI 手术刀已介入压缩；建议在测试命令追加 --reporter=line / --quiet".into(),
        };
    }
    if ctx.high_stakes_blocked {
        return FailureDiagnosis {
            code: 6,
            layer: AgentLayer::Harness,
            title: "#06 High-Stakes / 权限红线拦截".into(),
            evidence: ctx.error_message.chars().take(160).collect(),
            one_click_cure: "人工审核该高危命令后再放行，绝不放松沙盒红线".into(),
        };
    }
    if ctx.overlapping_workspace {
        return FailureDiagnosis {
            code: 16,
            layer: AgentLayer::Graph,
            title: "#16 Overlapping Workers（并发踩踏同一目录）".into(),
            evidence: "多个 Worker 同时写入相同工作区".into(),
            one_click_cure: "开启「并发同仓自动 Git Worktree 物理隔离」".into(),
        };
    }
    FailureDiagnosis {
        code: 7,
        layer: AgentLayer::Loop,
        title: "#07 Premature Done / 校验未通过".into(),
        evidence: ctx.error_message.chars().take(180).collect(),
        one_click_cure: "补充可复现失败用例作为 L1 传感器，禁止模型口头宣布完成".into(),
    }
}

// ============================================================================
// GOLDMINE #5: Harness Decay Subtraction Audit + L5 Self-Harness Proposal
// ============================================================================

/// Scans ledger rules & custom workflows for stale/zero-hit prose that may slow down newer models.
pub fn run_harness_decay_audit(
    ledger: &[LedgerEntry],
    workflows: &[CustomWorkflow],
    current_model_label: &str,
) -> Vec<DecayAuditItem> {
    let now = Utc::now();
    let mut items = Vec::new();

    for rule in ledger.iter().filter(|e| e.status == "active") {
        let age_days = DateTime::parse_from_rfc3339(&rule.created_at)
            .map(|dt| (now - dt.with_timezone(&Utc)).num_days())
            .unwrap_or(0);

        let model_changed = rule
            .created_model
            .as_deref()
            .map(|m| !m.is_empty() && m != current_model_label)
            .unwrap_or(false);

        if (age_days >= 14 && rule.hit_count == 0) || (model_changed && rule.hit_count <= 1) {
            items.push(DecayAuditItem {
                target_id: rule.id.clone(),
                target_kind: "ledger_rule".into(),
                label: rule.content.chars().take(60).collect(),
                age_days,
                hit_count: rule.hit_count,
                recommendation: if model_changed {
                    format!(
                        "主力模型已切换为 {}，建议在分支上移除此旧规则做 A/B 减法测试，避免冗余文本拖慢强模型",
                        current_model_label
                    )
                } else {
                    "长期零命中自然语言规则，建议精简或升格为静态 Lint/测试检查".into()
                },
            });
        }
    }

    for wf in workflows {
        let age_days = DateTime::parse_from_rfc3339(&wf.created_at)
            .map(|dt| (now - dt.with_timezone(&Utc)).num_days())
            .unwrap_or(0);
        if age_days >= 30 && wf.use_count == 0 {
            items.push(DecayAuditItem {
                target_id: wf.id.clone(),
                target_kind: "custom_workflow".into(),
                label: wf.title.clone(),
                age_days,
                hit_count: wf.use_count,
                recommendation: "超过 30 天未使用，建议归档清理保持工作台清爽".into(),
            });
        }
    }

    items
}

/// L5 Improvement Loop: clusters failed traces and drafts ONE high-leverage harness upgrade
/// following Lauren Tan's Pyramid (Codebase > Static Checks > Tool/Hook > Prose), gated on human L2 approval.
pub fn generate_l5_proposal(traces: &[TaskTrace]) -> Option<L5Proposal> {
    let mut counts: HashMap<u8, (u32, AgentLayer, String)> = HashMap::new();
    for t in traces.iter().filter(|t| !t.passed) {
        let code = t.fail_code.unwrap_or(7);
        let layer = t.layer.unwrap_or(AgentLayer::Loop);
        let entry = counts
            .entry(code)
            .or_insert_with(|| (0, layer, t.detail.clone()));
        entry.0 += 1;
    }

    let (&top_code, (occ, layer, sample)) = counts.iter().max_by_key(|(_, v)| v.0)?;
    if *occ == 0 {
        return None;
    }

    let (pyramid, title, action) = match top_code {
        10 => (
            "Tool/Hook 硬门禁",
            "将「禁止修改既有测试」固化为强制前置锁 + CI diff 检查",
            "确保 protect_existing_tests=true 且在仓库 CI 增加 tests/ 变更审计",
        ),
        1 => (
            "Static Check 契约门禁",
            "派单强制声明 files_to_change 并在 Step 1 拦截越界改动",
            "开启 enforce_contract_files=true，将高频模块路径写入项目地图",
        ),
        2 => (
            "Tool 接口优化 (ACI)",
            "压缩高频测试命令输出，杜绝上下文被长日志淹没",
            "在默认校验命令中改用精简输出标志（如 --quiet / --reporter=line）",
        ),
        8 | 9 => (
            "Static Check 并行 ALL 校验",
            "合并单元测试、类型检查与 Lint 为单轮并行 ALL 校验",
            "在 GuardrailSettings 中配置 default_check_commands 防止修 A 坏 B 震荡",
        ),
        12 => (
            "Graph 路由与预算分级",
            "为高频复杂任务默认路由至旗舰模型，避免轻量模型反复返工烧钱",
            "将该类任务保存为 force_flagship=true 的专属工作流模板",
        ),
        _ => (
            "Static Check 传感器补强",
            "为高频失败场景补充可复现的 L1 确定性校验命令",
            "增加一条可执行单测或类型检查命令，取代模型口头宣布完成",
        ),
    };

    Some(L5Proposal {
        id: format!("l5_{}", &Uuid::new_v4().to_string()[..8]),
        top_failure_code: top_code,
        occurrence_count: *occ,
        layer: *layer,
        pyramid_level: pyramid.into(),
        title: title.into(),
        rationale: format!(
            "近周期共观测到 {} 次故障 #{}（{}），样本：{}",
            occ,
            top_code,
            layer.label(),
            sample.chars().take(120).collect::<String>()
        ),
        suggested_action: action.into(),
        status: "pending".into(),
        created_at: Utc::now().to_rfc3339(),
    })
}

// ============================================================================
// GOLDMINE #6: 4-Stage Lethal-Trifecta-Proof Safe Pipeline Policy
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineStage {
    /// Sees untrusted external text, ONLY allowed read-only inspection + structured contract output (NO write/shell/comms).
    Triage,
    /// NEVER sees raw untrusted external text; receives code-validated contract only; allowed edit + sandboxed shell.
    Fix,
    /// Pure deterministic code (0 LLM tokens): parallel ALL checks + Git diff contract & test-lock audit.
    Verify,
    /// Independent read-only judge answering ONE narrow question: "Which done_when criterion lacks test evidence?"
    Review,
}

#[derive(Debug, Clone)]
pub struct StagePermissionBoundary {
    pub stage: PipelineStage,
    pub read_only: bool,
    pub allow_shell: bool,
    pub allow_external_comms: bool,
    pub sees_raw_untrusted_input: bool,
}

/// Structural cure for Simon Willison's Lethal Trifecta:
/// No single stage EVER combines (untrusted input) + (write/shell/private data) + (external comms).
pub fn stage_permission_boundary(stage: PipelineStage) -> StagePermissionBoundary {
    match stage {
        PipelineStage::Triage => StagePermissionBoundary {
            stage,
            read_only: true,
            allow_shell: false,
            allow_external_comms: false,
            sees_raw_untrusted_input: true,
        },
        PipelineStage::Fix => StagePermissionBoundary {
            stage,
            read_only: false,
            allow_shell: true,
            allow_external_comms: false,
            sees_raw_untrusted_input: false,
        },
        PipelineStage::Verify => StagePermissionBoundary {
            stage,
            read_only: true,
            allow_shell: true,
            allow_external_comms: false,
            sees_raw_untrusted_input: false,
        },
        PipelineStage::Review => StagePermissionBoundary {
            stage,
            read_only: true,
            allow_shell: false,
            allow_external_comms: false,
            sees_raw_untrusted_input: false,
        },
    }
}

// ============================================================================
// GOLDMINE #7: Real Cost-per-Accepted-Task ROI Accounting
// ============================================================================

pub fn compute_real_roi(tasks: &[Task], dead_end_hits: u32, aci_chars_saved: u64) -> RealRoiSummary {
    let total_tasks = tasks.len() as u32;
    let accepted: Vec<&Task> = tasks.iter().filter(|t| t.status == TaskStatus::Done).collect();
    let accepted_tasks = accepted.len() as u32;
    let failed_or_stalled_tasks = tasks
        .iter()
        .filter(|t| matches!(t.status, TaskStatus::Failed | TaskStatus::Stalled | TaskStatus::Stopped))
        .count() as u32;

    let first_pass_count = accepted.iter().filter(|t| t.rework_count == 0).count() as u32;
    let first_pass_rate_pct = if accepted_tasks > 0 {
        ((first_pass_count as f64 / accepted_tasks as f64) * 100.0).round() as u32
    } else {
        100
    };

    let total_weighted_tau: u64 = tasks.iter().map(|t| t.token_ledger.weighted_tau).sum();
    let wasted_weighted_tau: u64 = tasks
        .iter()
        .filter(|t| matches!(t.status, TaskStatus::Failed | TaskStatus::Stalled | TaskStatus::Stopped))
        .map(|t| t.token_ledger.weighted_tau)
        .sum();
    let waste_ratio_pct = if total_weighted_tau > 0 {
        ((wasted_weighted_tau as f64 / total_weighted_tau as f64) * 100.0).round() as u32
    } else {
        0
    };

    let avg_tau_per_accepted = if accepted_tasks > 0 {
        total_weighted_tau / accepted_tasks as u64
    } else {
        0
    };

    // Flagship-only baseline estimate (3.2x for flash-routed non-escalated tasks)
    let flagship_baseline: u64 = tasks
        .iter()
        .map(|t| {
            if t.escalated {
                t.token_ledger.weighted_tau
            } else {
                ((t.token_ledger.weighted_tau as f64) * 3.2).round() as u64
            }
        })
        .sum();

    let estimated_savings_vs_flagship_pct = if flagship_baseline > total_weighted_tau && flagship_baseline > 0 {
        (((flagship_baseline - total_weighted_tau) as f64 / flagship_baseline as f64) * 100.0).round() as u32
    } else {
        0
    };

    RealRoiSummary {
        total_tasks,
        accepted_tasks,
        failed_or_stalled_tasks,
        first_pass_rate_pct,
        total_weighted_tau,
        wasted_weighted_tau,
        waste_ratio_pct,
        avg_tau_per_accepted,
        estimated_savings_vs_flagship_pct,
        dead_end_prune_hits: dead_end_hits,
        aci_chars_saved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_test_file_path_covers_tests_rs_and_pytest() {
        assert!(is_test_file_path("crates/focusdeck-core/src/tests.rs"));
        assert!(is_test_file_path("src/foo_tests.rs"));
        assert!(is_test_file_path("pkg/test_auth.py"));
        assert!(!is_test_file_path("src/attestation.rs"));
    }
}
