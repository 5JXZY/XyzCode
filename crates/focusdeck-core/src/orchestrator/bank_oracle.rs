//! Context Bank (#shortcut + L0 Distill + Habits) & Task Oracle / Speculative Next-Move orchestration.

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, GeneAxis};
use crate::context_bank::{
    builtin_domain_packs, compose_context_bundle, distill_context_l0, find_duplicate_bank_pairs,
    normalize_shortcut, rank_bank_entries, BankCategory, BankEntry, DistillReport,
    DuplicateBankPair, HabitCandidate,
};
use crate::oracle::{
    compare_draft_scenarios, evaluate_next_speculative_move, predict_task, MoveCondition,
    MoveStatus, NextMoveDecision, OracleCalibration, OracleScenario, SpeculativeMove,
    TaskPrediction,
};
use crate::pet_ecosystem::{evaluate_pet_achievements, mark_daily_delight, DailyTaskKind, PetSkill};
use crate::pet_retention::evaluate_secret_recipes;
use anyhow::Result;
use chrono::{Timelike, Utc};
use std::path::{Path, PathBuf};
use uuid::Uuid;

impl FocusOrchestrator {
    // Context Bank: Cross-Session Reusable Assets, L0 Distiller & Habit Engine
    // ========================================================================

    pub fn list_bank_entries(&self) -> Vec<BankEntry> {
        self.store.list_bank_entries()
    }

