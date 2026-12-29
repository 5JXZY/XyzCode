//! XyzCode Human-Rhythm Wellness & Rest Care Engine (100% Pure Rust).
//!
//! Gently tracks continuous active session time, today's total focus time, and local human
//! daily rhythms (posture/eye break, hydration, lunch/dinner mealtime, late-night wind-down
//! & deep-night rest care) with strict cooldowns, idle auto-reset, snooze & today-mute controls.

use chrono::{DateTime, Local, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// User-configurable wellness care preferences (persisted in local store metadata).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellnessPolicy {
    pub enabled: bool,
    /// Remind to stand up / stretch / 20-20-20 eye rest after N continuous active minutes.
    pub continuous_focus_mins: u32,
    /// Remind to drink water after N continuous active minutes.
    pub hydration_mins: u32,
    /// Gentle lunch (12:00–13:15) and dinner (18:15–19:45) care if continuously active.
    pub meal_reminders: bool,
    /// Hour (24h local time) when late-night wind-down care starts (e.g. 22, 23, or 0).
    pub late_night_hour: u8,
    /// Reward the electronic companion pet with warmth XP when taking a break.
    pub link_pet_mood: bool,
}

impl Default for WellnessPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            continuous_focus_mins: 45,
            hydration_mins: 90,
            meal_reminders: true,
            late_night_hour: 23,
            link_pet_mood: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WellnessCareKind {
    DeepLateNight,
    LateNightWindDown,
    LongContinuousSession,
    MealTimeCare,
    HydrationCare,
}

impl WellnessCareKind {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::DeepLateNight => "深夜熬夜关怀",
            Self::LateNightWindDown => "夜深收尾提醒",
            Self::LongContinuousSession => "久坐活动提醒",
            Self::MealTimeCare => "饭点用餐关心",
            Self::HydrationCare => "定时补水提醒",
        }
    }
}

/// Active gentle care prompt surfaced calmly in the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellnessCarePrompt {
    pub kind: WellnessCareKind,
    pub badge: String,
    pub message: String,
    pub continuous_mins: u32,
    pub today_mins: u32,
    pub is_late_night: bool,
}

/// Lightweight telemetry snapshot for sidebar whisper & notify settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellnessSummary {
    pub continuous_mins: u32,
    pub today_mins: u32,
    pub breaks_taken_today: u32,
    pub muted_today: bool,
    pub snoozed_remaining_mins: u32,
    pub active_prompt: Option<WellnessCarePrompt>,
}

/// Formats minutes into natural Chinese human phrasing (`45 分钟`, `1 小时 20 分钟`).
pub fn format_duration_zh(mins: u32) -> String {
    if mins < 60 {
        format!("{} 分钟", mins)
    } else {
        let h = mins / 60;
        let m = mins % 60;
        if m == 0 {
            format!("{} 小时", h)
        } else {
            format!("{} 小时 {} 分钟", h, m)
        }
    }
}

/// Formats minutes compactly for the restrained sidebar status whisper (`45m`, `1h20m`).
pub fn format_duration_compact(mins: u32) -> String {
    if mins < 60 {
        format!("{}m", mins)
    } else {
        let h = mins / 60;
        let m = mins % 60;
        if m == 0 {
            format!("{}h", h)
        } else {
            format!("{}h{:02}m", h, m)
        }
    }
}

/// Persisted daily wellness runtime snapshot so app restarts never lose today's focus time,
/// breaks taken, or "mute today" preference.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellnessRuntimeSnapshot {
    pub active_date: NaiveDate,
    pub continuous_secs: u64,
    pub today_secs: u64,
    pub breaks_taken_today: u32,
    pub muted_date: Option<NaiveDate>,
    pub snooze_until_rfc3339: Option<String>,
    pub last_saved_rfc3339: String,
}

/// In-memory human-rhythm session tracker (safe against sleep/idle spikes & prompt spam).
#[derive(Debug, Clone)]
pub struct WellnessTracker {
    pub active_date: NaiveDate,
    pub continuous_secs: u64,
    pub today_secs: u64,
    pub breaks_taken_today: u32,
    pub last_tick_at: DateTime<Local>,
    pub last_persisted_at: DateTime<Local>,
    pub snooze_until: Option<DateTime<Local>>,
    pub muted_date: Option<NaiveDate>,
    pub last_prompt_at: HashMap<WellnessCareKind, DateTime<Local>>,
    pub active_prompt: Option<WellnessCarePrompt>,
}

