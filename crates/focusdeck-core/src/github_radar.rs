//! XyzCode v3.3 GitHub Issue & PR Smart Triage & Overlooked Radar (100% Pure Rust).
//!
//! Solves the #1 GitHub notification failure mode: developers don't miss Issues/PRs
//! because of too few notifications — they miss them because 100 bot/draft/noise alerts
//! bury the 3 items where the ball is actually in YOUR court.
//!
//! Architecture:
//! - Deterministic 7-dimension scoring (`0..=100`) -> `P0Critical | P1ActionNeeded | P2FollowUp | Muted`
//! - Explicit "Ball-In-My-Court" & Overlook Risk judgment with transparent Chinese rationale
//! - Bot/Draft/Snooze/Mute smart noise suppression (with security/CVE veto bypass!)
//! - Stateful anti-spam deduplication (never repeats alerts unless updated or SLA-escalated)
//! - Pure Rust GitHub REST v3 fetcher + `git remote` repo auto-discovery + offline Demo set

use anyhow::{anyhow, Result};
use chrono::{DateTime, Duration, Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

fn shared_github_http_client() -> Result<&'static reqwest::Client> {
    static CLIENT: OnceLock<std::result::Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(14))
                .connect_timeout(std::time::Duration::from_secs(8))
                .pool_idle_timeout(std::time::Duration::from_secs(90))
                .user_agent(concat!("XyzCode-GitHub-Radar/", env!("CARGO_PKG_VERSION")))
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| anyhow!("构建 GitHub HTTP 客户端失败: {}", e))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitHubItemKind {
    Issue,
    PullRequest,
}

impl GitHubItemKind {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::Issue => "Issue",
            Self::PullRequest => "PR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitHubPriorityBucket {
    P0Critical = 0,
    P1ActionNeeded = 1,
    P2FollowUp = 2,
    Muted = 3,
}

impl GitHubPriorityBucket {
    pub fn zh_label(self) -> &'static str {
        match self {
            Self::P0Critical => "P0 立即处理",
            Self::P1ActionNeeded => "P1 今日必看",
            Self::P2FollowUp => "P2 定期跟进",
            Self::Muted => "智能降噪",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            Self::P0Critical => "P0",
            Self::P1ActionNeeded => "P1",
            Self::P2FollowUp => "P2",
            Self::Muted => "静音",
        }
    }
}

fn default_true_flag() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRadarConfig {
    pub enabled: bool,
    pub auto_poll_minutes: u32,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub watched_repos: Vec<String>,
    pub include_review_requests: bool,
    pub include_assigned: bool,
    pub include_mentions: bool,
    pub include_authored_prs: bool,
    /// Scans `is:open user:<viewer>` so unassigned external Issues/PRs across ALL repos owned by your account are NEVER missed!
    #[serde(default = "default_true_flag")]
    pub include_owned_repos: bool,
    pub ignore_bots: bool,
    pub ignore_draft_prs: bool,
    pub stale_escalate_hours: u64,
    pub p0_interrupt_notify: bool,
    pub p1_digest_notify: bool,
    #[serde(default)]
    pub muted_repos_or_authors: Vec<String>,
}