    pub fn search_bank_entries(&self, query: &str, limit: usize) -> Vec<BankEntry> {
        let ws = self.workspace_dir().to_string_lossy().to_string();
        rank_bank_entries(&self.store.list_bank_entries(), query, Some(&ws), limit)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_bank_entry(
        &self,
        existing_id: Option<&str>,
        shortcut: &str,
        title: &str,
        category: BankCategory,
        content: &str,
        scope_current_repo: bool,
        tags: Vec<String>,
        pinned: bool,
        distilled_from_chars: usize,
    ) -> Result<BankEntry> {
        let now = Utc::now().to_rfc3339();
        let prev = existing_id
            .and_then(|eid| self.store.list_bank_entries().into_iter().find(|e| e.id == eid));
        let clean_title = if title.trim().is_empty() {
            content.trim().chars().take(24).collect::<String>()
        } else {
            title.trim().to_string()
        };
        let sc = normalize_shortcut(shortcut, &clean_title);
        let scope_workspace = if scope_current_repo {
            Some(self.workspace_dir().to_string_lossy().to_string())
        } else {
            None
        };
        let mut revisions = prev.as_ref().map(|p| p.revisions.clone()).unwrap_or_default();
        if let Some(ref p_old) = prev {
            if p_old.content.trim() != content.trim() {
                let mut snap = p_old.clone();
                snap.push_revision("编辑前自动快照");
                revisions = snap.revisions;
            }
        }
        let final_tags = if tags.is_empty() {
            prev.as_ref().map(|p| p.tags.clone()).unwrap_or_default()
        } else {
            tags
        };
        let entry = BankEntry {
            id: prev
                .as_ref()
                .map(|p| p.id.clone())
                .unwrap_or_else(|| format!("bank_{}", &Uuid::new_v4().to_string()[..8])),
            shortcut: sc,
            title: clean_title,
            category,
            content: content.trim().to_string(),
            distilled_from_chars: if distilled_from_chars > 0 {
                distilled_from_chars
            } else {
                content.trim().chars().count()
            },
            scope_workspace,
            tags: final_tags,
            pinned,
            use_count: prev.as_ref().map(|p| p.use_count).unwrap_or(0),
            last_used_at: prev.as_ref().and_then(|p| p.last_used_at.clone()),
            revisions,
            created_at: prev.as_ref().map(|p| p.created_at.clone()).unwrap_or_else(|| now.clone()),
            updated_at: now,
        };
        self.store.upsert_bank_entry(&entry)?;
        self.record_companion_merit(
            CompanionAction::Compacting,
            6,
            GeneAxis::Guard,
            Some(&format!("存入上下文银行 #{}", entry.shortcut)),
        );
        Ok(entry)
    }

    /// One-click L0 "抽丝剥茧" distill & deposit raw session text into Context Bank.
    pub fn distill_and_save_to_bank(
        &self,
        title: &str,
        raw_text: &str,
        category: BankCategory,
        scope_current_repo: bool,
    ) -> Result<(BankEntry, DistillReport)> {
        let report = distill_context_l0(raw_text);
        let entry = self.save_bank_entry(
            None,
            "",
            title,
            category,
            &report.distilled_text,
            scope_current_repo,
            vec!["抽丝剥茧".into()],
            false,
            report.original_chars,
        )?;
        Ok((entry, report))
    }

    pub fn withdraw_bank_entry(&self, id: &str) -> Option<BankEntry> {
        let entry = self.store.bump_bank_use(id)?;
        let mut st = self.companion_state();
        if st.adopted {
            st.bank_uses_count = st.bank_uses_count.saturating_add(1);
            let _ = mark_daily_delight(&mut st, DailyTaskKind::Bank);
            let _ = evaluate_secret_recipes(&mut st, chrono::Local::now().hour());
            let _ = evaluate_pet_achievements(&mut st);
            let _ = self.save_companion_state(&st);
        }
        self.record_companion_merit(CompanionAction::Exploring, 3, GeneAxis::Explore, None);
        Some(entry)
    }

    pub fn toggle_bank_pin(&self, id: &str) -> Result<bool> {
        if let Some(mut e) = self.store.list_bank_entries().into_iter().find(|x| x.id == id) {
            e.pinned = !e.pinned;
            e.updated_at = Utc::now().to_rfc3339();
            self.store.upsert_bank_entry(&e)?;
            return Ok(e.pinned);
        }
        Ok(false)
    }

    pub fn delete_bank_entry(&self, id: &str) -> Result<()> {
        self.store.delete_bank_entry(id)
    }

    pub fn query_bank_ranked(&self, query: &str, limit: usize) -> Vec<BankEntry> {
        let all = self.store.list_bank_entries();
        let ws = self.workspace_dir().to_string_lossy().to_string();
        rank_bank_entries(&all, query, Some(&ws), limit)
    }

    pub fn list_habit_candidates(&self) -> Vec<HabitCandidate> {
        let existing_contents: Vec<String> = self
            .store
            .list_bank_entries()
            .into_iter()
            .map(|e| e.content.to_lowercase())
            .collect();
        self.store
            .list_habit_candidates(3)
            .into_iter()
            .filter(|h| !existing_contents.iter().any(|c| c.contains(&h.phrase.to_lowercase())))
            .collect()
    }

    pub fn promote_habit_to_bank(&self, phrase: &str, shortcut: &str) -> Result<BankEntry> {
        let title: String = phrase.chars().take(20).collect();
        let entry = self.save_bank_entry(
            None,
            shortcut,
            &title,
            BankCategory::Snippet,
            phrase,
            false,
            vec!["习惯沉淀".into()],
            false,
            phrase.chars().count(),
        )?;
        let _ = self.store.dismiss_habit_phrase(phrase);
        Ok(entry)
    }

    pub fn dismiss_habit(&self, phrase: &str) -> Result<()> {
        self.store.dismiss_habit_phrase(phrase)
    }

    /// Exports shareable `context-bank.json` for teammates (zero secrets!).
    pub fn export_bank_json(&self, custom_path: Option<&Path>) -> Result<PathBuf> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("context-bank.json"));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let entries = self.store.list_bank_entries();
        std::fs::write(&path, serde_json::to_string_pretty(&entries)?)?;
        Ok(path)
    }

    /// Imports shared `context-bank.json` from teammates (upserts cleanly without duplicates).
    pub fn import_bank_json(&self, custom_path: Option<&Path>) -> Result<usize> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("context-bank.json"));
        let raw = std::fs::read_to_string(&path)?;
        let entries: Vec<BankEntry> = serde_json::from_str(&raw)?;
        let count = entries.len();
        for e in entries {
            self.store.upsert_bank_entry(&e)?;
        }
        Ok(count)
    }

    // ========================================================================
    // Task Oracle (0-Token EWMA Prediction) & Speculative Next-Move Queue
    // ========================================================================

    pub fn oracle_calibration(&self) -> OracleCalibration {
        self.store
            .get_meta("oracle_calibration")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn record_oracle_observation(
        &self,
        predicted_p50_secs: u64,
        actual_secs: u64,
        file_count: usize,
        predicted_pass_pct: u32,
        actual_passed: bool,
    ) {
        let mut cal = self.oracle_calibration();
        cal.record_observation(
            predicted_p50_secs,
            actual_secs,
            file_count,
            predicted_pass_pct,
            actual_passed,
        );
        if let Ok(raw) = serde_json::to_string(&cal) {
            let _ = self.store.set_meta("oracle_calibration", &raw);
        }
    }

    pub fn predict_task_oracle(&self, task: &crate::types::Task) -> TaskPrediction {
        let cal = self.oracle_calibration();
        let traces = self.store.list_traces(30);
        let dead_ends = self.store.list_dead_ends();
        predict_task(task, &traces, &dead_ends, &cal)
    }

    pub fn enqueue_speculative_move(
        &self,
        target_id: &str,
        condition: MoveCondition,
        prompt: &str,
    ) -> Result<SpeculativeMove> {
        let clean = prompt.trim();
        if clean.is_empty() {
            return Err(anyhow::anyhow!("提前出招内容不能为空"));
        }
        let existing = self.store.list_speculative_moves(Some(target_id));
        let next_step = existing
            .iter()
            .filter(|m| m.status == MoveStatus::Pending)
            .map(|m| m.step_order)
            .max()
            .unwrap_or(0)
            + 1;
        let now = Utc::now().to_rfc3339();
        let mv = SpeculativeMove {
            id: format!("mv_{}", &Uuid::new_v4().to_string()[..8]),
            target_id: target_id.to_string(),
            step_order: next_step,
            condition,
            status: MoveStatus::Pending,
            prompt: clean.to_string(),
            trigger_note: None,
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.save_speculative_move(&mv)?;
        self.record_companion_merit(
            CompanionAction::Thinking,
            4,
            GeneAxis::Command,
            Some(&format!("提前预排 Step +{} ({})", next_step, condition.short_tag())),
        );
        Ok(mv)
    }

    pub fn list_speculative_moves(&self, target_id: Option<&str>) -> Vec<SpeculativeMove> {
        self.store.list_speculative_moves(target_id)
    }

    pub fn cancel_speculative_move(&self, move_id: &str) -> Result<()> {
        self.store.delete_speculative_move(move_id)
    }

    /// Unfreezes a circuit-broken speculative move back to `Pending` after human inspection.
    pub fn unfreeze_speculative_move(&self, move_id: &str) -> Result<bool> {
        let mut moves = self.store.list_speculative_moves(None);
        if let Some(m) = moves.iter_mut().find(|x| x.id == move_id && x.status == MoveStatus::Frozen) {
            m.status = MoveStatus::Pending;
            m.trigger_note = Some("用户人工核查后已解冻恢复待触发".into());
            m.updated_at = Utc::now().to_rfc3339();
            self.store.save_speculative_move(m)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Promotes a queued speculative move to `step_order = 1` (bumps earlier pending moves down cleanly).
    pub fn promote_speculative_move_first(&self, move_id: &str) -> Result<()> {
        let all = self.store.list_speculative_moves(None);
        let Some(target) = all.iter().find(|x| x.id == move_id).cloned() else {
            return Ok(());
        };
        let mut sibling_moves: Vec<SpeculativeMove> = all
            .into_iter()
            .filter(|x| x.target_id == target.target_id && x.status == MoveStatus::Pending)
            .collect();
        sibling_moves.sort_by_key(|m| if m.id == move_id { 0 } else { m.step_order + 1 });
        let now = Utc::now().to_rfc3339();
        for (idx, mut m) in sibling_moves.into_iter().enumerate() {
            m.step_order = (idx + 1) as u32;
            m.updated_at = now.clone();
            self.store.save_speculative_move(&m)?;
        }
        Ok(())
    }

    /// Evaluates conditional branch gates on a target's speculative moves after a turn ends.
    pub fn apply_speculative_gate(
        &self,
        target_id: &str,
        turn_passed: bool,
        circuit_broken: bool,
    ) -> Option<SpeculativeMove> {
        let mut moves = self.store.list_speculative_moves(Some(target_id));
        match evaluate_next_speculative_move(&moves, turn_passed, circuit_broken) {
            NextMoveDecision::FreezeAll(ids) => {
                let now = Utc::now().to_rfc3339();
                for m in moves.iter_mut().filter(|m| ids.contains(&m.id)) {
                    m.status = MoveStatus::Frozen;
                    m.trigger_note = Some("触发安全/契约熔断，已自动冻结防错误放大".into());
                    m.updated_at = now.clone();
                    let _ = self.store.save_speculative_move(m);
                }
                None
            }
            NextMoveDecision::AutoDispatch(mid) => {
                if let Some(m) = moves.iter_mut().find(|x| x.id == mid) {
                    m.status = MoveStatus::Dispatched;
                    m.trigger_note = Some(if turn_passed {
                        "本轮绿灯通过 -> 0 秒自动衔接执行".into()
                    } else {
                        "本轮未通过 -> 自动触发预排 B 方案兜底".into()
                    });
                    m.updated_at = Utc::now().to_rfc3339();
                    let cloned = m.clone();
                    let _ = self.store.save_speculative_move(&cloned);
                    let mut cal = self.oracle_calibration();
                    cal.total_tau_saved_by_prequeue = cal.total_tau_saved_by_prequeue.saturating_add(2_400);
                    if let Ok(raw) = serde_json::to_string(&cal) {
                        let _ = self.store.set_meta("oracle_calibration", &raw);
                    }
                    let mut st = self.companion_state();
                    if st.adopted {
                        st.oracle_combos_count = st.oracle_combos_count.saturating_add(1);
                        if st.unlocked_skills.contains(&PetSkill::OracleTuner) {
                            st.stardust = st.stardust.saturating_add(10);
                        }
                        let _ = evaluate_secret_recipes(&mut st, chrono::Local::now().hour());
                        let _ = evaluate_pet_achievements(&mut st);
                        let _ = self.save_companion_state(&st);
                    }
                    self.record_companion_merit(
                        CompanionAction::Celebrating,
                        15,
                        GeneAxis::Command,
                        Some(&format!("预言连招触发 Step +{}", cloned.step_order)),
                    );
                    return Some(cloned);
                }
                None
            }
            NextMoveDecision::ReadyDraft(_) | NextMoveDecision::None => None,
        }
    }

    // ---- v2.3 Context Bank 2.0 & Task Oracle 2.0 Methods ----

    /// Restores a BankEntry back to a saved historical revision snapshot (1-click rollback!).
    pub fn restore_bank_entry_revision(&self, id: &str, rev_idx: usize) -> Result<BankEntry, String> {
        let mut entry = self
            .store
            .list_bank_entries()
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| "未找到该上下文银行条目".to_string())?;
        let target_content = entry
            .revisions
            .get(rev_idx)
            .map(|r| r.content.clone())
            .ok_or_else(|| "历史快照索引超出范围".to_string())?;
        entry.push_revision("回滚前自动备份");
        entry.content = target_content;
        entry.updated_at = Utc::now().to_rfc3339();
        self.store.upsert_bank_entry(&entry).map_err(|e| e.to_string())?;
        Ok(entry)
    }

    /// 1-click installs a curated built-in domain Context Bank pack (skipping existing shortcuts).
    pub fn install_bank_domain_pack(&self, pack_id: &str) -> Result<usize, String> {
        let pack = builtin_domain_packs()
            .iter()
            .find(|p| p.id == pack_id)
            .ok_or_else(|| format!("未找到行业资产包: {}", pack_id))?;
        let existing: std::collections::HashSet<String> = self
            .store
            .list_bank_entries()
            .into_iter()
            .map(|e| e.shortcut.to_lowercase())
            .collect();
        let mut added = 0usize;
        for (sc, title, cat, content) in pack.entries {
            if existing.contains(&sc.to_lowercase()) {
                continue;
            }
            self.save_bank_entry(
                None,
                sc,
                title,
                *cat,
                content,
                false,
                vec![pack.id.to_string()],
                false,
                content.chars().count(),
            )
            .map_err(|e| e.to_string())?;
            added += 1;
        }
        Ok(added)
    }

    /// 0-Token Jaccard similarity detector for redundant Context Bank entries.
    pub fn find_bank_duplicates(&self) -> Vec<DuplicateBankPair> {
        find_duplicate_bank_pairs(&self.store.list_bank_entries())
    }

    /// Merges two duplicate bank entries: preserves primary, merges use_count, archives secondary content as revision, deletes duplicate.
    pub fn merge_duplicate_bank_entries(&self, keep_id: &str, drop_id: &str) -> Result<String, String> {
        if keep_id == drop_id {
            return Err("不能将同一上下文资产与自身合并".into());
        }
        let all = self.store.list_bank_entries();
        let mut keep = all
            .iter()
            .find(|e| e.id == keep_id)
            .cloned()
            .ok_or_else(|| "未找到保留条目".to_string())?;
        let drop_e = all
            .iter()
            .find(|e| e.id == drop_id)
            .cloned()
            .ok_or_else(|| "未找到待合并重复条目".to_string())?;
        keep.use_count = keep.use_count.saturating_add(drop_e.use_count);
        keep.revisions.insert(
            0,
            crate::context_bank::BankRevision {
                saved_at: Utc::now().format("%m-%d %H:%M").to_string(),
                content: drop_e.content.clone(),
                note: format!("合并自 #{}", drop_e.shortcut),
            },
        );
        keep.revisions.truncate(5);
        keep.updated_at = Utc::now().to_rfc3339();
        self.store.upsert_bank_entry(&keep).map_err(|e| e.to_string())?;
        self.store.delete_bank_entry(drop_id).map_err(|e| e.to_string())?;
        Ok(format!(
            "已合并重复资产 #{} -> #{}（累计复用 {} 次，旧版内容已存历史快照）",
            drop_e.shortcut, keep.shortcut, keep.use_count
        ))
    }

    /// Composes multiple selected bank entries into a structured bundle and records usage.
    pub fn compose_bank_bundle(&self, ids: &[String]) -> (String, usize) {
        let all = self.store.list_bank_entries();
        let (txt, tok) = compose_context_bundle(&all, ids);
        for id in ids {
            let _ = self.withdraw_bank_entry(id);
        }
        (txt, tok)
    }

    /// Task Oracle 2.0: 0-Token 3-Strategy What-If Scenario Comparator for a draft prompt.
    pub fn compare_oracle_scenarios(
        &self,
        prompt: &str,
        expected_files: &[String],
        check_commands: &[String],
    ) -> Vec<OracleScenario> {
        let cal = self.oracle_calibration();
        let dead_ends = self.store.list_dead_ends();
        compare_draft_scenarios(prompt, expected_files, check_commands, &dead_ends, &cal)
    }

    /// Packs current pending speculative queue into a reusable Context Bank combo asset.
    pub fn save_speculative_queue_to_bank(&self, target_id: &str, title: &str) -> Result<BankEntry, String> {
        let moves: Vec<_> = self
            .list_speculative_moves(Some(target_id))
            .into_iter()
            .filter(|m| matches!(m.status, MoveStatus::Pending | MoveStatus::Frozen))
            .collect();
        if moves.is_empty() {
            return Err("当前队列暂无待触发预排招式可打包".into());
        }
        let body = moves
            .iter()
            .map(|m| format!("[Step +{} · {}] {}", m.step_order, m.condition.short_tag(), m.prompt))
            .collect::<Vec<_>>()
            .join("\n");
        let clean_title = if title.trim().is_empty() {
            format!("预言连招包 ({}步)", moves.len())
        } else {
            title.trim().to_string()
        };
        let existing_sc: std::collections::HashSet<String> = self
            .store
            .list_bank_entries()
            .into_iter()
            .map(|e| e.shortcut.to_lowercase())
            .collect();
        let mut sc = "oracle-combo".to_string();
        if existing_sc.contains(&sc) {
            for n in 2..=99 {
                let cand = format!("oracle-combo-{}", n);
                if !existing_sc.contains(&cand) {
                    sc = cand;
                    break;
                }
            }
        }
        self.save_bank_entry(
            None,
            &sc,
            &clean_title,
            BankCategory::SessionPattern,
            &body,
            false,
            vec!["oracle".into(), "连招".into()],
            false,
            body.chars().count(),
        )
        .map_err(|e| e.to_string())
    }
}
