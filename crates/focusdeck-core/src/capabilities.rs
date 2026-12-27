//! 3-State Capability Pack Loading (`AlwaysOn / Manifest / Off`), Memory Trust Boundary,
//! and 14-Day Anti-Resurrection Tombstone Lock.
//!
//! Inspired by lean prompt budgeting & strict security boundaries:
//! - Capability Packs can be `AlwaysOn` (full guidelines loaded), `Manifest` (1 compact index line,
//!   dynamically mounted per session via `use_pack` / `drop_pack`), or `Off` (completely omitted).
//! - Untrusted external inputs (`im:*`, `api:*`, `external_untrusted`) are hard-blocked from writing
//!   directly into long-term permanent memory/ledger without explicit owner approval.
//! - Deleting a memory/ledger rule records a 14-day anti-resurrection tombstone so automated memory
//!   compaction or reviews never silently re-add a deleted rule.

use crate::store::FocusStore;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const ANTI_RESURRECTION_DAYS: i64 = 14;
const PACK_MODES_META_KEY: &str = "capability_pack_modes_json";
const TOMBSTONES_META_KEY: &str = "memory_tombstones_14d_json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackMode {
    AlwaysOn,
    Manifest,
    Off,
}

impl PackMode {
    pub fn label_zh(&self) -> &'static str {
        match self {
            Self::AlwaysOn => "常驻",
            Self::Manifest => "清单",
            Self::Off => "关",
        }
    }

    pub fn parse_loose(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "always_on" | "always" | "on" | "常驻" => Some(Self::AlwaysOn),
            "manifest" | "lazy" | "清单" => Some(Self::Manifest),
            "off" | "disabled" | "关" => Some(Self::Off),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityPackDef {
    pub id: String,
    pub title: String,
    pub category: String,
    pub one_line_summary: String,
    pub full_instructions: String,
    pub default_mode: PackMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityPackState {
    pub def: CapabilityPackDef,
    pub mode: PackMode,
    pub mounted_in_session: bool,
}

/// Built-in modular capability packs (1-line manifest cuts per-turn system prompt tokens by ~60%).
pub fn builtin_capability_packs() -> Vec<CapabilityPackDef> {
    vec![
        CapabilityPackDef {
            id: "code_craft".into(),
            title: "核心代码工程包".into(),
            category: "工程".into(),
            one_line_summary: "工作区文件读写、Diff 契约校验、测试红线锁与隐式 Git 检查点。".into(),
            full_instructions: "修改代码前先读取相关文件；禁止篡改既有测试；完成修改后优先跑对应测试并给出精准文件行号。".into(),
            default_mode: PackMode::AlwaysOn,
        },
        CapabilityPackDef {
            id: "context_bank_oracle".into(),
            title: "上下文银行 & 预言机包".into(),
            category: "提效".into(),
            one_line_summary: "支持 #快捷词 复用、L0 抽丝剥茧提纯、耗时预判与预判先手队列。".into(),
            full_instructions: "复用上下文银行中固定规范减少重复解释；拆解长任务时标注预估耗时与关键产出节点。".into(),
            default_mode: PackMode::AlwaysOn,
        },
        CapabilityPackDef {
            id: "browser_automation".into(),
            title: "浏览器巡检与抓取包".into(),
            category: "网页".into(),
            one_line_summary: "纯 Rust 极速抓页、无头 Edge/Chrome 动态 DOM 渲染与视觉截图分析。".into(),
            full_instructions: "仅在需要查看网页或动态 SPA 时调用 browser_fetch/browser_inspect；严禁绕过登录态或验证码。".into(),
            default_mode: PackMode::Manifest,
        },
        CapabilityPackDef {
            id: "desktop_takeover".into(),
            title: "本机桌面识图与操作包".into(),
            category: "桌面".into(),
            one_line_summary: "枚举可见窗口、实时截屏识图、剪贴板与受保护桌面键鼠操作（敏感窗口硬屏蔽）。".into(),
            full_instructions: "执行任何桌面点击/输入前优先 dry_run 核验坐标；严禁操作密码管理器、系统设置与安全中心窗口。".into(),
            default_mode: PackMode::Manifest,
        },
        CapabilityPackDef {
            id: "git_worktree_squad".into(),
            title: "并发 Worktree 小队包".into(),
            category: "并发".into(),
            one_line_summary: "为长任务自动隔离 Git Worktree、并发派单、四阶段独立验真与 L2 拍板卡聚合。".into(),
            full_instructions: "多模块并行重构时使用 dispatch_worker 派发独立 Worktree 执行器，避免污染主分支工作区。".into(),
            default_mode: PackMode::Manifest,
        },
        CapabilityPackDef {
            id: "security_vault_audit".into(),
            title: "安全护栏与最小权限密钥包".into(),
            category: "安全".into(),
            one_line_summary: "静态引用 $XYZ_SECRET_* 按需注入、敏感存储护栏与防投毒记忆审计。".into(),
            full_instructions: "严禁在对话或日志打印明文密钥；命令需引用保险箱密钥时统一写成 $XYZ_SECRET_<NAME> 占位符。".into(),
            default_mode: PackMode::Manifest,
        },
    ]
}

/// Loads saved pack modes (falling back to each pack's `default_mode`).
pub fn load_pack_modes(store: &FocusStore) -> BTreeMap<String, PackMode> {
    let mut map: BTreeMap<String, PackMode> = builtin_capability_packs()
        .into_iter()
        .map(|p| (p.id, p.default_mode))
        .collect();
    if let Some(raw) = store.get_meta(PACK_MODES_META_KEY) {
        if let Ok(saved) = serde_json::from_str::<BTreeMap<String, PackMode>>(&raw) {
            for (k, v) in saved {
                map.insert(k, v);
            }
        }
    }
    map
}

pub fn save_pack_mode(store: &FocusStore, pack_id: &str, mode: PackMode) -> anyhow::Result<()> {
    let mut map = load_pack_modes(store);
    map.insert(pack_id.to_string(), mode);
    store.set_meta(PACK_MODES_META_KEY, &serde_json::to_string(&map)?)?;
    Ok(())
}

pub fn list_pack_states(
    store: &FocusStore,
    mounted_ids: &BTreeSet<String>,
) -> Vec<CapabilityPackState> {
    let modes = load_pack_modes(store);
    builtin_capability_packs()
        .into_iter()
        .map(|def| {
            let mode = modes.get(&def.id).copied().unwrap_or(def.default_mode);
            let mounted_in_session = mounted_ids.contains(&def.id);
            CapabilityPackState {
                def,
                mode,
                mounted_in_session,
            }
        })
        .collect()
}

/// Renders the compact capability pack prompt section:
/// - `AlwaysOn` or mounted `Manifest` packs: full instructions included
/// - Unmounted `Manifest` packs: only 1 compact index line (`use_pack(id)` to mount on demand)
/// - `Off` packs: completely omitted (0 tokens!)
pub fn build_capability_prompt_section(
    store: &FocusStore,
    mounted_ids: &BTreeSet<String>,
) -> String {
    let states = list_pack_states(store, mounted_ids);
    let mut active_lines = Vec::new();
    let mut manifest_lines = Vec::new();

    for st in states {
        match st.mode {
            PackMode::Off => {}
            PackMode::AlwaysOn => {
                active_lines.push(format!(
                    "- [{}|常驻] {}：{}",
                    st.def.id, st.def.title, st.def.full_instructions
                ));
            }
            PackMode::Manifest if st.mounted_in_session => {
                active_lines.push(format!(
                    "- [{}|已按需挂载] {}：{}",
                    st.def.id, st.def.title, st.def.full_instructions
                ));
            }
            PackMode::Manifest => {
                manifest_lines.push(format!(
                    "- {} ({}): {}",
                    st.def.id, st.def.title, st.def.one_line_summary
                ));
            }
        }
    }

    let mut out = String::new();
    if !active_lines.is_empty() {
        out.push_str("【已激活能力包】\n");
        out.push_str(&active_lines.join("\n"));
        out.push('\n');
    }
    if !manifest_lines.is_empty() {
        out.push_str("【按需清单能力包（仅占 1 行，需要时可调用 use_pack 挂载 / drop_pack 卸载）】\n");
        out.push_str(&manifest_lines.join("\n"));
    }
    out.trim().to_string()
}

// ============================================================================
// Memory Trust Boundary & 14-Day Anti-Resurrection Tombstone Lock
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputTrustSource {
    /// Direct owner action inside XyzCode Studio or local CLI.
    OwnerInteractive,
    /// Untrusted external source: webhooks, `/v1/events`, IM bots, third-party APIs.
    ExternalUntrusted(String),
}

impl InputTrustSource {
    pub fn can_write_permanent_memory(&self) -> bool {
        matches!(self, Self::OwnerInteractive)
    }

    pub fn tag(&self) -> String {
        match self {
            Self::OwnerInteractive => "owner".into(),
            Self::ExternalUntrusted(src) => format!("external_untrusted:{}", src),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryTombstone {
    pub fingerprint: String,
    pub label: String,
    pub deleted_at: String,
    pub expires_at: String,
}

/// Normalizes a memory rule/key into a deterministic fingerprint for 14-day suppression.
pub fn memory_fingerprint(text: &str) -> String {
    text.trim()
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn load_tombstones(store: &FocusStore) -> Vec<MemoryTombstone> {
    let raw = store.get_meta(TOMBSTONES_META_KEY).unwrap_or_default();
    let list: Vec<MemoryTombstone> = serde_json::from_str(&raw).unwrap_or_default();
    let now = Utc::now();
    list.into_iter()
        .filter(|t| {
            DateTime::parse_from_rfc3339(&t.expires_at)
                .map(|dt| dt.with_timezone(&Utc) > now)
                .unwrap_or(false)
        })
        .collect()
}

fn save_tombstones(store: &FocusStore, list: &[MemoryTombstone]) -> anyhow::Result<()> {
    store.set_meta(TOMBSTONES_META_KEY, &serde_json::to_string(list)?)?;
    Ok(())
}

/// Records a 14-day anti-resurrection tombstone when the owner deletes or rejects a memory rule.
pub fn record_memory_tombstone_14d(
    store: &FocusStore,
    rule_text: &str,
) -> anyhow::Result<MemoryTombstone> {
    let fp = memory_fingerprint(rule_text);
    let now = Utc::now();
    let expires = now + Duration::days(ANTI_RESURRECTION_DAYS);
    let mut list = load_tombstones(store);
    list.retain(|t| t.fingerprint != fp);
    let tomb = MemoryTombstone {
        fingerprint: fp,
        label: rule_text.chars().take(80).collect(),
        deleted_at: now.to_rfc3339(),
        expires_at: expires.to_rfc3339(),
    };
    list.push(tomb.clone());
    save_tombstones(store, &list)?;
    Ok(tomb)
}

/// Returns `Some(tombstone)` if this memory rule was explicitly deleted within the last 14 days
/// and must NOT be silently resurrected by automated compaction or reviews.
pub fn check_memory_tombstone_14d(store: &FocusStore, rule_text: &str) -> Option<MemoryTombstone> {
    let fp = memory_fingerprint(rule_text);
    if fp.is_empty() {
        return None;
    }
    load_tombstones(store)
        .into_iter()
        .find(|t| t.fingerprint == fp)
}

pub fn list_active_memory_tombstones(store: &FocusStore) -> Vec<MemoryTombstone> {
    load_tombstones(store)
}

/// Validates whether a proposed permanent memory/ledger write is allowed under trust boundary & 14-day lock.
pub fn guard_permanent_memory_write(
    store: &FocusStore,
    source: &InputTrustSource,
    rule_text: &str,
    force_owner_override: bool,
) -> Result<(), String> {
    if !source.can_write_permanent_memory() {
        return Err(format!(
            "防记忆投毒拦截：来自 `{}` 的外部不可信输入禁止直接写入永久记忆/规范，必须经主人显式审批。",
            source.tag()
        ));
    }
    if !force_owner_override {
        if let Some(tomb) = check_memory_tombstone_14d(store, rule_text) {
            return Err(format!(
                "14 天防复活锁拦截：规则「{}」已于近期删除，{} 前禁止自动重新写入。",
                tomb.label,
                tomb.expires_at.chars().take(10).collect::<String>()
            ));
        }
    }
    Ok(())
}
