//! XyzCode v3.3 GitHub Issue & PR Smart Radar Orchestrator Facade:
//! - Encrypted/Fenced token resolution (Vault -> SQLite Protected Meta -> Env -> `gh auth token`)
//! - Live REST API sync + 7-Dimension Smart Triage + Stateful Anti-Spam Dedup
//! - 14-Channel Notification Dispatch (`GitHubUrgent` for P0, batched `GitHubDigest` for P1)
//! - Companion Pet QA/Attention Nudge + 1-Click Steward Handover Prompt

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, GeneAxis};
use crate::github_radar::{
    build_batch_p0_steward_prompt, build_demo_github_items, build_steward_action_prompt,
    detect_github_repo_from_git, fetch_live_github_items, triage_github_batch,
    try_read_gh_cli_token, GitHubItemState, GitHubPriorityBucket, GitHubRadarConfig,
    GitHubRadarSnapshot, TriagedGitHubItem,
};
use crate::notify::NotifyEventKind;
use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use std::collections::HashMap;

const META_GH_CONFIG: &str = "github_radar_config_json";
const META_GH_STATES: &str = "github_radar_states_json";
const META_GH_SNAPSHOT: &str = "github_radar_snapshot_json";
const META_GH_TOKEN: &str = "github_radar_pat_secret";

fn mask_token_preview(tok: &str) -> String {
    let chars: Vec<char> = tok.trim().chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars.iter().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
    format!("{}••••{}", head, tail)
}

