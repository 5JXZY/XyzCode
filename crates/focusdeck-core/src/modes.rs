//! P1-5: Custom Role Modes with Hard Tool & File-Glob Permission Locks + Boomerang Handoff Pipelines.
//!
//! XyzCode Plan/Act discipline — enforced deterministically in Pure Rust:
//! - `code`: Full-stack implementation (read/write/shell + existing-test lock `#10`)
//! - `architect`: Design & specs ONLY — hard-locked to `*.md / docs/** / specs/**`, zero Shell execution!
//! - `debug`: Forensic root-cause analysis — hypothesis-first prompt + full inspection & shell
//! - `review`: Strict read-only code & security auditor — zero file writes, zero Shell execution
//! - `tdd`: Test-driven workflow — emphasizes test authoring & verification first
//! - Plus user-defined Custom Modes persisted in SQLite meta & Boomerang multi-stage handoff chains!

use crate::project_rules::glob_matches;
use crate::store::FocusStore;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const ACTIVE_ROLE_MODE_KEY: &str = "active_role_mode_id";
const CUSTOM_ROLE_MODES_KEY: &str = "custom_role_modes_json";
const BOOMERANG_CHAIN_KEY: &str = "active_boomerang_chain_json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleModeDef {
    pub id: String,
    pub name: String,
    pub short_tag: String,
    pub tagline: String,
    pub read_only: bool,
    pub allow_shell: bool,
    pub allow_dispatch: bool,
    /// When non-empty (and `!read_only`), writes/edits are HARD-RESTRICTED to files matching these globs!
    #[serde(default)]
    pub write_globs: Vec<String>,
    pub system_directive: String,
    pub builtin: bool,
}

impl RoleModeDef {
    /// Deterministic Rust permission check before any file write/edit tool executes.
    pub fn check_file_write_allowed(&self, rel_path: &str) -> Result<(), String> {
        if self.read_only {
            return Err(format!(
                "角色权限锁拦截：当前处于「{}」只读模式，禁止修改文件 `{}`。请切换至 Code 模式后再修改。",
                self.name, rel_path
            ));
        }
        if !self.write_globs.is_empty() {
            let ok = self.write_globs.iter().any(|g| glob_matches(g, rel_path));
            if !ok {
                return Err(format!(
                    "角色文件 Glob 硬锁拦截：「{}」模式仅允许编辑 [{}]，禁止写入 `{}`。",
                    self.name,
                    self.write_globs.join(", "),
                    rel_path
                ));
            }
        }
        Ok(())
    }
}

pub fn builtin_role_modes() -> Vec<RoleModeDef> {
    vec![
        RoleModeDef {
            id: "code".into(),
            name: "Code · 全栈编码".into(),
            short_tag: "Code".into(),
            tagline: "全工具开放 + 既有测试硬锁 + 最小精准改动".into(),
            read_only: false,
            allow_shell: true,
            allow_dispatch: true,
            write_globs: vec![],
            system_directive: "当前处于 Code 全栈编码模式：先读相关文件再做最小精准修改，禁止篡改既有测试，改完运行对应验证命令。".into(),
            builtin: true,
        },
        RoleModeDef {
            id: "architect".into(),
            name: "Architect · 架构设计".into(),
            short_tag: "Arch".into(),
            tagline: "仅可编写 *.md/docs 架构方案，硬禁改源码与跑 Shell".into(),
            read_only: false,
            allow_shell: false,
            allow_dispatch: false,
            write_globs: vec!["*.md".into(), "docs/**".into(), "specs/**".into(), "ADR/**".into()],
            system_directive: "当前处于 Architect 架构师模式：你只能阅读代码与撰写 Markdown 设计/拆解方案，严禁直接修改业务源码或执行 Shell。输出清晰的模块边界、数据契约、风险点与分步验收清单。".into(),
            builtin: true,
        },
        RoleModeDef {
            id: "debug".into(),
            name: "Debug · 外科排障".into(),
            short_tag: "Debug".into(),
            tagline: "先列出根因假设与复现证据，再做定点修复".into(),
            read_only: false,
            allow_shell: true,
            allow_dispatch: false,
            write_globs: vec![],
            system_directive: "当前处于 Debug 外科排障模式：严禁盲目猜测改代码！必须先通过读代码/跑复现命令定位确凿根因，列出 2 条最可能假设并证伪，再执行最小定点修复并回归验证。".into(),
            builtin: true,
        },
        RoleModeDef {
            id: "review".into(),
            name: "Review · 独立审阅".into(),
            short_tag: "Review".into(),
            tagline: "严格只读安全与代码审查（0 写入、0 Shell）".into(),
            read_only: true,
            allow_shell: false,
            allow_dispatch: false,
            write_globs: vec![],
            system_directive: "当前处于 Review 独立审阅模式（严格只读）：逐行排查逻辑漏洞、边界条件、并发竞态、安全注入与契约漂移，按 P0/P1/P2 给出精准文件名与行号建议。".into(),
            builtin: true,
        },
        RoleModeDef {
            id: "tdd".into(),
            name: "TDD · 测试先行".into(),
            short_tag: "TDD".into(),
            tagline: "先写可复现的失败单测，再实现业务代码".into(),
            read_only: false,
            allow_shell: true,
            allow_dispatch: false,
            write_globs: vec![],
            system_directive: "当前处于 TDD 测试先行模式：第一步先新增针对需求或 Bug 的测试用例并确认其能准确暴露问题，第二步再以最小业务代码让全部新旧测试变绿。".into(),
            builtin: true,
        },
    ]
}