impl WellnessTracker {
    pub fn new(now: DateTime<Local>) -> Self {
        Self {
            active_date: now.date_naive(),
            continuous_secs: 0,
            today_secs: 0,
            breaks_taken_today: 0,
            last_tick_at: now,
            last_persisted_at: now,
            snooze_until: None,
            muted_date: None,
            last_prompt_at: HashMap::new(),
            active_prompt: None,
        }
    }

    /// Restores from persisted snapshot cleanly: same local day preserves today_secs/breaks/mute;
    /// continuous_secs is preserved only if the restart gap was < 10 minutes.
    pub fn from_snapshot(now: DateTime<Local>, snap: WellnessRuntimeSnapshot) -> Self {
        let today = now.date_naive();
        if snap.active_date != today {
            return Self::new(now);
        }
        let gap_secs = chrono::DateTime::parse_from_rfc3339(&snap.last_saved_rfc3339)
            .ok()
            .map(|dt| (now - dt.with_timezone(&Local)).num_seconds().max(0))
            .unwrap_or(9999);
        let cont = if gap_secs < 600 { snap.continuous_secs } else { 0 };
        let snooze_until = snap
            .snooze_until_rfc3339
            .as_deref()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Local))
            .filter(|dt| *dt > now);
        Self {
            active_date: today,
            continuous_secs: cont,
            today_secs: snap.today_secs,
            breaks_taken_today: snap.breaks_taken_today,
            last_tick_at: now,
            last_persisted_at: now,
            snooze_until,
            muted_date: snap.muted_date.filter(|d| *d == today),
            last_prompt_at: HashMap::new(),
            active_prompt: None,
        }
    }

    pub fn to_snapshot(&self, now: DateTime<Local>) -> WellnessRuntimeSnapshot {
        WellnessRuntimeSnapshot {
            active_date: self.active_date,
            continuous_secs: self.continuous_secs,
            today_secs: self.today_secs,
            breaks_taken_today: self.breaks_taken_today,
            muted_date: self.muted_date,
            snooze_until_rfc3339: self.snooze_until.map(|dt| dt.to_rfc3339()),
            last_saved_rfc3339: now.to_rfc3339(),
        }
    }

    pub fn should_persist(&self, now: DateTime<Local>) -> bool {
        (now - self.last_persisted_at).num_seconds() >= 60
    }

    /// Advances elapsed time cleanly. Gaps >= 10 minutes are treated as natural user breaks
    /// (resetting the continuous counter instead of falsely nagging after sleep/idle).
    pub fn tick(&mut self, now: DateTime<Local>, policy: &WellnessPolicy) -> Option<WellnessCarePrompt> {
        let today = now.date_naive();
        if today != self.active_date {
            self.active_date = today;
            self.today_secs = 0;
            self.continuous_secs = 0;
            self.breaks_taken_today = 0;
            self.last_prompt_at.clear();
            self.active_prompt = None;
        }

        let delta = (now - self.last_tick_at).num_seconds();
        if delta > 0 {
            let delta_u = delta as u64;
            if delta_u >= 600 {
                // User stepped away >= 10 min -> natural break detected!
                self.continuous_secs = 0;
                self.active_prompt = None;
            } else {
                self.continuous_secs = self.continuous_secs.saturating_add(delta_u);
                self.today_secs = self.today_secs.saturating_add(delta_u);
            }
            self.last_tick_at = now;
        }

        if !policy.enabled {
            self.active_prompt = None;
            return None;
        }
        if self.muted_date == Some(today) {
            self.active_prompt = None;
            return None;
        }
        if let Some(until) = self.snooze_until {
            if now < until {
                self.active_prompt = None;
                return None;
            }
            self.snooze_until = None;
        }

        // Keep currently visible prompt until user acts on it
        if self.active_prompt.is_some() {
            return self.active_prompt.clone();
        }

        let prompt = self.evaluate_new_prompt(now, policy);
        if let Some(ref p) = prompt {
            self.last_prompt_at.insert(p.kind, now);
            self.active_prompt = Some(p.clone());
        }
        prompt
    }

    fn cooled_down(&self, kind: WellnessCareKind, now: DateTime<Local>, cooldown_mins: i64) -> bool {
        match self.last_prompt_at.get(&kind) {
            None => true,
            Some(last) => (now - *last).num_minutes() >= cooldown_mins,
        }
    }

    fn evaluate_new_prompt(&self, now: DateTime<Local>, policy: &WellnessPolicy) -> Option<WellnessCarePrompt> {
        let cont_mins = (self.continuous_secs / 60) as u32;
        let today_mins = (self.today_secs / 60) as u32;
        let hour = now.hour() as u8;
        let minute = now.minute() as u8;
        let clock_str = format!("{:02}:{:02}", hour, minute);

        // Priority 1: Deep late night (00:00–04:59) after >= 15 min active
        if hour < 5 && cont_mins >= 15 && self.cooled_down(WellnessCareKind::DeepLateNight, now, 45) {
            return Some(WellnessCarePrompt {
                kind: WellnessCareKind::DeepLateNight,
                badge: format!("深夜 {}", clock_str),
                message: format!(
                    "已经凌晨 {}，你已连续专注 {}（今日累计 {}）。熬夜很伤精力，记得保存好进度早点休息。",
                    clock_str,
                    format_duration_zh(cont_mins),
                    format_duration_zh(today_mins.max(cont_mins))
                ),
                continuous_mins: cont_mins,
                today_mins: today_mins.max(cont_mins),
                is_late_night: true,
            });
        }

        // Priority 2: Late-night wind-down (e.g. 23:00–23:59 or 22:00–23:59) after >= 20 min active
        if policy.late_night_hour >= 21
            && hour >= policy.late_night_hour
            && cont_mins >= 20
            && self.cooled_down(WellnessCareKind::LateNightWindDown, now, 60)
        {
            return Some(WellnessCarePrompt {
                kind: WellnessCareKind::LateNightWindDown,
                badge: format!("夜深 {}", clock_str),
                message: format!(
                    "已经 {}，今日已累计专注 {}。临近休息时间，收个尾准备睡觉吧，明天思路会更清晰。",
                    clock_str,
                    format_duration_zh(today_mins.max(cont_mins))
                ),
                continuous_mins: cont_mins,
                today_mins: today_mins.max(cont_mins),
                is_late_night: true,
            });
        }

        // Priority 3: Mealtime care (Lunch 12:00–13:15 or Dinner 18:15–19:45) if focused >= 25 min
        let mins_of_day = (hour as u32) * 60 + (minute as u32);
        let is_lunch = (12 * 60..=13 * 60 + 15).contains(&mins_of_day);
        let is_dinner = (18 * 60 + 15..=19 * 60 + 45).contains(&mins_of_day);
        if policy.meal_reminders
            && (is_lunch || is_dinner)
            && cont_mins >= 25
            && self.cooled_down(WellnessCareKind::MealTimeCare, now, 180)
        {
            let meal = if is_lunch { "午饭" } else { "晚饭" };
            return Some(WellnessCarePrompt {
                kind: WellnessCareKind::MealTimeCare,
                badge: format!("{}时间 {}", meal, clock_str),
                message: format!(
                    "已经 {} {}点啦，你已连续专注 {}。别忙忘吃饭，先去吃顿热乎的再回来继续。",
                    clock_str,
                    meal,
                    format_duration_zh(cont_mins)
                ),
                continuous_mins: cont_mins,
                today_mins: today_mins.max(cont_mins),
                is_late_night: false,
            });
        }

        // Priority 4: Hydration reminder (default 90 min) — checked before LongContinuousSession
        // so that at 90m/180m (multiples of 45m), Stretch's 45m cooldown NEVER permanently shadows Hydration!
        let hydro_threshold = policy.hydration_mins.clamp(30, 240);
        if cont_mins >= hydro_threshold
            && self.cooled_down(WellnessCareKind::HydrationCare, now, hydro_threshold as i64)
        {
            return Some(WellnessCarePrompt {
                kind: WellnessCareKind::HydrationCare,
                badge: "补水提醒".into(),
                message: format!(
                    "已经连续专注 {}，顺手补充一杯温水，让大脑保持清爽节奏。",
                    format_duration_zh(cont_mins)
                ),
                continuous_mins: cont_mins,
                today_mins: today_mins.max(cont_mins),
                is_late_night: false,
            });
        }

        // Priority 5: Long continuous session stretch & eye rest (default 45 min)
        let focus_threshold = policy.continuous_focus_mins.clamp(15, 180);
        if cont_mins >= focus_threshold
            && self.cooled_down(
                WellnessCareKind::LongContinuousSession,
                now,
                focus_threshold as i64,
            )
        {
            return Some(WellnessCarePrompt {
                kind: WellnessCareKind::LongContinuousSession,
                badge: format!("已专注 {}", format_duration_compact(cont_mins)),
                message: format!(
                    "你已经连续专注 {}（今日累计 {}），起来活动一下肩颈、远眺 20 秒、喝口水放松片刻吧。",
                    format_duration_zh(cont_mins),
                    format_duration_zh(today_mins.max(cont_mins))
                ),
                continuous_mins: cont_mins,
                today_mins: today_mins.max(cont_mins),
                is_late_night: false,
            });
        }

        None
    }

    /// User clicked "我去活动一下": resets continuous focus timer and counts a healthy break.
    pub fn record_break(&mut self, now: DateTime<Local>) {
        self.continuous_secs = 0;
        self.breaks_taken_today = self.breaks_taken_today.saturating_add(1);
        self.active_prompt = None;
        self.last_tick_at = now;
    }

    /// Silences wellness prompts calmly for `mins` minutes.
    pub fn snooze(&mut self, now: DateTime<Local>, mins: i64) {
        self.active_prompt = None;
        self.snooze_until = Some(now + chrono::Duration::minutes(mins.max(5)));
        self.last_tick_at = now;
    }

    /// Mutes wellness prompts for the rest of the current local day.
    pub fn mute_today(&mut self, now: DateTime<Local>) {
        self.active_prompt = None;
        self.muted_date = Some(now.date_naive());
    }

    /// Builds a gentle sample prompt so users can preview the exact experience on demand.
    pub fn trigger_preview(&mut self, now: DateTime<Local>, late_night: bool) -> WellnessCarePrompt {
        let cont = ((self.continuous_secs / 60) as u32).max(45);
        let today = ((self.today_secs / 60) as u32).max(cont + 35);
        let clock_str = format!("{:02}:{:02}", now.hour(), now.minute());
        let prompt = if late_night {
            WellnessCarePrompt {
                kind: WellnessCareKind::DeepLateNight,
                badge: format!("夜深 {}", clock_str),
                message: format!(
                    "已经 {}，今日已累计专注 {}。熬夜很伤精力，记得保存好进度早点休息，明天思路会更清晰。",
                    clock_str,
                    format_duration_zh(today)
                ),
                continuous_mins: cont,
                today_mins: today,
                is_late_night: true,
            }
        } else {
            WellnessCarePrompt {
                kind: WellnessCareKind::LongContinuousSession,
                badge: format!("已专注 {}", format_duration_compact(cont)),
                message: format!(
                    "你已经连续专注 {}（今日累计 {}），起来活动一下肩颈、远眺 20 秒、喝口水放松片刻吧。",
                    format_duration_zh(cont),
                    format_duration_zh(today)
                ),
                continuous_mins: cont,
                today_mins: today,
                is_late_night: false,
            }
        };
        self.active_prompt = Some(prompt.clone());
        prompt
    }

    pub fn summary(&self, now: DateTime<Local>) -> WellnessSummary {
        let snoozed_remaining_mins = self
            .snooze_until
            .map(|u| (u - now).num_minutes().max(0) as u32)
            .unwrap_or(0);
        WellnessSummary {
            continuous_mins: (self.continuous_secs / 60) as u32,
            today_mins: (self.today_secs / 60) as u32,
            breaks_taken_today: self.breaks_taken_today,
            muted_today: self.muted_date == Some(now.date_naive()),
            snoozed_remaining_mins,
            active_prompt: self.active_prompt.clone(),
        }
    }
}