impl FocusOrchestrator {
    pub fn github_radar_config(&self) -> GitHubRadarConfig {
        self.store
            .get_meta(META_GH_CONFIG)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_github_radar_config(&self, cfg: &GitHubRadarConfig) -> Result<()> {
        self.store
            .set_meta(META_GH_CONFIG, &serde_json::to_string(cfg)?)
    }

    pub fn github_item_states(&self) -> HashMap<String, GitHubItemState> {
        self.store
            .get_meta(META_GH_STATES)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save_github_item_states(&self, map: &HashMap<String, GitHubItemState>) -> Result<()> {
        self.store
            .set_meta(META_GH_STATES, &serde_json::to_string(map)?)
    }

    pub fn latest_github_radar_snapshot(&self) -> Option<GitHubRadarSnapshot> {
        self.store
            .get_meta(META_GH_SNAPSHOT)
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    /// Count of actionable (P0 + P1) overlooked GitHub Issues/PRs for live sidebar/header badges.
    pub fn github_actionable_count(&self) -> usize {
        self.latest_github_radar_snapshot()
            .map(|s| s.p0_count + s.p1_count)
            .unwrap_or(0)
    }

    /// Saves a GitHub Personal Access Token inside the privacy-fenced local store (never exported or shown in plaintext).
    pub fn save_github_token(&self, token: &str) -> Result<String> {
        let trimmed = token.trim();
        if trimmed.len() < 12 {
            return Err(anyhow!("GitHub Token 过短（至少 12 位），请粘贴有效 PAT (ghp_ / github_pat_)"));
        }
        // Also mirror into unlocked SecretsVault if currently unlocked
        if let Ok(mut v) = self.secrets_vault.lock() {
            if v.is_unlocked() {
                let _ = v.set_secret("GITHUB_TOKEN", trimmed, "XyzCode GitHub 防漏雷达 PAT");
            }
        }
        self.store.set_meta(META_GH_TOKEN, trimmed)?;
        Ok(mask_token_preview(trimmed))
    }

    pub fn clear_github_token(&self) -> Result<()> {
        self.store.set_meta(META_GH_TOKEN, "")?;
        if let Ok(mut v) = self.secrets_vault.lock() {
            if v.is_unlocked() {
                let _ = v.delete_secret("GITHUB_TOKEN");
            }
        }
        Ok(())
    }

    /// Resolves GitHub token in strict security priority:
    /// 1. Unlocked AES Vault (`GITHUB_TOKEN`) -> 2. Saved local fenced PAT -> 3. Env (`GITHUB_TOKEN`/`GH_TOKEN`) -> 4. `gh auth token`
    pub fn resolve_github_token(&self) -> Option<(String, &'static str)> {
        if let Ok(v) = self.secrets_vault.lock() {
            if v.is_unlocked() {
                if let Some(val) = v.get_secret_value("GITHUB_TOKEN") {
                    if !val.trim().is_empty() {
                        return Some((val.trim().to_string(), "vault"));
                    }
                }
            }
        }
        if let Some(saved) = self.store.get_meta(META_GH_TOKEN) {
            if saved.trim().len() >= 12 {
                return Some((saved.trim().to_string(), "saved_pat"));
            }
        }
        for env_key in ["GITHUB_TOKEN", "GH_TOKEN"] {
            if let Ok(val) = std::env::var(env_key) {
                if val.trim().len() >= 12 {
                    return Some((val.trim().to_string(), "env"));
                }
            }
        }
        if let Some(gh_tok) = try_read_gh_cli_token() {
            return Some((gh_tok, "gh_cli"));
        }
        None
    }

    /// Safe UI/CLI token status: `(has_token, source_label, masked_preview)`.
    pub fn github_token_status(&self) -> (bool, &'static str, String) {
        match self.resolve_github_token() {
            Some((tok, src)) => (true, src, mask_token_preview(&tok)),
            None => (false, "none", "未配置".into()),
        }
    }

    pub fn watch_github_repo(&self, repo: &str) -> Result<GitHubRadarConfig> {
        let cleaned = repo.trim().trim_matches('/').to_string();
        if !cleaned.contains('/') || cleaned.split('/').count() != 2 {
            return Err(anyhow!("仓库格式应为 `owner/repo`，例如 `openai/codex`"));
        }
        let mut cfg = self.github_radar_config();
        if !cfg.watched_repos.iter().any(|r| r.eq_ignore_ascii_case(&cleaned)) {
            cfg.watched_repos.push(cleaned);
            self.save_github_radar_config(&cfg)?;
        }
        Ok(cfg)
    }

    pub fn unwatch_github_repo(&self, repo: &str) -> Result<GitHubRadarConfig> {
        let mut cfg = self.github_radar_config();
        cfg.watched_repos.retain(|r| !r.eq_ignore_ascii_case(repo.trim()));
        self.save_github_radar_config(&cfg)?;
        Ok(cfg)
    }

    /// Snoozes an item for `hours` (e.g. 24h or 168h) and re-evaluates the latest snapshot immediately!
    pub fn snooze_github_item(&self, key: &str, hours: i64) -> Result<Option<GitHubRadarSnapshot>> {
        let mut states = self.github_item_states();
        let until = (Utc::now() + Duration::hours(hours.max(1))).to_rfc3339();
        let entry = states.entry(key.to_string()).or_default();
        entry.snoozed_until = Some(until);
        entry.muted_forever = false;
        self.save_github_item_states(&states)?;
        Ok(self.retriage_cached_github_snapshot())
    }

    /// Permanently mutes or unmutes an item and immediately refreshes the cached triage snapshot.
    pub fn mute_github_item(&self, key: &str, muted: bool) -> Result<Option<GitHubRadarSnapshot>> {
        let mut states = self.github_item_states();
        let entry = states.entry(key.to_string()).or_default();
        entry.muted_forever = muted;
        if !muted {
            entry.snoozed_until = None;
        }
        self.save_github_item_states(&states)?;
        Ok(self.retriage_cached_github_snapshot())
    }

    /// Re-runs the 7-dimension judgment over the currently cached items (0 network calls, instant UI update!).
    pub fn retriage_cached_github_snapshot(&self) -> Option<GitHubRadarSnapshot> {
        let prev = self.latest_github_radar_snapshot()?;
        let cfg = self.github_radar_config();
        let states = self.github_item_states();
        let raw_items = prev.items.into_iter().map(|t| t.item).collect();
        let next = triage_github_batch(
            raw_items,
            &cfg,
            &states,
            &prev.viewer_login,
            prev.detected_workspace_repo,
            &prev.token_source,
            prev.api_warnings,
            Utc::now(),
        );
        let _ = self.store.set_meta(META_GH_SNAPSHOT, &serde_json::to_string(&next).unwrap_or_default());
        Some(next)
    }

    /// Live GitHub REST API sync + 7-dimension smart judgment + deduplicated 14-channel notifications!
    pub async fn sync_github_radar(&self, dispatch_alerts: bool) -> Result<GitHubRadarSnapshot> {
        let (token, src) = self.resolve_github_token().ok_or_else(|| {
            anyhow!("尚未配置 GitHub Token：请在界面粘贴 PAT、执行 `xyzcode github token <PAT>`，或先运行 `gh auth login`")
        })?;
        let mut cfg = self.github_radar_config();
        let ws_repo = detect_github_repo_from_git(&self.workspace_dir());
        let (viewer, raw_items, warnings) =
            fetch_live_github_items(&token, &cfg, ws_repo.as_deref()).await?;
        if cfg.username.trim().is_empty() && !viewer.trim().is_empty() {
            cfg.username = viewer.clone();
            let _ = self.save_github_radar_config(&cfg);
        }
        self.finalize_github_radar_run(raw_items, &cfg, &viewer, ws_repo, src, warnings, dispatch_alerts)
    }

    /// Loads realistic offline Demo PRs/Issues through the exact same 7-dimension judgment & notify pipeline!
    pub fn load_github_radar_demo(&self, dispatch_alerts: bool) -> Result<GitHubRadarSnapshot> {
        let cfg = self.github_radar_config();
        let ws_repo = detect_github_repo_from_git(&self.workspace_dir());
        let viewer = if cfg.username.trim().is_empty() {
            "you".to_string()
        } else {
            cfg.username.clone()
        };
        let raw_items = build_demo_github_items(&viewer, ws_repo.as_deref());
        self.finalize_github_radar_run(raw_items, &cfg, &viewer, ws_repo, "demo", vec![], dispatch_alerts)
    }

    fn finalize_github_radar_run(
        &self,
        raw_items: Vec<crate::github_radar::RawGitHubItem>,
        cfg: &GitHubRadarConfig,
        viewer: &str,
        ws_repo: Option<String>,
        token_source: &str,
        warnings: Vec<String>,
        dispatch_alerts: bool,
    ) -> Result<GitHubRadarSnapshot> {
        let mut states = self.github_item_states();
        let snap = triage_github_batch(
            raw_items,
            cfg,
            &states,
            viewer,
            ws_repo,
            token_source,
            warnings,
            Utc::now(),
        );
        self.store
            .set_meta(META_GH_SNAPSHOT, &serde_json::to_string(&snap)?)?;

        if dispatch_alerts && cfg.enabled {
            let new_p0: Vec<&TriagedGitHubItem> = snap
                .items
                .iter()
                .filter(|x| x.should_alert_now && x.bucket == GitHubPriorityBucket::P0Critical)
                .collect();
            let new_p1: Vec<&TriagedGitHubItem> = snap
                .items
                .iter()
                .filter(|x| x.should_alert_now && x.bucket == GitHubPriorityBucket::P1ActionNeeded)
                .collect();

            if !new_p0.is_empty() && cfg.p0_interrupt_notify {
                let lines: Vec<String> = new_p0
                    .iter()
                    .take(4)
                    .map(|x| {
                        format!(
                            "• [{} {}分] {} ({}) — {}",
                            x.item.kind.zh_label(),
                            x.score,
                            x.key,
                            x.item.title.chars().take(48).collect::<String>(),
                            x.reasons.first().cloned().unwrap_or_default()
                        )
                    })
                    .collect();
                let title = format!("GitHub 防漏雷达：{} 条 P0 高危 PR/Issue 待立即处理", new_p0.len());
                let body = lines.join("\n");
                let _ = self.dispatch_notification(NotifyEventKind::GitHubUrgent, &title, &body);
                self.record_companion_merit(
                    CompanionAction::Guarding,
                    12,
                    GeneAxis::Guard,
                    Some(&format!(
                        "GitHub 雷达拦下 {} 条易被遗忘的 P0 PR/Issue，快去拍板防放鸽子~",
                        new_p0.len()
                    )),
                );
            }

            if !new_p1.is_empty() && cfg.p1_digest_notify {
                let lines: Vec<String> = new_p1
                    .iter()
                    .take(5)
                    .map(|x| {
                        format!(
                            "• [{}] {} ({}) — {}",
                            x.item.kind.zh_label(),
                            x.key,
                            x.item.title.chars().take(44).collect::<String>(),
                            x.suggested_action
                        )
                    })
                    .collect();
                let title = format!(
                    "GitHub 今日防漏简报：{} 条 P1 待看（已自动降噪 {} 条噪音）",
                    new_p1.len(),
                    snap.muted_count
                );
                let _ = self.dispatch_notification(NotifyEventKind::GitHubDigest, &title, &lines.join("\n"));
            }

            // Record notified watermark so we NEVER spam duplicates on next poll!
            for x in snap.items.iter().filter(|x| x.should_alert_now) {
                let st = states.entry(x.key.clone()).or_default();
                st.last_notified_updated_at = Some(x.item.updated_at.clone());
                st.last_notified_bucket = Some(x.bucket);
            }
            let _ = self.save_github_item_states(&states);
        }

        Ok(snap)
    }

    pub fn build_github_steward_prompt(&self, t: &TriagedGitHubItem) -> String {
        build_steward_action_prompt(t)
    }

    pub fn build_github_batch_p0_prompt(&self, p0_items: &[&TriagedGitHubItem]) -> String {
        build_batch_p0_steward_prompt(p0_items)
    }

    /// Resets all user snoozes & permanent mutes while keeping notified anti-spam watermarks intact.
    pub fn reset_github_mutes_and_snoozes(&self) -> Result<Option<GitHubRadarSnapshot>> {
        let mut states = self.github_item_states();
        for st in states.values_mut() {
            st.muted_forever = false;
            st.snoozed_until = None;
        }
        self.save_github_item_states(&states)?;
        Ok(self.retriage_cached_github_snapshot())
    }
}