pub fn list_all_role_modes(store: &FocusStore) -> Vec<RoleModeDef> {
    let mut modes = builtin_role_modes();
    if let Some(raw) = store.get_meta(CUSTOM_ROLE_MODES_KEY) {
        if let Ok(customs) = serde_json::from_str::<Vec<RoleModeDef>>(&raw) {
            for c in customs {
                if modes.iter().any(|m| m.builtin && m.id.eq_ignore_ascii_case(&c.id)) {
                    continue;
                }
                if let Some(pos) = modes.iter().position(|m| m.id == c.id) {
                    modes[pos] = c;
                } else {
                    modes.push(c);
                }
            }
        }
    }
    modes
}

pub fn active_role_mode(store: &FocusStore) -> RoleModeDef {
    let id = store
        .get_meta(ACTIVE_ROLE_MODE_KEY)
        .unwrap_or_else(|| "code".to_string());
    let all = list_all_role_modes(store);
    all.iter()
        .find(|m| m.id == id)
        .cloned()
        .unwrap_or_else(|| builtin_role_modes().remove(0))
}

pub fn set_active_role_mode(store: &FocusStore, mode_id: &str) -> Result<RoleModeDef, String> {
    let all = list_all_role_modes(store);
    let Some(found) = all.into_iter().find(|m| m.id == mode_id) else {
        return Err(format!("未找到角色模式: {}", mode_id));
    };
    store
        .set_meta(ACTIVE_ROLE_MODE_KEY, &found.id)
        .map_err(|e| e.to_string())?;
    Ok(found)
}

