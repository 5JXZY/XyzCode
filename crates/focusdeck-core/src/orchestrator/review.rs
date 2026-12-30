//! L2 Outbox decisions, F1 Atomic Fork, F2 Pause Drift Guard, F5 Flat GC, L5 Evolution, ROI & Digest.

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, GeneAxis};
use crate::git::{
    compact_hidden_checkpoints, compute_drift_diff_summary, compute_workspace_tree_sha,
    create_hidden_checkpoint, create_isolated_worktree, fork_worktree_from_commit,
    get_workspace_diff, get_worktree_review_diff, head_commit_sha, merge_and_cleanup_worktree,
    restore_hidden_checkpoint, rollback_merge_to_commit, FileDiff,
};
use crate::goldmines::{compute_real_roi, generate_l5_proposal, run_harness_decay_audit};
use crate::types::{
    AtomicForkResult, CheckpointGcReport, ContinueMode, DecayAuditItem, L5Proposal, RealRoiSummary,
    Task, TaskStatus, WorkspaceDriftReport, COORDINATOR_SESSION_ID,
};
use anyhow::Result;
use chrono::Utc;
use std::sync::{atomic::Ordering, Arc};
use std::time::Instant;
use uuid::Uuid;

impl FocusOrchestrator {

    pub fn act_outbox(
        self: &Arc<Self>,
        outbox_id: &str,
        decision: &str, // approve | rework | dismiss
        note: &str,
    ) -> Result<String> {
        let Some(mut item) = self.store.get_outbox(outbox_id) else {
            return Ok("未找到该拍板卡片".into());
        };

        // L5 Self-Harness Proposal approval/rejection closed loop!
        if item.kind == "l5_proposal" {
            let next_prop_status = if decision == "approve" { "accepted" } else { "rejected" };
            let mut matched_title: Option<String> = None;
            let proposals = self.store.list_l5_proposals();
            let target_prop = proposals
                .iter()
                .find(|p| p.status == "pending" && item.title.contains(&p.title))
                .or_else(|| proposals.iter().find(|p| p.status == "pending"))
                .cloned();
            if let Some(mut prop) = target_prop {
                prop.status = next_prop_status.into();
                matched_title = Some(prop.title.clone());
                self.store.save_l5_proposal(&prop)?;
            }
            item.status = if decision == "dismiss" { "dismissed" } else { "acted" }.into();
            item.action_note = Some(note.to_string());
            item.updated_at = Utc::now().to_rfc3339();
            self.store.save_outbox(&item)?;
            if decision == "approve" {
                self.record_companion_merit(
                    CompanionAction::Celebrating,
                    20,
                    GeneAxis::Guard,
                    Some("采纳 L5 护栏自进化提案"),
                );
                return Ok(format!(
                    "已采纳 L5 护栏提案「{}」",
                    matched_title.unwrap_or(item.title)
                ));
            }
            return Ok(format!(
                "已驳回 L5 护栏提案「{}」",
                matched_title.unwrap_or(item.title)
            ));
        }

        if let Some(tid) = item.task_id.clone() {
            if let Some(mut task) = self.store.get_task(&tid) {
                match decision {
                    "approve" => {
                        // High-stakes pre-dispatch interception: approving authorizes REAL isolated execution!
                        if item.high_stakes_blocked && task.routed_model == "高危红线拦截" {
                            let cwd = self.workspace_dir();
                            let wt = if task.compute_spec.profile == crate::types::ComputeProfile::IsolatedWorktree
                                && task.worktree.is_none()
                            {
                                create_isolated_worktree(&cwd, &task.id)
                            } else {
                                task.worktree.clone()
                            };
                            if let Some(ref w) = wt {
                                task.cwd = w.worktree_path.clone();
                            }
                            task.worktree = wt;
                            task.routed_model = self
                                .store
                                .get_default_provider()
                                .map(|p| format!("{}/{}", p.name, p.default_model))
                                .unwrap_or_else(|| "人工放行执行".into());
                            task.status = TaskStatus::Queued;
                            task.last_summary = "人工已拍板放行高危红线，正在隔离环境启动执行...".into();
                            task.updated_at = Utc::now().to_rfc3339();
                            self.store.save_task(&task)?;

                            item.status = "acted".into();
                            item.action_note = Some(if note.trim().is_empty() {
                                "人工确认安全放行".into()
                            } else {
                                note.trim().to_string()
                            });
                            item.updated_at = Utc::now().to_rfc3339();
                            self.store.save_outbox(&item)?;

                            let orch = Arc::clone(self);
                            let tid_run = task.id.clone();
                            let extra_note = if note.trim().is_empty() {
                                None
                            } else {
                                Some(format!("用户已人工审批放行高危操作并附注：{}", note.trim()))
                            };
                            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                                handle.spawn(async move {
                                    orch.run_worker_lifecycle(&tid_run, None, extra_note).await;
                                });
                            }
                            return Ok(format!("已放行高危审批「{}」，后台隔离 Worker 已启动执行", task.title));
                        }

                        let mut extra = String::new();
                        if let Some(ref mut wt) = task.worktree {
                            if !wt.merged {
                                let pre_merge_head = head_commit_sha(std::path::Path::new(&wt.repo_cwd));
                                match merge_and_cleanup_worktree(wt, &format!("focusdeck: {}", task.title)) {
                                    Ok(m) => {
                                        wt.merged = true;
                                        extra = format!("；{}", m);
                                        if let Some(prev_head) = pre_merge_head {
                                            if let Ok(mut undo_slot) = self.last_l2_merge_undo.lock() {
                                                *undo_slot = Some(super::L2MergeUndoRecord {
                                                    outbox_id: item.id.clone(),
                                                    task_id: task.id.clone(),
                                                    task_title: task.title.clone(),
                                                    repo_cwd: std::path::PathBuf::from(&wt.repo_cwd),
                                                    prev_head,
                                                    merged_at: Instant::now(),
                                                });
                                            }
                                        }
                                        let bid = self.active_memory_bank_id();
                                        let btag = format!("branch:{}", wt.branch);
                                        if let Ok(promoted) = self.store.merge_branch_memories_to_main(&bid, &btag) {
                                            if promoted > 0 {
                                                let _ = self.store.refresh_living_pages(&bid, "Worktree 拍板合并回流");
                                                extra.push_str(&format!("（分支记忆已回流 {} 条）", promoted));
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        // NEVER mark task as Done or outbox as acted when Worktree merge fails!
                                        task.status = TaskStatus::NeedsReview;
                                        task.last_summary = format!("Worktree 合并失败（请先解决冲突再拍板）：{}", e);
                                        task.updated_at = Utc::now().to_rfc3339();
                                        let _ = self.store.save_task(&task);
                                        item.action_note = Some(format!("合并冲突未完成: {}", e));
                                        item.updated_at = Utc::now().to_rfc3339();
                                        let _ = self.store.save_outbox(&item);
                                        return Err(anyhow::anyhow!(
                                            "Worktree 合并失败，任务「{}」保持待拍板状态，未标为 Done：{}",
                                            task.title,
                                            e
                                        ));
                                    }
                                }
                            }
                        }
                        item.status = "acted".into();
                        item.action_note = Some(note.to_string());
                        item.updated_at = Utc::now().to_rfc3339();
                        self.store.save_outbox(&item)?;
                        task.status = TaskStatus::Done;
                        task.updated_at = Utc::now().to_rfc3339();
                        self.store.save_task(&task)?;
                        self.record_companion_merit(
                            CompanionAction::Celebrating,
                            40,
                            GeneAxis::Command,
                            Some(&format!("拍板通过「{}」", task.title)),
                        );
                        return Ok(format!("已拍板放行「{}」{}", task.title, extra));
                    }
                    "rework" => {
                        item.status = "acted".into();
                        item.action_note = Some(note.to_string());
                        item.updated_at = Utc::now().to_rfc3339();
                        self.store.save_outbox(&item)?;
                        if !note.trim().is_empty() {
                            let _ = self.add_pet_taste_rule(note, &format!("L2 打回学习: {}", task.title));
                        }
                        task.rework_count += 1;
                        task.escalated = true;
                        task.status = TaskStatus::Reworking;
                        self.store.save_task(&task)?;
                        self.record_companion_merit(
                            CompanionAction::Comforting,
                            8,
                            GeneAxis::Explore,
                            None,
                        );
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
                        item.status = "dismissed".into();
                        item.action_note = Some(note.to_string());
                        item.updated_at = Utc::now().to_rfc3339();
                        self.store.save_outbox(&item)?;
                        // XyzCode defense: dismissing a stale L2 card MUST NOT kill an already-restarted active worker!
                        if task.status.is_active() {
                            return Ok(format!(
                                "已关闭过期拍板卡，当前仍在活跃运行的 Worker「{}」未受影响",
                                task.title
                            ));
                        }
                        task.status = TaskStatus::Stopped;
                        if let Some(ref wt) = task.worktree {
                            let bid = self.active_memory_bank_id();
                            let why = if note.trim().is_empty() {
                                "拍板台主动止损废弃该实验分支"
                            } else {
                                let _ = self.add_pet_taste_rule(note, &format!("L2 止损学习: {}", task.title));
                                note.trim()
                            };
                            let _ = self.store.archive_branch_as_dead_end(&bid, &wt.branch, why);
                        }
                        self.store.save_task(&task)?;
                        return Ok(format!("已忽略并止损「{}」", task.title));
                    }
                }
            }
        }
        item.status = if decision == "dismiss" { "dismissed" } else { "acted" }.into();
        item.action_note = Some(note.to_string());
        item.updated_at = Utc::now().to_rfc3339();
        self.store.save_outbox(&item)?;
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

    /// v3.5: Loads real isolated Worktree diffs for an L2 Outbox approval card so users never "blind-approve".
    pub fn inspect_outbox_diff(&self, outbox_id: &str) -> Vec<FileDiff> {
        let Some(item) = self.store.get_outbox(outbox_id) else {
            return vec![];
        };
        if let Some(ref tid) = item.task_id {
            if let Some(task) = self.store.get_task(tid) {
                if let Some(ref wt) = task.worktree {
                    let wt_diffs = get_worktree_review_diff(wt);
                    if !wt_diffs.is_empty() {
                        return wt_diffs;
                    }
                }
                let task_cwd = std::path::PathBuf::from(&task.cwd);
                if task_cwd.exists() {
                    return get_workspace_diff(&task_cwd).2;
                }
            }
        }
        vec![]
    }

    /// v3.5: Returns `(task_title, remaining_secs)` if a recent L2 Worktree merge is still within the 15s Undo window.
    pub fn active_l2_merge_undo(&self) -> Option<(String, u64)> {
        let guard = self.last_l2_merge_undo.lock().ok()?;
        let rec = guard.as_ref()?;
        let elapsed = rec.merged_at.elapsed().as_secs();
        if elapsed < 15 {
            Some((rec.task_title.clone(), 15 - elapsed))
        } else {
            None
        }
    }

    /// v3.5: 15-second Undo Safety Net — safely rolls back the immediately-preceding L2 merge
    /// and restores the task & outbox card to `NeedsReview` / `unread`.
    pub fn undo_last_l2_merge(&self) -> Result<String, String> {
        let rec = self
            .last_l2_merge_undo
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .ok_or_else(|| "当前没有可撤销的近期 L2 合并".to_string())?;
        if rec.merged_at.elapsed().as_secs() > 20 {
            return Err("撤销窗口已过，请使用 Git 检查点手动回滚".into());
        }
        let git_msg = rollback_merge_to_commit(&rec.repo_cwd, &rec.prev_head)?;
        if let Some(mut task) = self.store.get_task(&rec.task_id) {
            task.status = TaskStatus::NeedsReview;
            if let Some(ref mut wt) = task.worktree {
                wt.merged = false;
            }
            task.last_summary = format!("已撤销本次拍板合并（{}），等待重新决策。", git_msg);
            task.updated_at = Utc::now().to_rfc3339();
            let _ = self.store.save_task(&task);
        }
        if let Some(mut item) = self.store.get_outbox(&rec.outbox_id) {
            item.status = "unread".into();
            item.action_note = Some("用户已撤销上次放行合并".into());
            item.updated_at = Utc::now().to_rfc3339();
            let _ = self.store.save_outbox(&item);
        }
        Ok(format!("已撤销「{}」的拍板合并：{}", rec.task_title, git_msg))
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
        let de_hits: u32 = self
            .store
            .list_dead_ends()
            .iter()
            .map(|d| d.hit_count)
            .sum::<u32>()
            .saturating_add(self.total_dead_end_intercepts.load(Ordering::Relaxed) as u32);
        compute_real_roi(&tasks, de_hits, self.aci_chars_saved.load(Ordering::Relaxed))
    }

    pub fn generate_zero_token_digest(&self) -> String {
        let tasks = self.store.list_tasks();
        let roi = self.compute_roi();
        let done: Vec<&Task> = tasks.iter().filter(|t| t.status == TaskStatus::Done).collect();
        let review = tasks.iter().filter(|t| t.status == TaskStatus::NeedsReview).count();
        let stalled = tasks.iter().filter(|t| t.status == TaskStatus::Stalled).count();
        let mut md = format!(
            "# XyzCode 零 Token 工作日报 ({})\n\n",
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

}
