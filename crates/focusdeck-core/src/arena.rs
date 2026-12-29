//! P1-7: Multi-Model Parallel A/B Arena Racing + Real Cost/Pass Leaderboard.
//!
//! Dispatches the EXACT same prompt to 2 configured BYOK providers/models simultaneously in two
//! isolated Git Worktrees, compares their test pass status, Diff footprint, weighted tau cost,
//! lets the owner adopt the winner in 1 click (auto-cleaning the losing worktree), and maintains
//! a persistent repository-specific model leaderboard!

use crate::git::{
    delete_git_branch_force, get_workspace_diff, merge_and_cleanup_worktree, remove_git_worktree,
};
use crate::store::FocusStore;
use crate::types::{Task, TaskStatus};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

const ARENA_RACES_KEY: &str = "arena_races_json";
const ARENA_LEADERBOARD_KEY: &str = "arena_leaderboard_json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaContender {
    pub slot_label: String, // "A" or "B"
    pub provider_id: String,
    pub model_label: String,
    pub task_id: String,
    pub worktree_path: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaRace {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub contender_a: ArenaContender,
    pub contender_b: ArenaContender,
    pub winner_slot: Option<String>, // Some("A") | Some("B") | None
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaLiveMetrics {
    pub status: TaskStatus,
    pub weighted_tau: u64,
    pub changed_files: usize,
    pub additions: usize,
    pub deletions: usize,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaModelStat {
    pub model_label: String,
    pub wins: u32,
    pub races: u32,
    pub total_tau: u64,
}

impl ArenaModelStat {
    pub fn win_rate_pct(&self) -> u32 {
        if self.races == 0 {
            0
        } else {
            ((self.wins as f64 / self.races as f64) * 100.0).round() as u32
        }
    }

    pub fn avg_tau(&self) -> u64 {
        if self.races == 0 {
            0
        } else {
            self.total_tau / self.races as u64
        }
    }
}

pub fn load_arena_races(store: &FocusStore) -> Vec<ArenaRace> {
    store
        .get_meta(ARENA_RACES_KEY)
        .and_then(|raw| serde_json::from_str::<Vec<ArenaRace>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_arena_races(store: &FocusStore, races: &[ArenaRace]) -> anyhow::Result<()> {
    let trimmed: Vec<_> = races.iter().take(20).cloned().collect();
    store.set_meta(ARENA_RACES_KEY, &serde_json::to_string(&trimmed)?)
}

pub fn load_arena_leaderboard(store: &FocusStore) -> Vec<ArenaModelStat> {
    let mut list: Vec<ArenaModelStat> = store
        .get_meta(ARENA_LEADERBOARD_KEY)
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    list.sort_by(|a, b| b.wins.cmp(&a.wins).then_with(|| a.avg_tau().cmp(&b.avg_tau())));
    list
}

fn record_leaderboard_outcome(
    store: &FocusStore,
    winner_model: &str,
    winner_tau: u64,
    loser_model: &str,
    loser_tau: u64,
) {
    let mut list = load_arena_leaderboard(store);
    let mut bump = |label: &str, won: bool, tau: u64| {
        if let Some(item) = list.iter_mut().find(|x| x.model_label == label) {
            item.races += 1;
            if won {
                item.wins += 1;
            }
            item.total_tau += tau;
        } else {
            list.push(ArenaModelStat {
                model_label: label.to_string(),
                wins: if won { 1 } else { 0 },
                races: 1,
                total_tau: tau,
            });
        }
    };
    bump(winner_model, true, winner_tau);
    bump(loser_model, false, loser_tau);
    let _ = store.set_meta(
        ARENA_LEADERBOARD_KEY,
        &serde_json::to_string(&list).unwrap_or_default(),
    );
}

pub fn register_arena_race(
    store: &FocusStore,
    title: &str,
    prompt: &str,
    task_a: &Task,
    prov_a_id: &str,
    task_b: &Task,
    prov_b_id: &str,
) -> anyhow::Result<ArenaRace> {
    let race = ArenaRace {
        id: format!("arena_{}", &Uuid::new_v4().to_string()[..8]),
        title: title.trim().to_string(),
        prompt: prompt.trim().to_string(),
        contender_a: ArenaContender {
            slot_label: "A".into(),
            provider_id: prov_a_id.to_string(),
            model_label: task_a.routed_model.clone(),
            task_id: task_a.id.clone(),
            worktree_path: task_a.worktree.as_ref().map(|w| w.worktree_path.clone()),
            branch: task_a.worktree.as_ref().map(|w| w.branch.clone()),
        },
        contender_b: ArenaContender {
            slot_label: "B".into(),
            provider_id: prov_b_id.to_string(),
            model_label: task_b.routed_model.clone(),
            task_id: task_b.id.clone(),
            worktree_path: task_b.worktree.as_ref().map(|w| w.worktree_path.clone()),
            branch: task_b.worktree.as_ref().map(|w| w.branch.clone()),
        },
        winner_slot: None,
        created_at: Utc::now().to_rfc3339(),
    };
    let mut races = load_arena_races(store);
    races.insert(0, race.clone());
    save_arena_races(store, &races)?;
    Ok(race)
}

pub fn inspect_contender_metrics(store: &FocusStore, contender: &ArenaContender) -> ArenaLiveMetrics {
    let Some(t) = store.get_task(&contender.task_id) else {
        return ArenaLiveMetrics {
            status: TaskStatus::Stopped,
            weighted_tau: 0,
            changed_files: 0,
            additions: 0,
            deletions: 0,
            summary: "任务记录已清理".into(),
        };
    };
    let mut changed_files = 0usize;
    let mut additions = 0usize;
    let mut deletions = 0usize;
    if let Some(ref wt_path) = contender.worktree_path {
        let p = Path::new(wt_path);
        if p.exists() {
            let (_, _, diffs) = get_workspace_diff(p);
            changed_files = diffs.len();
            additions = diffs.iter().map(|d| d.additions).sum();
            deletions = diffs.iter().map(|d| d.deletions).sum();
        }
    }
    ArenaLiveMetrics {
        status: t.status,
        weighted_tau: t.token_ledger.weighted_tau,
        changed_files,
        additions,
        deletions,
        summary: t.last_summary,
    }
}

/// Adopts either `"A"` or `"B"` as the Arena winner:
/// - Merges winner worktree (if isolated & present), cleans up loser worktree
/// - Updates both tasks & records the win in the persistent Cost/Pass Arena Leaderboard!
pub fn adopt_arena_winner(
    store: &FocusStore,
    repo_cwd: &Path,
    race_id: &str,
    winner_slot: &str,
) -> Result<String, String> {
    let mut races = load_arena_races(store);
    let Some(race) = races.iter_mut().find(|r| r.id == race_id) else {
        return Err(format!("未找到赛马场次: {}", race_id));
    };
    if let Some(ref existing) = race.winner_slot {
        return Err(format!("该赛马场次已采纳 {} 槽位胜者，禁止重复采纳刷榜", existing));
    }
    let normalized_slot = winner_slot.trim().to_ascii_uppercase();
    let (win, lose) = match normalized_slot.as_str() {
        "A" => (&race.contender_a, &race.contender_b),
        "B" => (&race.contender_b, &race.contender_a),
        _ => return Err(format!("无效的赛马胜者槽位 `{}`（仅允许 A 或 B）", winner_slot)),
    };

    let win_task = store.get_task(&win.task_id);
    let lose_task = store.get_task(&lose.task_id);
    let win_tau = win_task.as_ref().map(|t| t.token_ledger.weighted_tau).unwrap_or(0);
    let lose_tau = lose_task.as_ref().map(|t| t.token_ledger.weighted_tau).unwrap_or(0);

    let mut notes = Vec::new();
    if let Some(mut wt_task) = win_task {
        if let Some(ref mut wt) = wt_task.worktree {
            if Path::new(&wt.worktree_path).exists() && !wt.merged {
                match merge_and_cleanup_worktree(wt, &format!("arena winner [{}]: {}", win.model_label, race.title)) {
                    Ok(m) => {
                        wt.merged = true;
                        notes.push(m);
                    }
                    Err(e) => notes.push(format!("胜者分支保留待手动合并: {}", e)),
                }
            }
        }
        wt_task.status = TaskStatus::Done;
        wt_task.updated_at = Utc::now().to_rfc3339();
        let _ = store.save_task(&wt_task);
    }

    if let Some(mut lt_task) = lose_task {
        if let Some(ref wt) = lt_task.worktree {
            if Path::new(&wt.worktree_path).exists() {
                let _ = remove_git_worktree(repo_cwd, &wt.worktree_path);
            }
            let _ = delete_git_branch_force(repo_cwd, &wt.branch);
            notes.push(format!("已清理败者 Worktree 与分支 ({})", wt.branch));
        }
        lt_task.status = TaskStatus::Stopped;
        lt_task.updated_at = Utc::now().to_rfc3339();
        let _ = store.save_task(&lt_task);
    }

    race.winner_slot = Some(win.slot_label.clone());
    record_leaderboard_outcome(store, &win.model_label, win_tau, &lose.model_label, lose_tau);
    let win_lbl = win.model_label.clone();
    let _ = save_arena_races(store, &races);

    Ok(format!(
        "已采纳 {} 槽位胜者「{}」并计入排行榜{}",
        normalized_slot,
        win_lbl,
        if notes.is_empty() {
            String::new()
        } else {
            format!(" · {}", notes.join("；"))
        }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ComputeSpec, TokenLedger};

    #[test]
    fn test_adopt_arena_winner_blocks_invalid_slot_and_duplicate_adoption() {
        let dir = std::env::temp_dir().join(format!("xyz_arena_t_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = FocusStore::open(&dir.join("db.sqlite")).unwrap();

        let mk_task = |id: &str, model: &str| Task {
            id: id.into(),
            session_id: "sess_1".into(),
            title: "t".into(),
            cwd: dir.to_string_lossy().to_string(),
            prompt: "p".into(),
            acceptance_criteria: String::new(),
            expected_files: vec![],
            check_commands: vec![],
            status: TaskStatus::Done,
            rework_count: 0,
            escalated: false,
            defect_history: vec![],
            token_ledger: TokenLedger::default(),
            token_cap_tau: 100_000,
            routed_model: model.into(),
            compute_spec: ComputeSpec::default(),
            worktree: None,
            last_summary: String::new(),
            last_diagnosis: None,
            live_heartbeat: None,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        };
        let ta = mk_task("t_a", "model-a");
        let tb = mk_task("t_b", "model-b");
        store.save_task(&ta).unwrap();
        store.save_task(&tb).unwrap();

        let race = register_arena_race(&store, "race1", "prompt", &ta, "pa", &tb, "pb").unwrap();
        assert!(adopt_arena_winner(&store, &dir, &race.id, "C").is_err());
        assert!(adopt_arena_winner(&store, &dir, &race.id, "A").is_ok());
        assert!(adopt_arena_winner(&store, &dir, &race.id, "A").is_err());
        let lb = load_arena_leaderboard(&store);
        let stat_a = lb.iter().find(|s| s.model_label == "model-a").unwrap();
        assert_eq!(stat_a.wins, 1);
        assert_eq!(stat_a.races, 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