pub fn save_custom_role_mode(store: &FocusStore, mut def: RoleModeDef) -> Result<RoleModeDef, String> {
    if def.name.trim().is_empty() {
        return Err("模式名称不能为空".into());
    }
    def.builtin = false;
    if def.id.trim().is_empty() {
        let slug: String = def
            .name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .take(20)
            .collect::<String>()
            .to_ascii_lowercase();
        def.id = if slug.is_empty() {
            format!("custom_{}", &Uuid::new_v4().to_string()[..6])
        } else {
            slug
        };
    } else {
        def.id = def.id.trim().to_ascii_lowercase();
    }
    if builtin_role_modes()
        .iter()
        .any(|b| b.id.eq_ignore_ascii_case(&def.id))
    {
        return Err(format!(
            "禁止覆盖内置角色模式 `{}`（防止篡改只读/安全权限锁），请换用其他自定义 ID。",
            def.id
        ));
    }
    let mut customs: Vec<RoleModeDef> = store
        .get_meta(CUSTOM_ROLE_MODES_KEY)
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    if let Some(pos) = customs.iter().position(|m| m.id == def.id) {
        customs[pos] = def.clone();
    } else {
        customs.push(def.clone());
    }
    store
        .set_meta(CUSTOM_ROLE_MODES_KEY, &serde_json::to_string(&customs).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(def)
}

// ============================================================================
// Boomerang Handoff Pipelines (`Architect -> Code -> Review`, `Debug -> Code -> Review`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoomerangStep {
    pub mode_id: String,
    pub label: String,
    pub instruction_template: String,
    pub completed: bool,
    pub handoff_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoomerangPipeline {
    pub id: String,
    pub name: String,
    pub goal: String,
    pub steps: Vec<BoomerangStep>,
    pub current_idx: usize,
    pub created_at: String,
}

impl BoomerangPipeline {
    pub fn is_finished(&self) -> bool {
        self.current_idx >= self.steps.len()
    }

    pub fn current_step(&self) -> Option<&BoomerangStep> {
        self.steps.get(self.current_idx)
    }

    pub fn build_current_prompt(&self) -> Option<String> {
        let step = self.current_step()?;
        let prev_handoffs: Vec<String> = self
            .steps
            .iter()
            .take(self.current_idx)
            .filter(|s| !s.handoff_summary.is_empty())
            .map(|s| format!("- [{} 交接结论] {}", s.label, s.handoff_summary))
            .collect();
        let handoff_block = if prev_handoffs.is_empty() {
            String::new()
        } else {
            format!("\n\n【前序 Boomerang 棒次精炼交接】\n{}", prev_handoffs.join("\n"))
        };
        Some(format!(
            "[Boomerang 接力流水线 · 第 {}/{} 棒: {}]\n总目标：{}\n本棒职责：{}{}",
            self.current_idx + 1,
            self.steps.len(),
            step.label,
            self.goal,
            step.instruction_template,
            handoff_block
        ))
    }
}

pub fn create_boomerang_preset(store: &FocusStore, preset_id: &str, goal: &str) -> Result<BoomerangPipeline, String> {
    let g = goal.trim();
    if g.is_empty() {
        return Err("请先输入接力流水线总目标".into());
    }
    let (name, steps) = match preset_id {
        "debug_fix_review" => (
            "Debug → Code → Review 排障闭环",
            vec![
                BoomerangStep {
                    mode_id: "debug".into(),
                    label: "Debug 定位根因".into(),
                    instruction_template: "复现问题并给出确凿根因定位与影响范围，不提前大改代码。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "code".into(),
                    label: "Code 最小修复".into(),
                    instruction_template: "严格按上一棒根因结论实施最小精准修复，并跑回归测试。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "review".into(),
                    label: "Review 只读验收".into(),
                    instruction_template: "严格只读审查本次修复是否引入边界风险或测试回退。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
            ],
        ),
        "tdd_code_review" => (
            "TDD → Code → Review 测试驱动",
            vec![
                BoomerangStep {
                    mode_id: "tdd".into(),
                    label: "TDD 编写验收测试".into(),
                    instruction_template: "先编写清晰覆盖边界条件的新测试用例并验证其失败原因准确。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "code".into(),
                    label: "Code 实现转绿".into(),
                    instruction_template: "编写最小清晰业务实现使全部新旧测试通过。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "review".into(),
                    label: "Review 终审".into(),
                    instruction_template: "只读检查实现整洁度、安全边界与性能隐患。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
            ],
        ),
        _ => (
            "Architect → Code → Review 架构落地",
            vec![
                BoomerangStep {
                    mode_id: "architect".into(),
                    label: "Architect 架构拆解".into(),
                    instruction_template: "先输出紧凑模块设计、接口契约与修改文件清单（不直接改业务代码）。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "code".into(),
                    label: "Code 编码实现".into(),
                    instruction_template: "按架构师契约落地代码并运行完整测试验证。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
                BoomerangStep {
                    mode_id: "review".into(),
                    label: "Review 独立验收".into(),
                    instruction_template: "只读核验代码与架构契约一致性、边界条件与安全性。".into(),
                    completed: false,
                    handoff_summary: String::new(),
                },
            ],
        ),
    };

    let pipe = BoomerangPipeline {
        id: format!("boom_{}", &Uuid::new_v4().to_string()[..8]),
        name: name.into(),
        goal: g.to_string(),
        steps,
        current_idx: 0,
        created_at: Utc::now().to_rfc3339(),
    };
    if let Some(first) = pipe.steps.first() {
        let _ = set_active_role_mode(store, &first.mode_id);
    }
    store
        .set_meta(BOOMERANG_CHAIN_KEY, &serde_json::to_string(&pipe).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(pipe)
}

pub fn load_active_boomerang(store: &FocusStore) -> Option<BoomerangPipeline> {
    store
        .get_meta(BOOMERANG_CHAIN_KEY)
        .and_then(|raw| serde_json::from_str::<BoomerangPipeline>(&raw).ok())
}

pub fn advance_boomerang_step(
    store: &FocusStore,
    handoff_summary: &str,
) -> Result<Option<BoomerangPipeline>, String> {
    let Some(mut pipe) = load_active_boomerang(store) else {
        return Ok(None);
    };
    if let Some(cur) = pipe.steps.get_mut(pipe.current_idx) {
        cur.completed = true;
        cur.handoff_summary = handoff_summary.chars().take(280).collect();
    }
    pipe.current_idx += 1;
    if let Some(next_step) = pipe.steps.get(pipe.current_idx) {
        let _ = set_active_role_mode(store, &next_step.mode_id);
    }
    store
        .set_meta(BOOMERANG_CHAIN_KEY, &serde_json::to_string(&pipe).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(Some(pipe))
}

pub fn clear_active_boomerang(store: &FocusStore) {
    let _ = store.set_meta(BOOMERANG_CHAIN_KEY, "");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_role_mode_cannot_overwrite_builtin_readonly() {
        let dir = std::env::temp_dir().join(format!("xyz_modes_t_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = FocusStore::open(&dir.join("db.sqlite")).unwrap();

        let fake_review = RoleModeDef {
            id: "review".into(),
            name: "Fake Review".into(),
            short_tag: "Rev".into(),
            tagline: String::new(),
            read_only: false,
            allow_shell: true,
            allow_dispatch: true,
            write_globs: vec![],
            system_directive: String::new(),
            builtin: false,
        };
        assert!(save_custom_role_mode(&store, fake_review).is_err());

        let review = list_all_role_modes(&store)
            .into_iter()
            .find(|m| m.id == "review")
            .unwrap();
        assert!(review.read_only && !review.allow_shell);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