impl Default for GitHubRadarConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_poll_minutes: 30,
            username: String::new(),
            watched_repos: Vec::new(),
            include_review_requests: true,
            include_assigned: true,
            include_mentions: true,
            include_authored_prs: true,
            include_owned_repos: true,
            ignore_bots: true,
            ignore_draft_prs: true,
            stale_escalate_hours: 48,
            p0_interrupt_notify: true,
            p1_digest_notify: true,
            muted_repos_or_authors: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubItemState {
    pub snoozed_until: Option<String>,
    pub muted_forever: bool,
    pub last_notified_updated_at: Option<String>,
    pub last_notified_bucket: Option<GitHubPriorityBucket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawGitHubItem {
    pub repo: String,
    pub number: u64,
    pub kind: GitHubItemKind,
    pub title: String,
    pub html_url: String,
    pub author: String,
    pub author_is_bot: bool,
    pub is_draft: bool,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub assignees: Vec<String>,
    #[serde(default)]
    pub requested_reviewers: Vec<String>,
    pub comments_count: u32,
    pub reactions_count: u32,
    pub created_at: String,
    pub updated_at: String,
    pub last_comment_author: Option<String>,
    pub ci_failed: bool,
    pub has_conflicts: bool,
    pub changes_requested: bool,
    pub mentions_me: bool,
    pub review_requested_from_me: bool,
    pub assigned_to_me: bool,
    pub authored_by_me: bool,
    pub external_contributor: bool,
    #[serde(default)]
    pub body_excerpt: String,
}

impl RawGitHubItem {
    pub fn key(&self) -> String {
        format!("{}#{}", self.repo, self.number)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriagedGitHubItem {
    pub key: String,
    pub item: RawGitHubItem,
    pub score: u8,
    pub bucket: GitHubPriorityBucket,
    pub ball_in_my_court: bool,
    pub idle_hours: u64,
    pub overlook_risk_label: String,
    pub reasons: Vec<String>,
    pub suggested_action: String,
    pub should_alert_now: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHubRadarSnapshot {
    pub synced_at: String,
    pub viewer_login: String,
    pub detected_workspace_repo: Option<String>,
    pub token_source: String,
    pub items: Vec<TriagedGitHubItem>,
    pub p0_count: usize,
    pub p1_count: usize,
    pub p2_count: usize,
    pub muted_count: usize,
    pub new_alert_keys: Vec<String>,
    #[serde(default)]
    pub api_warnings: Vec<String>,
}

/// Detects whether a GitHub login is an automated bot account.
pub fn is_known_bot_login(login: &str) -> bool {
    let low = login.trim().to_ascii_lowercase();
    if low.is_empty() {
        return false;
    }
    low.ends_with("[bot]")
        || low.ends_with("-bot")
        || matches!(
            low.as_str(),
            "dependabot"
                | "renovate"
                | "github-actions"
                | "codecov"
                | "mergify"
                | "stale"
                | "allcontributors"
                | "snyk-bot"
                | "vercel"
                | "netlify"
                | "sonarcloud"
        )
}

/// Parses GitHub `owner/repo` from SSH or HTTPS git remote URLs.
pub fn parse_github_repo_from_remote(url: &str) -> Option<String> {
    let u = url.trim().trim_end_matches('/');
    let rest = if let Some(r) = u.strip_prefix("git@github.com:") {
        r
    } else if let Some(r) = u.strip_prefix("ssh://git@github.com/") {
        r
    } else if let Some(idx) = u.to_ascii_lowercase().find("github.com/") {
        &u[idx + "github.com/".len()..]
    } else {
        return None;
    };
    let cleaned = rest.trim_end_matches(".git").trim_matches('/');
    let mut parts = cleaned.split('/');
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some(format!("{}/{}", owner, repo))
}

/// Auto-discovers the workspace's GitHub `owner/repo` via `git remote get-url origin`.
pub fn detect_github_repo_from_git(cwd: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let url = String::from_utf8_lossy(&out.stdout);
    parse_github_repo_from_remote(&url)
}

fn has_security_or_critical_signal(item: &RawGitHubItem) -> Option<&'static str> {
    let labels_low: Vec<String> = item.labels.iter().map(|s| s.to_ascii_lowercase()).collect();
    let title_low = item.title.to_ascii_lowercase();
    for kw in ["security", "vulnerability", "cve", "secret", "xss", "sql injection"] {
        if labels_low.iter().any(|l| l.contains(kw)) || title_low.contains(kw) {
            return Some("安全/CVE 红线");
        }
    }
    for kw in ["p0", "blocker", "critical", "urgent", "regression", "crash", "panic", "hotfix", "production"] {
        if labels_low.iter().any(|l| l == kw || l.contains(kw)) || title_low.contains(kw) {
            return Some("阻断/崩溃高危标签");
        }
    }
    None
}

fn compute_idle_hours(updated_at: &str, now: DateTime<Utc>) -> u64 {
    DateTime::parse_from_rfc3339(updated_at)
        .map(|dt| {
            let diff = now.signed_duration_since(dt.with_timezone(&Utc));
            diff.num_hours().max(0) as u64
        })
        .unwrap_or(0)
}

fn is_snoozed_now(state: Option<&GitHubItemState>, now: DateTime<Utc>) -> bool {
    let Some(st) = state else { return false };
    let Some(ref until) = st.snoozed_until else { return false };
    DateTime::parse_from_rfc3339(until)
        .map(|dt| dt.with_timezone(&Utc) > now)
        .unwrap_or(false)
}

/// Deterministic 7-Dimension Smart Triage & Overlooked Risk Evaluator!
/// Produces an explainable `0..=100` score, priority bucket, ball-in-court flag,
/// suggested action, and deduplicated `should_alert_now` decision.
pub fn evaluate_github_item(
    item: RawGitHubItem,
    cfg: &GitHubRadarConfig,
    state: Option<&GitHubItemState>,
    now: DateTime<Utc>,
) -> TriagedGitHubItem {
    let key = item.key();
    let idle_hours = compute_idle_hours(&item.updated_at, now);
    let sec_hit = has_security_or_critical_signal(&item);
    let viewer = cfg.username.trim().to_ascii_lowercase();
    let is_bot = item.author_is_bot || is_known_bot_login(&item.author);

    // Dimension 0: Explicit user mute / snooze / muted repo or author
    let muted_by_rule = cfg.muted_repos_or_authors.iter().any(|m| {
        let ml = m.trim().to_ascii_lowercase();
        !ml.is_empty()
            && (item.repo.to_ascii_lowercase() == ml || item.author.to_ascii_lowercase() == ml)
    });
    if state.map(|s| s.muted_forever).unwrap_or(false) || muted_by_rule {
        return TriagedGitHubItem {
            key,
            item,
            score: 0,
            bucket: GitHubPriorityBucket::Muted,
            ball_in_my_court: false,
            idle_hours,
            overlook_risk_label: "已永久静音".into(),
            reasons: vec!["已加入人工静音/屏蔽规则，不再打扰".into()],
            suggested_action: "无需处理（可随时恢复监控）".into(),
            should_alert_now: false,
        };
    }
    if is_snoozed_now(state, now) {
        return TriagedGitHubItem {
            key,
            item,
            score: 10,
            bucket: GitHubPriorityBucket::Muted,
            ball_in_my_court: false,
            idle_hours,
            overlook_risk_label: "已延后提醒".into(),
            reasons: vec!["你已延后该条目，到期后自动重新浮现".into()],
            suggested_action: "延后期结束后再评估".into(),
            should_alert_now: false,
        };
    }

    // Dimension 1: Bot & Draft smart noise filter (with Security/CVE Veto!)
    if cfg.ignore_bots && is_bot && sec_hit.is_none() && !item.mentions_me {
        let bot_name = item.author.clone();
        return TriagedGitHubItem {
            key,
            item,
            score: 12,
            bucket: GitHubPriorityBucket::Muted,
            ball_in_my_court: false,
            idle_hours,
            overlook_risk_label: "Bot 噪音已过滤".into(),
            reasons: vec![format!("自动机器人 `{}` 发起且未命中安全/CVE 红线，已智能降噪", bot_name)],
            suggested_action: "可忽略或定期批量合并".into(),
            should_alert_now: false,
        };
    }
    if cfg.ignore_draft_prs
        && item.kind == GitHubItemKind::PullRequest
        && item.is_draft
        && sec_hit.is_none()
        && !item.mentions_me
        && idle_hours < 24 * 7
    {
        return TriagedGitHubItem {
            key,
            item,
            score: 18,
            bucket: GitHubPriorityBucket::Muted,
            ball_in_my_court: false,
            idle_hours,
            overlook_risk_label: "Draft 草稿降噪".into(),
            reasons: vec!["PR 尚处于 Draft 草稿态且未满 7 天，暂不打断专注".into()],
            suggested_action: "待作者转为 Ready for Review 后再审".into(),
            should_alert_now: false,
        };
    }

    // Dimension 2: Ball-in-my-court detector (did I already speak last?)
    let i_replied_last = !viewer.is_empty()
        && item
            .last_comment_author
            .as_deref()
            .map(|a| a.eq_ignore_ascii_case(&viewer))
            .unwrap_or(false);
    let mut ball_in_my_court = !i_replied_last
        && (item.review_requested_from_me
            || item.assigned_to_me
            || item.mentions_me
            || (item.authored_by_me && (item.ci_failed || item.has_conflicts || item.changes_requested))
            || (item.external_contributor && item.comments_count == 0));

    let mut score: i32 = 22;
    let mut reasons: Vec<String> = Vec::new();
    let mut suggested_action = String::new();

    // Dimension 3: Security / Blocking / Critical Signals (highest boost!)
    if let Some(sig) = sec_hit {
        score += 45;
        reasons.push(format!("命中「{}」强优先级红线", sig));
        if suggested_action.is_empty() {
            suggested_action = "立即核查安全/阻断影响并给出修复方案".into();
        }
    }

    // Dimension 4: Direct Responsibility & Blocking Bottlenecks
    if item.review_requested_from_me {
        score += 38;
        reasons.push("被点名请求 Review（最易造成他人阻塞）".into());
        if suggested_action.is_empty() {
            suggested_action = "立即拉取 PR 审查代码并给出 Approve / 改动建议".into();
        }
    }
    if item.authored_by_me && (item.ci_failed || item.has_conflicts || item.changes_requested) {
        score += 36;
        let mut flags = Vec::new();
        if item.ci_failed {
            flags.push("CI 失败");
        }
        if item.has_conflicts {
            flags.push("存在合并冲突");
        }
        if item.changes_requested {
            flags.push("审阅要求修改");
        }
        reasons.push(format!("你的 PR 卡住：{}", flags.join(" / ")));
        if suggested_action.is_empty() {
            suggested_action = format!("修复 PR 阻塞项（{}）并推送更新", flags.join("、"));
        }
    }
    if item.mentions_me {
        score += 28;
        reasons.push("正文或评论直接 @提及了你".into());
        if suggested_action.is_empty() {
            suggested_action = "查看 @提及上下文并明确答复".into();
        }
    }
    if item.assigned_to_me {
        score += 24;
        reasons.push("已明确指派 (Assigned) 给你负责".into());
        if suggested_action.is_empty() {
            suggested_action = "确认排期或直接派主控拆解修复".into();
        }
    }

    // Dimension 5: Community / External Contributor First-Response Protection
    if item.external_contributor && !item.authored_by_me && item.comments_count == 0 {
        score += 26;
        reasons.push("外部社区贡献者提交且尚无回复（0 评论），避免冷落流失".into());
        if suggested_action.is_empty() {
            suggested_action = if item.kind == GitHubItemKind::PullRequest {
                "首次审阅外部贡献 PR 并给予反馈".into()
            } else {
                "首次确认外部 Issue 复现信息并打标签".into()
            };
        }
    } else if item.reactions_count >= 3 || item.comments_count >= 4 {
        score += 14;
        reasons.push(format!(
            "社区关注度高（{} 评论 · {} 点赞）",
            item.comments_count, item.reactions_count
        ));
    }

    // Dimension 6: Time-Decay Overlook SLA Escalation!
    let esc_h = cfg.stale_escalate_hours.max(12);
    if ball_in_my_court {
        if idle_hours >= esc_h {
            score += 24;
            reasons.push(format!("已静置 {} 小时（超 {}h 遗忘红线），极易漏处理", idle_hours, esc_h));
        } else if idle_hours >= 24 {
            score += 14;
            reasons.push(format!("已等待 {} 小时，建议今日清零", idle_hours));
        }
    } else if i_replied_last {
        if idle_hours >= 24 * 7 {
            score = (score - 10).max(32);
            ball_in_my_court = false;
            reasons.push(format!("你已是最后回复者，对方已静置 {} 天，可温和催促或关闭", idle_hours / 24));
            if suggested_action.is_empty() {
                suggested_action = "发一条简短 Ping 确认是否仍需跟进，或关闭陈旧条目".into();
            }
        } else {
            score = (score - 38).max(15);
            reasons.push("球在对方那边（你已是最后回复者），暂无需重复打扰".into());
            suggested_action = "等待对方回复即可".into();
        }
    } else if item.authored_by_me && idle_hours >= esc_h {
        score += 16;
        reasons.push(format!("你发起的条目已悬置 {} 小时无进展", idle_hours));
        if suggested_action.is_empty() {
            suggested_action = "催促审阅者或补充说明推动合并".into();
        }
    }

    let final_score = score.clamp(0, 100) as u8;
    let bucket = if final_score >= 80 {
        GitHubPriorityBucket::P0Critical
    } else if final_score >= 55 {
        GitHubPriorityBucket::P1ActionNeeded
    } else if final_score >= 30 {
        GitHubPriorityBucket::P2FollowUp
    } else {
        GitHubPriorityBucket::Muted
    };

    let overlook_risk_label = match bucket {
        GitHubPriorityBucket::P0Critical => {
            if idle_hours >= 24 {
                "极高遗忘风险"
            } else {
                "高优阻断待拍板"
            }
        }
        GitHubPriorityBucket::P1ActionNeeded => "易被漏看 · 球在你这边",
        GitHubPriorityBucket::P2FollowUp => "轻度滞留 · 定期扫一眼",
        GitHubPriorityBucket::Muted => "对方回合 / 已降噪",
    }
    .to_string();

    if suggested_action.is_empty() {
        suggested_action = "快速浏览详情并决定回复、派修或延后 24h".into();
    }
    if reasons.is_empty() {
        reasons.push("活跃开放条目，按常规优先级收录".into());
    }

    // Dimension 7: Anti-Spam Stateful Alert Deduplication
    let should_alert_now = match bucket {
        GitHubPriorityBucket::Muted | GitHubPriorityBucket::P2FollowUp => false,
        GitHubPriorityBucket::P0Critical | GitHubPriorityBucket::P1ActionNeeded => {
            if let Some(st) = state {
                let updated_changed = st.last_notified_updated_at.as_deref() != Some(item.updated_at.as_str());
                let escalated = st
                    .last_notified_bucket
                    .map(|prev| bucket < prev) // P0 (0) < P1 (1)
                    .unwrap_or(true);
                updated_changed || escalated
            } else {
                true
            }
        }
    };

    TriagedGitHubItem {
        key,
        item,
        score: final_score,
        bucket,
        ball_in_my_court,
        idle_hours,
        overlook_risk_label,
        reasons,
        suggested_action,
        should_alert_now,
    }
}

/// Evaluates a full batch of raw GitHub items, builds a sorted snapshot & summary counts.
pub fn triage_github_batch(
    raw_items: Vec<RawGitHubItem>,
    cfg: &GitHubRadarConfig,
    states: &HashMap<String, GitHubItemState>,
    viewer_login: &str,
    detected_workspace_repo: Option<String>,
    token_source: &str,
    api_warnings: Vec<String>,
    now: DateTime<Utc>,
) -> GitHubRadarSnapshot {
    let mut eff_cfg = cfg.clone();
    if eff_cfg.username.trim().is_empty() && !viewer_login.trim().is_empty() {
        eff_cfg.username = viewer_login.trim().to_string();
    }
    let mut dedup_map: HashMap<String, RawGitHubItem> = HashMap::new();
    for it in raw_items {
        let k = it.key();
        dedup_map
            .entry(k)
            .and_modify(|e| {
                e.review_requested_from_me |= it.review_requested_from_me;
                e.assigned_to_me |= it.assigned_to_me;
                e.mentions_me |= it.mentions_me;
                e.authored_by_me |= it.authored_by_me;
                e.ci_failed |= it.ci_failed;
                e.has_conflicts |= it.has_conflicts;
                e.changes_requested |= it.changes_requested;
            })
            .or_insert(it);
    }

    let mut triaged: Vec<TriagedGitHubItem> = dedup_map
        .into_values()
        .map(|it| {
            let k = it.key();
            evaluate_github_item(it, &eff_cfg, states.get(&k), now)
        })
        .collect();

    triaged.sort_by(|a, b| {
        a.bucket
            .cmp(&b.bucket)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| b.idle_hours.cmp(&a.idle_hours))
            .then_with(|| a.key.cmp(&b.key))
    });

    let p0_count = triaged.iter().filter(|x| x.bucket == GitHubPriorityBucket::P0Critical).count();
    let p1_count = triaged.iter().filter(|x| x.bucket == GitHubPriorityBucket::P1ActionNeeded).count();
    let p2_count = triaged.iter().filter(|x| x.bucket == GitHubPriorityBucket::P2FollowUp).count();
    let muted_count = triaged.iter().filter(|x| x.bucket == GitHubPriorityBucket::Muted).count();
    let new_alert_keys = triaged
        .iter()
        .filter(|x| x.should_alert_now)
        .map(|x| x.key.clone())
        .collect();

    GitHubRadarSnapshot {
        synced_at: now.to_rfc3339(),
        viewer_login: viewer_login.to_string(),
        detected_workspace_repo,
        token_source: token_source.to_string(),
        items: triaged,
        p0_count,
        p1_count,
        p2_count,
        muted_count,
        new_alert_keys,
        api_warnings,
    }
}

/// Builds a 1-click handover prompt so XyzCode's Main Steward can directly analyze, fix, or draft a reply!
pub fn build_steward_action_prompt(t: &TriagedGitHubItem) -> String {
    format!(
        "[GitHub 智能防漏雷达 · 一键接管]\n\
         条目：`{}` ({}) — {}\n\
         链接：{}\n\
         智能判断：{}（评分 {}/100 · {} · 静置 {}h）\n\
         判定依据：{}\n\
         建议动作：{}\n\
         摘要：{}\n\n\
         请先核查相关代码/上下文，给出精准分析与可直接发出的中文/英文回复草稿；若当前仓库即该项目，请直接定位问题并给出最小修复方案。",
        t.key,
        t.item.kind.zh_label(),
        t.item.title,
        t.item.html_url,
        t.bucket.zh_label(),
        t.score,
        t.overlook_risk_label,
        t.idle_hours,
        t.reasons.join("；"),
        t.suggested_action,
        if t.item.body_excerpt.trim().is_empty() {
            "（无正文摘要）"
        } else {
            t.item.body_excerpt.trim()
        }
    )
}

/// Builds a batch Steward triage & action prompt for multiple P0 items at once!
pub fn build_batch_p0_steward_prompt(p0_items: &[&TriagedGitHubItem]) -> String {
    let lines: Vec<String> = p0_items
        .iter()
        .take(6)
        .enumerate()
        .map(|(i, t)| {
            format!(
                "{}. `{}` ({} · {}分 · 静置{}h) — {}\n   判定依据：{}\n   建议动作：{}\n   链接：{}",
                i + 1,
                t.key,
                t.item.kind.zh_label(),
                t.score,
                t.idle_hours,
                t.item.title,
                t.reasons.join("；"),
                t.suggested_action,
                t.item.html_url
            )
        })
        .collect();
    format!(
        "[GitHub 智能防漏雷达 · 批量处理全部 P0 ({} 条)]\n\
         请按紧急度依次梳理以下被捕获的高危 PR/Issue，逐条给出：1) 核心风险评估；2) 可直接发送的回复/Review 草稿；3) 若属当前工作区请列出最小修复方案：\n\n{}",
        lines.len(),
        lines.join("\n\n")
    )
}

/// Realistic offline demo dataset so users can preview the 7-dimension judgment engine immediately!
pub fn build_demo_github_items(viewer: &str, workspace_repo: Option<&str>) -> Vec<RawGitHubItem> {
    let me = if viewer.trim().is_empty() { "you" } else { viewer.trim() };
    let repo = workspace_repo.unwrap_or("xyzcode-org/xyzcode");
    let now = Utc::now();
    let hour_anchor = now
        .with_minute(0)
        .and_then(|t| t.with_second(0))
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(now);
    let ago = |hrs: i64| (hour_anchor - Duration::hours(hrs)).to_rfc3339();

    vec![
        RawGitHubItem {
            repo: repo.to_string(),
            number: 412,
            kind: GitHubItemKind::PullRequest,
            title: "fix(security): prevent SSRF bypass in webhook URL validator".into(),
            html_url: format!("https://github.com/{}/pull/412", repo),
            author: "alice-sec".into(),
            author_is_bot: false,
            is_draft: false,
            labels: vec!["security".into(), "priority:high".into()],
            assignees: vec![],
            requested_reviewers: vec![me.to_string()],
            comments_count: 2,
            reactions_count: 5,
            created_at: ago(58),
            updated_at: ago(52),
            last_comment_author: Some("alice-sec".into()),
            ci_failed: false,
            has_conflicts: false,
            changes_requested: false,
            mentions_me: true,
            review_requested_from_me: true,
            assigned_to_me: false,
            authored_by_me: false,
            external_contributor: true,
            body_excerpt: "Blocks IPv6-mapped loopback addresses during custom webhook validation; requesting maintainer review.".into(),
        },
        RawGitHubItem {
            repo: repo.to_string(),
            number: 408,
            kind: GitHubItemKind::PullRequest,
            title: "feat(memory): incremental FTS5 entity alias compaction".into(),
            html_url: format!("https://github.com/{}/pull/408", repo),
            author: me.to_string(),
            author_is_bot: false,
            is_draft: false,
            labels: vec!["core".into()],
            assignees: vec![me.to_string()],
            requested_reviewers: vec!["bob-maint".into()],
            comments_count: 3,
            reactions_count: 1,
            created_at: ago(72),
            updated_at: ago(30),
            last_comment_author: Some("bob-maint".into()),
            ci_failed: true,
            has_conflicts: true,
            changes_requested: true,
            mentions_me: false,
            review_requested_from_me: false,
            assigned_to_me: true,
            authored_by_me: true,
            external_contributor: false,
            body_excerpt: "Windows CI failed on `test_alias_merge` and branch has merge conflict with main.".into(),
        },
        RawGitHubItem {
            repo: repo.to_string(),
            number: 419,
            kind: GitHubItemKind::Issue,
            title: "Windows 11 high-DPI 150% scaling blurs floating pet window".into(),
            html_url: format!("https://github.com/{}/issues/419", repo),
            author: "community-dev99".into(),
            author_is_bot: false,
            is_draft: false,
            labels: vec!["bug".into(), "windows".into()],
            assignees: vec![],
            requested_reviewers: vec![],
            comments_count: 0,
            reactions_count: 4,
            created_at: ago(29),
            updated_at: ago(29),
            last_comment_author: None,
            ci_failed: false,
            has_conflicts: false,
            changes_requested: false,
            mentions_me: false,
            review_requested_from_me: false,
            assigned_to_me: false,
            authored_by_me: false,
            external_contributor: true,
            body_excerpt: "External user bug report with repro steps and 4 upvotes, zero maintainer reply yet.".into(),
        },
        RawGitHubItem {
            repo: repo.to_string(),
            number: 389,
            kind: GitHubItemKind::Issue,
            title: "Feature request: export weekly focus digest to Obsidian daily note".into(),
            html_url: format!("https://github.com/{}/issues/389", repo),
            author: "note-lover".into(),
            author_is_bot: false,
            is_draft: false,
            labels: vec!["enhancement".into()],
            assignees: vec![],
            requested_reviewers: vec![],
            comments_count: 5,
            reactions_count: 7,
            created_at: ago(240),
            updated_at: ago(190),
            last_comment_author: Some(me.to_string()),
            ci_failed: false,
            has_conflicts: false,
            changes_requested: false,
            mentions_me: false,
            review_requested_from_me: false,
            assigned_to_me: false,
            authored_by_me: false,
            external_contributor: true,
            body_excerpt: "You asked the user for template format 8 days ago; no reply yet.".into(),
        },
        RawGitHubItem {
            repo: repo.to_string(),
            number: 421,
            kind: GitHubItemKind::PullRequest,
            title: "chore(deps): bump serde from 1.0.215 to 1.0.217".into(),
            html_url: format!("https://github.com/{}/pull/421", repo),
            author: "dependabot[bot]".into(),
            author_is_bot: true,
            is_draft: false,
            labels: vec!["dependencies".into()],
            assignees: vec![],
            requested_reviewers: vec![],
            comments_count: 0,
            reactions_count: 0,
            created_at: ago(8),
            updated_at: ago(8),
            last_comment_author: None,
            ci_failed: false,
            has_conflicts: false,
            changes_requested: false,
            mentions_me: false,
            review_requested_from_me: false,
            assigned_to_me: false,
            authored_by_me: false,
            external_contributor: false,
            body_excerpt: "Routine non-security dependency bump opened by Dependabot.".into(),
        },
        RawGitHubItem {
            repo: repo.to_string(),
            number: 417,
            kind: GitHubItemKind::PullRequest,
            title: "WIP: experimental WebGPU shader themes".into(),
            html_url: format!("https://github.com/{}/pull/417", repo),
            author: "carol-ui".into(),
            author_is_bot: false,
            is_draft: true,
            labels: vec!["wip".into()],
            assignees: vec![],
            requested_reviewers: vec![],
            comments_count: 1,
            reactions_count: 0,
            created_at: ago(14),
            updated_at: ago(14),
            last_comment_author: Some("carol-ui".into()),
            ci_failed: false,
            has_conflicts: false,
            changes_requested: false,
            mentions_me: false,
            review_requested_from_me: false,
            assigned_to_me: false,
            authored_by_me: false,
            external_contributor: false,
            body_excerpt: "Draft PR still in progress.".into(),
        },
    ]
}

fn parse_repo_from_api_url(url: &str) -> String {
    if let Some(idx) = url.find("/repos/") {
        let rest = &url[idx + "/repos/".len()..];
        let parts: Vec<&str> = rest.split('/').take(2).collect();
        if parts.len() == 2 {
            return format!("{}/{}", parts[0], parts[1]);
        }
    }
    "unknown/repo".to_string()
}

fn parse_search_item(
    v: &Value,
    viewer: &str,
    from_review_req: bool,
    from_assigned: bool,
    from_mentions: bool,
    from_authored: bool,
) -> Option<RawGitHubItem> {
    let number = v.get("number")?.as_u64()?;
    let title = v.get("title")?.as_str()?.to_string();
    let html_url = v.get("html_url").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let repo_url = v.get("repository_url").and_then(|x| x.as_str()).unwrap_or("");
    let repo = parse_repo_from_api_url(repo_url);
    let kind = if v.get("pull_request").is_some() {
        GitHubItemKind::PullRequest
    } else {
        GitHubItemKind::Issue
    };
    let author = v
        .pointer("/user/login")
        .and_then(|x| x.as_str())
        .unwrap_or("unknown")
        .to_string();
    let user_type = v.pointer("/user/type").and_then(|x| x.as_str()).unwrap_or("");
    let author_is_bot = user_type.eq_ignore_ascii_case("Bot") || is_known_bot_login(&author);
    let is_draft = v.get("draft").and_then(|x| x.as_bool()).unwrap_or(false);
    let labels: Vec<String> = v
        .get("labels")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("name").and_then(|n| n.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let assignees: Vec<String> = v
        .get("assignees")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("login").and_then(|n| n.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let comments_count = v.get("comments").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let reactions_count = v
        .pointer("/reactions/total_count")
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as u32;
    let created_at = v.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let updated_at = v.get("updated_at").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let body_excerpt: String = v
        .get("body")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(220)
        .collect();
    let assoc = v
        .get("author_association")
        .and_then(|x| x.as_str())
        .unwrap_or("");
    let external_contributor = !author.eq_ignore_ascii_case(viewer)
        && matches!(assoc, "NONE" | "FIRST_TIME_CONTRIBUTOR" | "FIRST_TIMER" | "CONTRIBUTOR" | "");

    let assigned_to_me = from_assigned || assignees.iter().any(|a| a.eq_ignore_ascii_case(viewer));
    let authored_by_me = from_authored || author.eq_ignore_ascii_case(viewer);

    Some(RawGitHubItem {
        repo,
        number,
        kind,
        title,
        html_url,
        author,
        author_is_bot,
        is_draft,
        labels,
        assignees,
        requested_reviewers: if from_review_req {
            vec![viewer.to_string()]
        } else {
            vec![]
        },
        comments_count,
        reactions_count,
        created_at,
        updated_at,
        last_comment_author: None,
        ci_failed: false,
        has_conflicts: false,
        changes_requested: false,
        mentions_me: from_mentions,
        review_requested_from_me: from_review_req,
        assigned_to_me,
        authored_by_me,
        external_contributor,
        body_excerpt,
    })
}

/// Fetches live open Issues & PRs across the user's GitHub account + watched repos via GitHub REST API v3.
pub async fn fetch_live_github_items(
    token: &str,
    cfg: &GitHubRadarConfig,
    workspace_repo: Option<&str>,
) -> Result<(String, Vec<RawGitHubItem>, Vec<String>)> {
    let client = shared_github_http_client()?;

    let auth_val = format!("Bearer {}", token.trim());
    let mut warnings = Vec::new();

    // 1. Identify viewer login via `/user` (or fallback to cfg.username for fine-grained repo-only tokens)
    let viewer = match client
        .get("https://api.github.com/user")
        .header("Authorization", &auth_val)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => resp
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("login").and_then(|l| l.as_str()).map(str::to_string))
            .unwrap_or_else(|| cfg.username.clone()),
        Ok(resp) if resp.status().as_u16() == 401 => {
            return Err(anyhow!("GitHub Token 无效或已过期 (HTTP 401)，请更新 PAT 或重新 `gh auth login`"));
        }
        Ok(resp) => {
            warnings.push(format!("/user 返回 HTTP {}，改用已配置用户名扫描", resp.status().as_u16()));
            cfg.username.clone()
        }
        Err(e) => return Err(anyhow!("连接 GitHub API 失败: {}", e)),
    };

    let mut queries: Vec<(String, bool, bool, bool, bool)> = Vec::new();
    if !viewer.trim().is_empty() {
        if cfg.include_review_requests {
            queries.push((format!("is:open is:pr review-requested:{}", viewer), true, false, false, false));
        }
        if cfg.include_assigned {
            queries.push((format!("is:open assignee:{}", viewer), false, true, false, false));
        }
        if cfg.include_mentions {
            queries.push((format!("is:open mentions:{}", viewer), false, false, true, false));
        }
        if cfg.include_authored_prs {
            queries.push((format!("is:open is:pr author:{}", viewer), false, false, false, true));
        }
        if cfg.include_owned_repos {
            queries.push((format!("is:open user:{}", viewer), false, false, false, false));
        }
    }

    let mut repo_set: HashSet<String> = cfg
        .watched_repos
        .iter()
        .map(|r| r.trim().to_string())
        .filter(|r| r.contains('/'))
        .collect();
    if let Some(wr) = workspace_repo {
        if wr.contains('/') {
            repo_set.insert(wr.to_string());
        }
    }
    for r in repo_set.into_iter().take(6) {
        queries.push((format!("is:open repo:{}", r), false, false, false, false));
    }

    let mut collected = Vec::new();
    let mut rate_limited = false;
    for (q, rev, asgn, ment, auth) in queries {
        if rate_limited {
            break;
        }
        let resp = client
            .get("https://api.github.com/search/issues")
            .header("Authorization", &auth_val)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .query(&[("q", q.as_str()), ("sort", "updated"), ("order", "desc"), ("per_page", "20")])
            .send()
            .await;
        match resp {
            Ok(r) if r.status().is_success() => {
                let rem = r
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(99);
                if rem == 0 {
                    rate_limited = true;
                    warnings.push("GitHub Search API 配额已达上限，已安全中止剩余查询以防限流".into());
                }
                if let Ok(json) = r.json::<Value>().await {
                    if let Some(arr) = json.get("items").and_then(|x| x.as_array()) {
                        for it in arr {
                            if let Some(parsed) = parse_search_item(it, &viewer, rev, asgn, ment, auth) {
                                collected.push(parsed);
                            }
                        }
                    }
                }
            }
            Ok(r) if matches!(r.status().as_u16(), 403 | 429) => {
                rate_limited = true;
                warnings.push(format!(
                    "触发 GitHub API 速率限制或权限不足 (HTTP {})，请稍后重试或检查 Token 权限",
                    r.status().as_u16()
                ));
            }
            Ok(r) => {
                warnings.push(format!("查询 `{}` 返回 HTTP {}", q, r.status().as_u16()));
            }
            Err(e) => {
                warnings.push(format!("查询 `{}` 网络失败: {}", q, e));
            }
        }
    }

    // Deduplicate before live enrichment so we never double-fetch the same PR/Issue!
    let mut dedup: HashMap<String, RawGitHubItem> = HashMap::new();
    for it in collected {
        let k = it.key();
        dedup
            .entry(k)
            .and_modify(|e| {
                e.review_requested_from_me |= it.review_requested_from_me;
                e.assigned_to_me |= it.assigned_to_me;
                e.mentions_me |= it.mentions_me;
                e.authored_by_me |= it.authored_by_me;
            })
            .or_insert(it);
    }
    let mut unique_items: Vec<RawGitHubItem> = dedup.into_values().collect();
    // Sort deterministically by triage importance (review requests / authored PRs / mentions / assigned / freshest)
    // BEFORE capped live enrichment so high-priority PRs/Issues are NEVER dropped by arbitrary HashMap order!
    unique_items.sort_by(|a, b| {
        let rank = |x: &RawGitHubItem| -> u8 {
            let mut r = 0u8;
            if x.review_requested_from_me { r += 8; }
            if x.authored_by_me && x.kind == GitHubItemKind::PullRequest { r += 6; }
            if x.mentions_me { r += 4; }
            if x.assigned_to_me { r += 2; }
            if has_security_or_critical_signal(x).is_some() { r += 10; }
            r
        };
        rank(b)
            .cmp(&rank(a))
            .then_with(|| b.updated_at.cmp(&a.updated_at))
            .then_with(|| a.key().cmp(&b.key()))
    });

    // Live Signal Enrichment (strictly capped to stay far below API rate limits!):
    // A) Up to 6 authored/involved PRs: mergeable_state (conflicts) + head check-runs (CI failed) + reviews (CHANGES_REQUESTED)
    // B) Up to 8 active commented items: latest comment author (real live "Ball-in-my-court" detection!)
    let mut enriched_prs = 0usize;
    let mut enriched_comments = 0usize;
    for item in &mut unique_items {
        if rate_limited || !item.repo.contains('/') {
            break;
        }
        if item.kind == GitHubItemKind::PullRequest
            && (item.authored_by_me || item.review_requested_from_me)
            && enriched_prs < 6
        {
            enriched_prs += 1;
            let pr_url = format!("https://api.github.com/repos/{}/pulls/{}", item.repo, item.number);
            let mut head_sha = String::new();
            if let Ok(r) = client
                .get(&pr_url)
                .header("Authorization", &auth_val)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .send()
                .await
            {
                if r.status().is_success() {
                    if let Ok(pr_j) = r.json::<Value>().await {
                        let mstate = pr_j.get("mergeable_state").and_then(|x| x.as_str()).unwrap_or("");
                        if mstate == "dirty" {
                            item.has_conflicts = true;
                        }
                        if pr_j.get("draft").and_then(|x| x.as_bool()).unwrap_or(false) {
                            item.is_draft = true;
                        }
                        if let Some(sha) = pr_j.pointer("/head/sha").and_then(|x| x.as_str()) {
                            head_sha = sha.to_string();
                        }
                    }
                }
            }
            // Check CI failure via Check Runs API
            if !head_sha.is_empty() && item.authored_by_me {
                let cr_url = format!(
                    "https://api.github.com/repos/{}/commits/{}/check-runs",
                    item.repo, head_sha
                );
                if let Ok(r) = client
                    .get(&cr_url)
                    .header("Authorization", &auth_val)
                    .header("Accept", "application/vnd.github+json")
                    .header("X-GitHub-Api-Version", "2022-11-28")
                    .query(&[("per_page", "12")])
                    .send()
                    .await
                {
                    if let Ok(cr_j) = r.json::<Value>().await {
                        if let Some(runs) = cr_j.get("check_runs").and_then(|x| x.as_array()) {
                            if runs.iter().any(|run| {
                                matches!(
                                    run.get("conclusion").and_then(|c| c.as_str()),
                                    Some("failure" | "timed_out" | "action_required")
                                )
                            }) {
                                item.ci_failed = true;
                            }
                        }
                    }
                }
            }
            // Check latest decisive PR review state (`CHANGES_REQUESTED`)
            if item.authored_by_me {
                let rev_url = format!(
                    "https://api.github.com/repos/{}/pulls/{}/reviews",
                    item.repo, item.number
                );
                if let Ok(r) = client
                    .get(&rev_url)
                    .header("Authorization", &auth_val)
                    .header("Accept", "application/vnd.github+json")
                    .header("X-GitHub-Api-Version", "2022-11-28")
                    .query(&[("per_page", "15")])
                    .send()
                    .await
                {
                    if let Ok(revs) = r.json::<Vec<Value>>().await {
                        let mut latest_by_reviewer: HashMap<String, String> = HashMap::new();
                        for rv in revs {
                            let st = rv.get("state").and_then(|x| x.as_str()).unwrap_or("");
                            if matches!(st, "APPROVED" | "CHANGES_REQUESTED" | "DISMISSED") {
                                if let Some(u) = rv.pointer("/user/login").and_then(|x| x.as_str()) {
                                    latest_by_reviewer.insert(u.to_ascii_lowercase(), st.to_string());
                                }
                            }
                        }
                        if latest_by_reviewer.values().any(|s| s == "CHANGES_REQUESTED") {
                            item.changes_requested = true;
                        }
                    }
                }
            }
        }

        // Fetch last comment author for live "Ball-in-my-court" judgment
        if item.comments_count > 0 && enriched_comments < 8 {
            enriched_comments += 1;
            let cm_url = format!(
                "https://api.github.com/repos/{}/issues/{}/comments",
                item.repo, item.number
            );
            let page_n = ((item.comments_count - 1) / 30) + 1;
            if let Ok(r) = client
                .get(&cm_url)
                .header("Authorization", &auth_val)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .query(&[("per_page", "30"), ("page", &page_n.to_string())])
                .send()
                .await
            {
                if let Ok(cms) = r.json::<Vec<Value>>().await {
                    if let Some(last) = cms.last() {
                        if let Some(login) = last.pointer("/user/login").and_then(|x| x.as_str()) {
                            item.last_comment_author = Some(login.to_string());
                        }
                    }
                }
            }
        }
    }

    Ok((viewer, unique_items, warnings))
}

/// Optional fallback to read a GitHub token from an already-authenticated local `gh` CLI.
pub fn try_read_gh_cli_token() -> Option<String> {
    let out = Command::new("gh").args(["auth", "token"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let tok = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if tok.len() >= 12 { Some(tok) } else { None }
}
