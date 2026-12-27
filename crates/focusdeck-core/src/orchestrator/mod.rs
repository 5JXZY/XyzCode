//! FocusDeck Studio Pure-Rust Orchestrator — Modularized Architecture:
//! - `mod.rs`: State lifecycle, workspace/mode/provider/settings/ledger/workflows
//! - `chat.rs`: Permanent single-thread chat, L0 FS-Direct `@file` mentions, Diff notes, Terminal
//! - `workers.rs`: Isolated Worker dispatch, Worktree lifecycle, 4-stage verification & L2 emission
//! - `review.rs`: L2 Outbox decisions, F1 Atomic Fork, F2 Drift Guard, F5 Flat GC, L5 Evolution, ROI

mod chat;
mod review;
mod workers;

use crate::agent::{detect_env_provider_keys, discover_cli_drivers};
use crate::arena::{
    adopt_arena_winner as arena_adopt_winner, inspect_contender_metrics, load_arena_leaderboard,
    load_arena_races, ArenaLiveMetrics, ArenaModelStat, ArenaRace,
};
use crate::capabilities::{
    build_capability_prompt_section, guard_permanent_memory_write, list_active_memory_tombstones,
    list_pack_states, record_memory_tombstone_14d, save_pack_mode, CapabilityPackState,
    InputTrustSource, MemoryTombstone, PackMode,
};
use crate::mcp_client::{
    build_external_mcp_prompt_section, call_external_mcp_tool as mcp_call_tool,
    import_mcp_json as mcp_import_json, load_external_mcp_servers,
    probe_external_mcp_server as mcp_probe_server, remove_external_mcp_server as mcp_remove_server,
    set_external_mcp_mode as mcp_set_mode, upsert_external_mcp_server as mcp_upsert_server,
    ExternalMcpServer,
};
use crate::modes::{
    active_role_mode as modes_active, advance_boomerang_step, clear_active_boomerang,
    create_boomerang_preset, list_all_role_modes, load_active_boomerang,
    save_custom_role_mode as modes_save_custom, set_active_role_mode as modes_set_active,
    BoomerangPipeline, RoleModeDef,
};
use crate::project_rules::{
    create_xyz_project_rule, evaluate_project_rules, RulesEvalReport, DEFAULT_RULES_BUDGET_CHARS,
};
use crate::repo_map::{build_repo_map, RepoMapSummary, DEFAULT_REPOMAP_MAX_CHARS};
use crate::worktree_env::{
    allocate_worktree_port_slot, ensure_default_worktreeinclude, generate_pr_draft, PrDraft,
    WorktreePortAllocation,
};
use crate::companion::{
    CompanionAction, CompanionRuntime, CompanionState, EggArchetype, FloatingPetMode, GeneAxis,
    PetMotionTier,
};
use crate::local_gateway::{
    start_local_gateway, ExternalEventItem, GatewayHandle, DEFAULT_GATEWAY_PORT,
};
use crate::notify::{
    send_channel_message, send_desktop_popup, NotificationRecord, NotifyEventKind, NotifyPolicy,
};
use crate::secrets_vault::{SecretMetadata, SecretsVault};
use crate::context_bank::{
    compute_bank_stats, default_seed_entries, distill_context_l0, normalize_shortcut,
    rank_bank_entries, BankCategory, BankEntry, BankStats, DistillReport, HabitCandidate,
};
use crate::oracle::{
    evaluate_next_speculative_move, predict_draft_prompt, predict_task, MoveCondition, MoveStatus,
    NextMoveDecision, OracleCalibration, SpeculativeMove, TaskPrediction,
};
use crate::pet_dex::{resolve_species, PetFamily, PetSpecies};
use crate::pet_ecosystem::{
    breed_chroma_egg, check_anniversary_and_holiday, check_or_invite_visitor,
    feed_pet_from_git_commit, mark_daily_delight, place_snack_in_bowl, rubber_duck_analyze,
    toggle_pasture_member, unlock_pet_skill, CommitFeastReport, DailyTaskKind, PetSkill,
    RubberDuckReply, SnackItem,
};
use crate::pet_retention::{
    advance_adventure, apply_jogress_code, check_warm_return, encode_jogress_code,
    evaluate_secret_recipes, export_profile_svg, open_mystery_chest, render_profile_markdown,
    HabitatDecor, PetAccessory,
};
use crate::professions::get_profession;
use crate::store::FocusStore;
use crate::types::{
    provider_presets, ChatMessage, CliDriverInfo, ComputeSpec, CustomWorkflow, DeadEndEntry,
    DecoupledTelemetry, InteractionMode, LedgerEntry, NotifyChannelConfig, PlanStep,
    PortableSettings, ProviderConfig, ProviderKind, ReasoningEffort, ToolCallRecord,
    COORDINATOR_SESSION_ID,
};
use anyhow::Result;
use chrono::{Timelike, Utc};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU64},
    Arc, Mutex,
};
use uuid::Uuid;

pub fn default_state_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".focusdeck-studio-rs")
}

#[derive(Debug, Clone)]
pub struct TerminalBlock {
    pub id: String,
    pub command: String,
    pub output: String,
    pub exit_code: i32,
    pub duration_ms: u64,
    pub created_at: String,
}

pub struct FocusOrchestrator {
    pub state_dir: PathBuf,
    pub store: Arc<FocusStore>,
    pub coordinator_busy: AtomicBool,
    pub coordinator_cancel: Arc<AtomicBool>,
    pub aci_chars_saved: AtomicU64,
    pub streaming_preview: Mutex<String>,
    pub streaming_reasoning: Arc<Mutex<String>>,
    pub live_tool_calls: Arc<Mutex<Vec<ToolCallRecord>>>,
    pub live_plan_steps: Arc<Mutex<Vec<PlanStep>>>,
    pub live_heartbeat: Mutex<String>,
    pub terminal_history: Mutex<Vec<(String, String, i32)>>, // (command, full raw output, exit_code)
    pub terminal_blocks: Mutex<Vec<TerminalBlock>>,
    pub cli_drivers: Mutex<Vec<CliDriverInfo>>,
    pub companion_rt: Mutex<CompanionRuntime>,
    /// Encrypted local secrets vault (locked by default until passphrase unlock).
    pub secrets_vault: Arc<Mutex<SecretsVault>>,
    /// Mid-flight Enter-Steer queue drained cleanly between agent tool steps.
    pub steer_queue: Arc<Mutex<Vec<String>>>,
    /// Per-session dynamically mounted `Manifest` capability packs (`use_pack` / `drop_pack`).
    pub mounted_packs: Arc<Mutex<BTreeSet<String>>>,
    /// Transient external untrusted event inbox (NEVER auto-writes permanent memory!).
    pub external_events: Mutex<Vec<ExternalEventItem>>,
    /// Live Desktop-Control takeover banner active flag + 1-click pause switch.
    pub desktop_control_active: Arc<AtomicBool>,
    pub desktop_control_paused: Arc<AtomicBool>,
    /// Optional Local Unified API & MCP Gateway handle (OFF by default).
    pub gateway_handle: Mutex<Option<GatewayHandle>>,
    /// P2-8: Toggle attaching Pure-Rust RepoMap architectural skeleton to prompts.
    pub attach_repo_map: AtomicBool,
}

impl FocusOrchestrator {
    pub fn open(state_dir: Option<PathBuf>, default_workspace: Option<PathBuf>) -> Result<Arc<Self>> {
        let dir = state_dir.unwrap_or_else(default_state_dir);
        std::fs::create_dir_all(&dir)?;
        let store = Arc::new(FocusStore::open(&dir.join("focusdeck.sqlite"))?);

        if store.get_meta("workspace_dir").is_none() {
            let ws = default_workspace
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            store.set_meta("workspace_dir", &ws.to_string_lossy())?;
        }
        if store.get_meta("interaction_mode").is_none() {
            store.set_meta("interaction_mode", "steward")?;
        }
        if store.get_meta("profession_id").is_none() {
            store.set_meta("profession_id", "fullstack")?;
        }

        // Seed or seamlessly upgrade built-in welcome message to calm XyzCode copy
        let welcome_body = [
            "XyzCode 工作台已就绪。",
            "",
            "直接输入你的任务，或使用 `@文件` 引用代码、`#快捷词` 调用上下文银行、`Ctrl+K` 派发后台并发任务；右侧会实时展示代码改动与检查点。",
        ]
        .join("\n");
        if store.list_messages(COORDINATOR_SESSION_ID, false, 1).is_empty() {
            let welcome = ChatMessage {
                id: "msg_welcome_0".into(),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: 1,
                role: "assistant".into(),
                content: welcome_body,
                mode: InteractionMode::Steward,
                tool_calls: vec![],
                dispatched_task_ids: vec![],
                model_label: Some("XyzCode".into()),
                reasoning_summary: None,
                plan_steps: vec![],
                artifacts: vec![],
                turn_metrics: None,
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            };
            let _ = store.append_message(&welcome);
        } else {
            store.migrate_welcome_message(&welcome_body, "XyzCode");
        }

        // Seed 6 out-of-the-box Context Bank entries on first initialization (never re-seeds if user intentionally cleared)
        if store.get_meta("context_bank_seeded").is_none() {
            if store.list_bank_entries().is_empty() {
                for seed in default_seed_entries() {
                    let _ = store.upsert_bank_entry(&seed);
                }
            }
            let _ = store.set_meta("context_bank_seeded", "1");
        }

        let drivers = discover_cli_drivers();
        let vault = Arc::new(Mutex::new(SecretsVault::open_locked(&dir)));
        let orch = Arc::new(Self {
            state_dir: dir,
            store,
            coordinator_busy: AtomicBool::new(false),
            coordinator_cancel: Arc::new(AtomicBool::new(false)),
            aci_chars_saved: AtomicU64::new(0),
            streaming_preview: Mutex::new(String::new()),
            streaming_reasoning: Arc::new(Mutex::new(String::new())),
            live_tool_calls: Arc::new(Mutex::new(Vec::new())),
            live_plan_steps: Arc::new(Mutex::new(Vec::new())),
            live_heartbeat: Mutex::new(String::new()),
            terminal_history: Mutex::new(Vec::new()),
            terminal_blocks: Mutex::new(Vec::new()),
            cli_drivers: Mutex::new(drivers),
            companion_rt: Mutex::new(CompanionRuntime::default()),
            secrets_vault: vault,
            steer_queue: Arc::new(Mutex::new(Vec::new())),
            mounted_packs: Arc::new(Mutex::new(BTreeSet::new())),
            external_events: Mutex::new(Vec::new()),
            desktop_control_active: Arc::new(AtomicBool::new(false)),
            desktop_control_paused: Arc::new(AtomicBool::new(false)),
            gateway_handle: Mutex::new(None),
            attach_repo_map: AtomicBool::new(false),
        });
        // Non-punitive 48h warm return + real-world holiday/anniversary check
        let mut comp_st = orch.companion_state();
        let mut dirty = false;
        let mut greeting = None;
        if let Some(reunion_line) = check_warm_return(&mut comp_st) {
            greeting = Some(reunion_line);
            dirty = true;
        }
        if let Some(hol_line) = check_anniversary_and_holiday(&mut comp_st) {
            if greeting.is_none() {
                greeting = Some(hol_line);
            }
            dirty = true;
        }
        if dirty {
            let _ = orch.save_companion_state(&comp_st);
            if let Some(line) = greeting {
                if let Ok(mut rt) = orch.companion_rt.lock() {
                    rt.trigger_action(CompanionAction::Celebrating, Some(line), 0, false, 12);
                }
            }
        }
        Ok(orch)
    }

    // ========================================================================
    // Digital Egg Companion Persistence & Real-Merit Event Hooks
    // ========================================================================

    pub fn companion_state(&self) -> CompanionState {
        self.store
            .get_meta("companion_state")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_companion_state(&self, st: &CompanionState) -> Result<()> {
        self.store
            .set_meta("companion_state", &serde_json::to_string(st)?)
    }

    pub fn adopt_companion(&self, archetype: EggArchetype, nickname: String) -> Result<CompanionState> {
        let fam = match archetype {
            EggArchetype::EmberDragon => PetFamily::Ember,
            EggArchetype::ZenCat => PetFamily::Astral,
            EggArchetype::StarFox => PetFamily::Frost,
            EggArchetype::IronGolem => PetFamily::Iron,
        };
        self.adopt_egg_family(fam, nickname)
    }

    pub fn adopt_egg_family(&self, family: PetFamily, nickname: String) -> Result<CompanionState> {
        let mut st = self.companion_state();
        st.adopted = true;
        st.dismissed_onboarding = true;
        st.visible = true;
        st.family = family;
        st.hatched = false;
        st.xp = 0;
        st.archetype = match family {
            PetFamily::Ember | PetFamily::Volt | PetFamily::Dawn => EggArchetype::EmberDragon,
            PetFamily::Frost | PetFamily::Tide | PetFamily::Verdant => EggArchetype::ZenCat,
            PetFamily::Astral | PetFamily::Shade => EggArchetype::StarFox,
            PetFamily::Iron | PetFamily::Terra => EggArchetype::IronGolem,
        };
        let egg_sp = resolve_species(family, crate::companion::EvolutionStage::Egg, &st.genes);
        st.species_id = egg_sp.id;
        st.unlock_species(egg_sp.id);
        st.nickname = if nickname.trim().is_empty() {
            egg_sp.name.clone()
        } else {
            nickname.trim().to_string()
        };
        st.push_diary(format!("领养了 #{}「{}」({}系)", egg_sp.id, st.display_name(), family.label()));
        self.save_companion_state(&st)?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(format!("{} 已放进孵化巢，开始积累能量破壳吧", st.display_name())),
                0,
                false,
                6,
            );
        }
        Ok(st)
    }

    /// Hatches the currently adopted egg into a Stage 1 living pet from the 240-species encyclopedia!
    pub fn hatch_companion_egg(&self, force_incubator: bool) -> Result<PetSpecies, String> {
        let mut st = self.companion_state();
        let sp = st.hatch_into_pet(force_incubator)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(format!("破壳诞生！#{} {} 来陪你写代码了", sp.id, sp.name)),
                0,
                true,
                10,
            );
        }
        Ok(sp)
    }

    pub fn dismiss_companion_onboarding(&self) -> Result<()> {
        let mut st = self.companion_state();
        st.dismissed_onboarding = true;
        self.save_companion_state(&st)
    }

    pub fn pet_companion(&self) -> String {
        let mut st = self.companion_state();
        let line = st.pet_greeting();
        if st.adopted {
            let (evolved, evo_line) = st.award_merit(CompanionAction::Idle, 2, GeneAxis::Explore, None);
            let _ = self.save_companion_state(&st);
            let out = if evolved { evo_line } else { line };
            if let Ok(mut rt) = self.companion_rt.lock() {
                rt.heart_pop_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
                rt.trigger_action(
                    if evolved { CompanionAction::Celebrating } else { CompanionAction::Idle },
                    Some(out.clone()),
                    2,
                    evolved,
                    4,
                );
            }
            out
        } else {
            line
        }
    }

    pub fn record_companion_merit(
        &self,
        action: CompanionAction,
        delta_xp: u64,
        gene: GeneAxis,
        detail: Option<&str>,
    ) {
        let mut st = self.companion_state();
        if !st.adopted {
            return;
        }
        let (evolved, line) = st.award_merit(action, delta_xp, gene, detail);
        let _ = self.save_companion_state(&st);
        if let Ok(mut rt) = self.companion_rt.lock() {
            let bubble = if st.muted && !evolved { None } else { Some(line) };
            rt.trigger_action(action, bubble, delta_xp, evolved, if evolved { 10 } else { 5 });
        }
    }

    pub fn set_companion_live_action(&self, action: CompanionAction, hold_secs: u64) {
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(action, None, 0, false, hold_secs);
        }
    }

    pub fn ascend_companion_new_egg(
        &self,
        next_archetype: EggArchetype,
        next_nickname: String,
    ) -> Result<CompanionState, String> {
        let mut st = self.companion_state();
        st.ascend_new_generation(next_archetype, next_nickname)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(format!("传代成功！第 {} 代新蛋「{}」已就位", st.generation, st.display_name())),
                0,
                true,
                10,
            );
        }
        Ok(st)
    }

    pub fn ascend_companion_new_family(
        &self,
        next_family: PetFamily,
        next_nickname: String,
    ) -> Result<CompanionState, String> {
        let next_archetype = match next_family {
            PetFamily::Ember | PetFamily::Volt | PetFamily::Dawn => EggArchetype::EmberDragon,
            PetFamily::Frost | PetFamily::Tide | PetFamily::Verdant => EggArchetype::ZenCat,
            PetFamily::Astral | PetFamily::Shade => EggArchetype::StarFox,
            PetFamily::Iron | PetFamily::Terra => EggArchetype::IronGolem,
        };
        let mut st = self.companion_state();
        st.ascend_new_family(next_family, next_archetype, next_nickname)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(format!("传代成功！第 {} 代「{}」已入巢", st.generation, st.display_name())),
                0,
                true,
                10,
            );
        }
        Ok(st)
    }

    // ---- High-Retention Pet Systems: Chests, Decor, Accessories, Focus Timer, Jogress, Card ----

    pub fn open_companion_chest(&self) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = open_mystery_chest(&mut st)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(CompanionAction::Celebrating, Some(msg.clone()), 0, false, 8);
        }
        Ok(msg)
    }

    pub fn buy_or_toggle_decor(&self, decor: HabitatDecor) -> Result<String, String> {
        let mut st = self.companion_state();
        if st.unlocked_decors.contains(&decor) {
            if let Some(pos) = st.equipped_decors.iter().position(|d| *d == decor) {
                st.equipped_decors.remove(pos);
                self.save_companion_state(&st).map_err(|e| e.to_string())?;
                return Ok(format!("已收起窝棚软装「{}」", decor.label()));
            } else {
                st.equipped_decors.push(decor);
                self.save_companion_state(&st).map_err(|e| e.to_string())?;
                return Ok(format!("已摆上窝棚软装「{}」", decor.label()));
            }
        }
        let cost = decor.cost();
        if st.stardust < cost {
            return Err(format!("星尘不足：解锁「{}」需要 {} 星尘（当前 {}）", decor.label(), cost, st.stardust));
        }
        st.stardust -= cost;
        st.unlocked_decors.push(decor);
        st.equipped_decors.push(decor);
        st.push_diary(format!("用 {} 星尘解锁并摆上了「{}」", cost, decor.label()));
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(format!("已解锁并摆上「{}」(-{} 星尘)", decor.label(), cost))
    }

    pub fn buy_or_toggle_accessory(&self, acc: PetAccessory) -> Result<String, String> {
        let mut st = self.companion_state();
        if st.unlocked_accessories.contains(&acc) {
            if st.equipped_accessory == Some(acc) {
                st.equipped_accessory = None;
                self.save_companion_state(&st).map_err(|e| e.to_string())?;
                return Ok(format!("已取下配饰「{}」", acc.label()));
            } else {
                st.equipped_accessory = Some(acc);
                self.save_companion_state(&st).map_err(|e| e.to_string())?;
                return Ok(format!("已为伙伴戴上「{}」", acc.label()));
            }
        }
        let cost = acc.cost();
        if st.stardust < cost {
            return Err(format!("星尘不足：解锁「{}」需要 {} 星尘（当前 {}）", acc.label(), cost, st.stardust));
        }
        st.stardust -= cost;
        st.unlocked_accessories.push(acc);
        st.equipped_accessory = Some(acc);
        st.push_diary(format!("用 {} 星尘解锁并戴上了「{}」", cost, acc.label()));
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(format!("已解锁并戴上「{}」(-{} 星尘)", acc.label(), cost))
    }

    pub fn start_companion_focus_timer(&self, minutes: u32) {
        let mins = minutes.clamp(1, 90);
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.focus_timer_mins = mins;
            rt.focus_timer_end = Some(std::time::Instant::now() + std::time::Duration::from_secs(mins as u64 * 60));
            rt.trigger_action(
                CompanionAction::Thinking,
                Some(format!("戴上耳机陪你专注 {} 分钟，期间静默免打扰", mins)),
                0,
                false,
                6,
            );
        }
    }

    pub fn cancel_companion_focus_timer(&self) {
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.focus_timer_end = None;
        }
    }

    /// Checks whether an active Focus Timer just hit 0; if so, awards rewards automatically.
    pub fn poll_companion_focus_timer(&self) -> Option<String> {
        let done_mins = {
            let mut rt = self.companion_rt.lock().ok()?;
            if rt.focus_remaining_secs() == Some(0) {
                rt.focus_timer_end = None;
                Some(rt.focus_timer_mins)
            } else {
                None
            }
        };
        done_mins.map(|m| self.complete_companion_focus_session(m))
    }

    pub fn complete_companion_focus_session(&self, minutes: u32) -> String {
        let mut st = self.companion_state();
        st.focus_sessions_done = st.focus_sessions_done.saturating_add(1);
        let xp_bonus = (minutes as u64).max(10) * 2;
        let base_dust = if st.unlocked_skills.contains(&PetSkill::OracleTuner) { 35 } else { 30 };
        st.stardust = st.stardust.saturating_add(base_dust);
        st.pending_chests = st.pending_chests.saturating_add(1);
        let _ = mark_daily_delight(&mut st, DailyTaskKind::Focus);
        let _ = advance_adventure(&mut st, 50);
        let (evolved, _) = st.award_merit(
            CompanionAction::Celebrating,
            xp_bonus,
            GeneAxis::Guard,
            Some(&format!("完成 {} 分钟宠物陪读专注钟", minutes)),
        );
        let _ = evaluate_secret_recipes(&mut st, chrono::Local::now().hour());
        let _ = self.save_companion_state(&st);
        let msg = format!(
            "{} 分钟专注陪读完成！获 +{} XP、+{} 星尘与 1 个工坊礼盒，起身喝口水歇 2 分钟吧",
            minutes, xp_bonus, base_dust
        );
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.focus_timer_end = None;
            rt.trigger_action(CompanionAction::Celebrating, Some(msg.clone()), xp_bonus, evolved, 10);
        }
        msg
    }

    // ---- Ecosystem v2 APIs: Snacks/Visitors, Pasture/Breeding, Git Feast, Rubber Duck, Skills, Ball ----

    pub fn place_companion_snack(&self, snack: SnackItem) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = place_snack_in_bowl(&mut st, snack)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(msg)
    }

    pub fn check_companion_visitor(&self) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = check_or_invite_visitor(&mut st)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(CompanionAction::Celebrating, Some(msg.clone()), 0, false, 8);
        }
        Ok(msg)
    }

    pub fn toggle_companion_pasture(&self, species_id: u16) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = toggle_pasture_member(&mut st, species_id)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(msg)
    }

    pub fn breed_companion_chroma_egg(&self, parent_a: u16, parent_b: u16) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = breed_chroma_egg(&mut st, parent_a, parent_b)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(CompanionAction::Celebrating, Some(msg.clone()), 0, true, 10);
        }
        Ok(msg)
    }

    pub fn feed_companion_from_git(&self) -> Result<Option<CommitFeastReport>, String> {
        let mut st = self.companion_state();
        if !st.adopted {
            return Ok(None);
        }
        let rpt = feed_pet_from_git_commit(&mut st, &self.workspace_dir())?;
        if let Some(ref r) = rpt {
            self.save_companion_state(&st).map_err(|e| e.to_string())?;
            if let Ok(mut rt) = self.companion_rt.lock() {
                rt.trigger_action(
                    if r.is_spaghetti_feast { CompanionAction::Celebrating } else { CompanionAction::Coding },
                    Some(r.message.clone()),
                    if r.is_spaghetti_feast { 28 } else { 14 },
                    false,
                    8,
                );
            }
        }
        Ok(rpt)
    }

    pub fn rubber_duck_with_companion(&self, issue: &str) -> RubberDuckReply {
        let st = self.companion_state();
        let reply = rubber_duck_analyze(&st, issue);
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(CompanionAction::Thinking, Some(reply.opening.clone()), 0, false, 6);
        }
        reply
    }

    pub fn unlock_companion_skill(&self, skill: PetSkill) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = unlock_pet_skill(&mut st, skill)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(msg)
    }

    pub fn has_companion_skill(&self, skill: PetSkill) -> bool {
        self.companion_state().unlocked_skills.contains(&skill)
    }

    /// AutoForager skill: opens all pending mystery chests in one click!
    pub fn forage_all_companion_chests(&self) -> Result<String, String> {
        let mut st = self.companion_state();
        if !st.unlocked_skills.contains(&PetSkill::AutoForager) {
            return Err("需先学会「静默拾荒」技能后才可一键连开全部礼盒".into());
        }
        let n = st.pending_chests;
        if n == 0 {
            return Ok("当前暂无待拾取的礼盒".into());
        }
        let mut last = String::new();
        for _ in 0..n {
            if let Ok(m) = open_mystery_chest(&mut st) {
                last = m;
            }
        }
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(format!("静默拾荒完成：已自动连开 {} 个礼盒（最新：{}）", n, last))
    }

    /// PitfallSentinel skill: checks whether text overlaps with any known Dead-End tombstone.
    pub fn check_pitfall_sentinel(&self, text: &str) -> Option<String> {
        if !self.has_companion_skill(PetSkill::PitfallSentinel) {
            return None;
        }
        let low = text.to_lowercase();
        for de in self.store.list_dead_ends().into_iter().take(20) {
            let sig = de.problem.to_lowercase();
            let kw: String = sig.chars().take(12).collect();
            if kw.len() >= 4 && low.contains(&kw) {
                return Some(format!("防踩坑哨兵提醒：此前踩过类似坑「{}」→ 原因：{}", de.problem, de.reason));
            }
        }
        None
    }

    pub fn record_ball_juggle_score(&self, bounces: u32) -> Option<String> {
        let mut st = self.companion_state();
        if bounces > st.ball_best_bounces {
            st.ball_best_bounces = bounces;
            let bonus = (bounces * 2).min(20);
            st.stardust = st.stardust.saturating_add(bonus);
            let _ = self.save_companion_state(&st);
            return Some(format!("颠球新纪录 {} 连击！获 +{} 星尘", bounces, bonus));
        }
        None
    }

    pub fn companion_jogress_code(&self) -> String {
        encode_jogress_code(&self.companion_state())
    }

    pub fn apply_companion_jogress_code(&self, code: &str) -> Result<String, String> {
        let mut st = self.companion_state();
        let msg = apply_jogress_code(&mut st, code)?;
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(CompanionAction::Celebrating, Some(msg.clone()), 0, true, 10);
        }
        Ok(msg)
    }

    pub fn companion_profile_markdown(&self) -> String {
        render_profile_markdown(&self.companion_state())
    }

    pub fn export_companion_card_svg(&self, custom_path: Option<&Path>) -> Result<PathBuf, String> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("xyzcode-pet-card.svg"));
        export_profile_svg(&self.companion_state(), &path)
    }

    // ========================================================================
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
            tags,
            pinned,
            use_count: prev.as_ref().map(|p| p.use_count).unwrap_or(0),
            last_used_at: prev.as_ref().and_then(|p| p.last_used_at.clone()),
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
                    let mut st = self.companion_state();
                    if st.adopted {
                        st.oracle_combos_count = st.oracle_combos_count.saturating_add(1);
                        if st.unlocked_skills.contains(&PetSkill::OracleTuner) {
                            st.stardust = st.stardust.saturating_add(10);
                        }
                        let _ = evaluate_secret_recipes(&mut st, chrono::Local::now().hour());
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

    pub fn workspace_dir(&self) -> PathBuf {
        self.store
            .get_meta("workspace_dir")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }

    pub fn set_workspace_dir(&self, path: &Path) -> Result<()> {
        let s = path.to_string_lossy().to_string();
        self.store.set_meta("workspace_dir", &s)?;
        let mut recent = self.recent_workspaces();
        recent.retain(|p| !p.eq_ignore_ascii_case(&s));
        recent.insert(0, s);
        recent.truncate(8);
        let _ = self
            .store
            .set_meta("recent_workspaces", &serde_json::to_string(&recent)?);
        Ok(())
    }

    pub fn recent_workspaces(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .store
            .get_meta("recent_workspaces")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cur = self.workspace_dir().to_string_lossy().to_string();
        if !list.iter().any(|p| p.eq_ignore_ascii_case(&cur)) {
            list.insert(0, cur);
        }
        list
    }

    pub fn mode(&self) -> InteractionMode {
        match self.store.get_meta("interaction_mode").as_deref() {
            Some("direct") => InteractionMode::Direct,
            _ => InteractionMode::Steward,
        }
    }

    pub fn set_mode(&self, m: InteractionMode) -> Result<()> {
        let s = match m {
            InteractionMode::Direct => "direct",
            InteractionMode::Steward => "steward",
        };
        self.store.set_meta("interaction_mode", s)
    }

    pub fn profession_id(&self) -> String {
        self.store
            .get_meta("profession_id")
            .unwrap_or_else(|| "fullstack".into())
    }

    pub fn set_profession_id(&self, id: &str) -> Result<()> {
        let p = get_profession(id);
        self.store.set_meta("profession_id", p.id)
    }

    pub fn reasoning_effort(&self) -> ReasoningEffort {
        match self.store.get_meta("reasoning_effort").as_deref() {
            Some("low") => ReasoningEffort::Low,
            Some("medium") => ReasoningEffort::Medium,
            Some("high") => ReasoningEffort::High,
            _ => ReasoningEffort::Auto,
        }
    }

    pub fn set_reasoning_effort(&self, effort: ReasoningEffort) -> Result<()> {
        let s = match effort {
            ReasoningEffort::Auto => "auto",
            ReasoningEffort::Low => "low",
            ReasoningEffort::Medium => "medium",
            ReasoningEffort::High => "high",
        };
        self.store.set_meta("reasoning_effort", s)
    }

    pub fn save_provider(
        &self,
        kind: ProviderKind,
        name: String,
        base_url: String,
        api_key: String,
        default_model: String,
        fast_model: String,
        is_default: bool,
    ) -> Result<ProviderConfig> {
        let now = Utc::now().to_rfc3339();
        let existing = self.store.list_providers();
        let cfg = ProviderConfig {
            id: format!("prov_{}", &Uuid::new_v4().to_string()[..8]),
            kind,
            name: name.trim().to_string(),
            base_url: base_url.trim().trim_end_matches('/').to_string(),
            api_key: api_key.trim().to_string(),
            default_model: default_model.trim().to_string(),
            fast_model: fast_model.trim().to_string(),
            enabled: true,
            is_default: is_default || existing.is_empty(),
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.upsert_provider(&cfg)?;
        Ok(cfg)
    }

    /// Edits an existing provider in-place; leaving `api_key` blank preserves the previously saved key.
    #[allow(clippy::too_many_arguments)]
    pub fn update_provider(
        &self,
        id: &str,
        kind: ProviderKind,
        name: String,
        base_url: String,
        api_key: String,
        default_model: String,
        fast_model: String,
        is_default: bool,
    ) -> Result<ProviderConfig> {
        let existing = self
            .store
            .list_providers()
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("未找到提供商 {}", id))?;
        let final_key = if api_key.trim().is_empty() {
            existing.api_key
        } else {
            api_key.trim().to_string()
        };
        let cfg = ProviderConfig {
            id: existing.id,
            kind,
            name: name.trim().to_string(),
            base_url: base_url.trim().trim_end_matches('/').to_string(),
            api_key: final_key,
            default_model: default_model.trim().to_string(),
            fast_model: fast_model.trim().to_string(),
            enabled: existing.enabled,
            is_default,
            created_at: existing.created_at,
            updated_at: Utc::now().to_rfc3339(),
        };
        self.store.upsert_provider(&cfg)?;
        Ok(cfg)
    }

    /// One-click switch default flagship BYOK provider.
    pub fn set_default_provider(&self, id: &str) -> Result<ProviderConfig> {
        let mut target = self
            .store
            .list_providers()
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("未找到提供商 {}", id))?;
        target.is_default = true;
        target.enabled = true;
        target.updated_at = Utc::now().to_rfc3339();
        self.store.upsert_provider(&target)?;
        Ok(target)
    }

    /// Scans local environment variables (`DEEPSEEK_API_KEY`, `OPENAI_API_KEY`, etc.) and imports them cleanly.
    pub fn import_env_providers(&self) -> Result<Vec<String>> {
        let found = detect_env_provider_keys();
        let presets = provider_presets();
        let existing = self.store.list_providers();
        let mut imported = Vec::new();
        for (kind, var_name, key) in found {
            let Some(preset) = presets.iter().find(|p| p.kind == kind) else { continue };
            if let Some(prev) = existing.iter().find(|p| p.kind == kind) {
                let _ = self.update_provider(
                    &prev.id,
                    kind,
                    prev.name.clone(),
                    prev.base_url.clone(),
                    key,
                    prev.default_model.clone(),
                    prev.fast_model.clone(),
                    prev.is_default,
                )?;
                imported.push(format!("{} (更新自 {})", prev.name, var_name));
            } else {
                let is_first = self.store.list_providers().is_empty();
                let _ = self.save_provider(
                    kind,
                    preset.name.to_string(),
                    preset.base_url.to_string(),
                    key,
                    preset.default_model.to_string(),
                    preset.fast_model.to_string(),
                    is_first,
                )?;
                imported.push(format!("{} (导入自 {})", preset.name, var_name));
            }
        }
        Ok(imported)
    }

    /// Orca Dotfiles Parity: exports sanitized preferences (zero API keys) to `~/.focusdeck-studio-rs/settings.json` or custom path.
    pub fn export_portable_settings(&self, custom_path: Option<&Path>) -> Result<PathBuf> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("settings.json"));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let settings = PortableSettings {
            version: "1.1.0".into(),
            interaction_mode: self.mode(),
            profession_id: self.profession_id(),
            reasoning_effort: self.reasoning_effort(),
            default_compute_spec: self.default_compute_spec(),
            guardrails: self.store.get_guardrails(),
            ui_dark_mode: self.store.get_meta("ui_dark_mode").map(|v| v != "0").unwrap_or(true),
            ui_split_ratio: self
                .store
                .get_meta("ui_split_ratio")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.50)
                .clamp(0.32, 0.72),
            ui_sidebar_open: self.store.get_meta("ui_sidebar_open").map(|v| v != "0").unwrap_or(true),
            ui_split_diff_open: self.store.get_meta("ui_split_diff_open").map(|v| v != "0").unwrap_or(true),
            ui_inspector_open: self.store.get_meta("ui_inspector_open").map(|v| v != "0").unwrap_or(true),
        };
        std::fs::write(&path, serde_json::to_string_pretty(&settings)?)?;
        Ok(path)
    }

    /// Orca Dotfiles Parity: imports sanitized preferences from `settings.json`.
    pub fn import_portable_settings(&self, custom_path: Option<&Path>) -> Result<PortableSettings> {
        let path = custom_path
            .map(PathBuf::from)
            .unwrap_or_else(|| self.state_dir.join("settings.json"));
        let raw = std::fs::read_to_string(&path)?;
        let s: PortableSettings = serde_json::from_str(&raw)?;
        self.set_mode(s.interaction_mode)?;
        self.set_profession_id(&s.profession_id)?;
        self.set_reasoning_effort(s.reasoning_effort)?;
        self.set_default_compute_spec(&s.default_compute_spec)?;
        self.store.save_guardrails(&s.guardrails)?;
        let _ = self.store.set_meta("ui_dark_mode", if s.ui_dark_mode { "1" } else { "0" });
        let _ = self.store.set_meta("ui_split_ratio", &format!("{:.3}", s.ui_split_ratio.clamp(0.32, 0.72)));
        let _ = self.store.set_meta("ui_sidebar_open", if s.ui_sidebar_open { "1" } else { "0" });
        let _ = self.store.set_meta("ui_split_diff_open", if s.ui_split_diff_open { "1" } else { "0" });
        let _ = self.store.set_meta("ui_inspector_open", if s.ui_inspector_open { "1" } else { "0" });
        Ok(s)
    }

    pub fn add_ledger_rule(&self, kind: &str, content: &str) -> Result<LedgerEntry> {
        self.add_ledger_rule_guarded(kind, content, &InputTrustSource::OwnerInteractive, true)
            .map_err(|e| anyhow::anyhow!(e))
    }

    /// Trust-boundary & 14-day anti-resurrection guarded permanent memory write.
    pub fn add_ledger_rule_guarded(
        &self,
        kind: &str,
        content: &str,
        source: &InputTrustSource,
        force_owner_override: bool,
    ) -> Result<LedgerEntry, String> {
        guard_permanent_memory_write(&self.store, source, content, force_owner_override)?;
        let model_label = self
            .store
            .get_default_provider()
            .map(|p| format!("{}/{}", p.name, p.default_model));
        let entry = LedgerEntry {
            id: format!("led_{}", &Uuid::new_v4().to_string()[..8]),
            kind: kind.to_string(),
            content: content.trim().to_string(),
            status: "active".into(),
            hit_count: 0,
            last_hit_at: None,
            created_model: model_label,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store
            .save_ledger(&entry)
            .map_err(|e| e.to_string())?;
        Ok(entry)
    }

    pub fn resolve_ledger_rule(&self, id: &str) -> Result<()> {
        for mut e in self.store.list_ledger(true) {
            if e.id == id {
                e.status = "resolved".into();
                self.store.save_ledger(&e)?;
                // Record 14-day anti-resurrection tombstone so automated reviews never re-add it!
                let _ = record_memory_tombstone_14d(&self.store, &e.content);
                break;
            }
        }
        Ok(())
    }

    pub fn list_memory_tombstones_14d(&self) -> Vec<MemoryTombstone> {
        list_active_memory_tombstones(&self.store)
    }

    // ========================================================================
    // Mid-Flight Enter-Steer, 3-State Capability Packs, Secrets Vault,
    // Desktop-Control Banner, Motion Tier & Local API/MCP Gateway
    // ========================================================================

    pub fn push_steer(&self, message: &str) -> usize {
        let trimmed = message.trim();
        if trimmed.is_empty() {
            return self.pending_steer_count();
        }
        if let Ok(mut q) = self.steer_queue.lock() {
            q.push(trimmed.to_string());
            let len = q.len();
            if let Ok(mut hb) = self.live_heartbeat.lock() {
                *hb = format!("已排入中途纠偏 (Steer #{}): {}", len, trimmed.chars().take(28).collect::<String>());
            }
            return len;
        }
        0
    }

    pub fn drain_steers(&self) -> Vec<String> {
        self.steer_queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    pub fn pending_steer_count(&self) -> usize {
        self.steer_queue.lock().map(|q| q.len()).unwrap_or(0)
    }

    pub fn list_capability_packs(&self) -> Vec<CapabilityPackState> {
        let mounted = self
            .mounted_packs
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default();
        list_pack_states(&self.store, &mounted)
    }

    pub fn set_capability_pack_mode(&self, pack_id: &str, mode: PackMode) -> Result<()> {
        save_pack_mode(&self.store, pack_id, mode)
    }

    pub fn use_capability_pack(&self, pack_id: &str) -> bool {
        if let Ok(mut set) = self.mounted_packs.lock() {
            return set.insert(pack_id.to_string());
        }
        false
    }

    pub fn drop_capability_pack(&self, pack_id: &str) -> bool {
        if let Ok(mut set) = self.mounted_packs.lock() {
            return set.remove(pack_id);
        }
        false
    }

    pub fn capability_prompt_section(&self) -> String {
        let mounted = self
            .mounted_packs
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default();
        build_capability_prompt_section(&self.store, &mounted)
    }

    pub fn vault_exists(&self) -> bool {
        self.secrets_vault
            .lock()
            .map(|v| v.exists_on_disk())
            .unwrap_or(false)
    }

    pub fn vault_is_unlocked(&self) -> bool {
        self.secrets_vault
            .lock()
            .map(|v| v.is_unlocked())
            .unwrap_or(false)
    }

    pub fn vault_unlock(&self, passphrase: &str) -> Result<usize> {
        let mut v = self
            .secrets_vault
            .lock()
            .map_err(|_| anyhow::anyhow!("保险箱锁异常"))?;
        v.init_or_unlock(passphrase)
    }

    pub fn vault_lock(&self) {
        if let Ok(mut v) = self.secrets_vault.lock() {
            v.lock();
        }
    }

    pub fn vault_set_secret(&self, name: &str, value: &str, note: &str) -> Result<SecretMetadata> {
        let mut v = self
            .secrets_vault
            .lock()
            .map_err(|_| anyhow::anyhow!("保险箱锁异常"))?;
        v.set_secret(name, value, note)
    }

    pub fn vault_delete_secret(&self, name: &str) -> Result<bool> {
        let mut v = self
            .secrets_vault
            .lock()
            .map_err(|_| anyhow::anyhow!("保险箱锁异常"))?;
        v.delete_secret(name)
    }

    pub fn vault_list_meta(&self) -> Vec<SecretMetadata> {
        self.secrets_vault
            .lock()
            .map(|v| v.list_meta())
            .unwrap_or_default()
    }

    pub fn ingest_external_event(
        &self,
        source: &str,
        summary: &str,
        trust: InputTrustSource,
    ) -> ExternalEventItem {
        let item = ExternalEventItem {
            id: format!("evt_{}", &Uuid::new_v4().simple().to_string()[..8]),
            source: source.to_string(),
            trust_tag: trust.tag(),
            summary: summary.chars().take(240).collect(),
            received_at: Utc::now().to_rfc3339(),
        };
        if let Ok(mut list) = self.external_events.lock() {
            list.insert(0, item.clone());
            list.truncate(40);
        }
        item
    }

    pub fn list_external_events(&self) -> Vec<ExternalEventItem> {
        self.external_events
            .lock()
            .map(|l| l.clone())
            .unwrap_or_default()
    }

    pub fn set_companion_motion_tier(&self, tier: PetMotionTier) -> Result<CompanionState> {
        let mut st = self.companion_state();
        st.motion_tier = tier;
        self.save_companion_state(&st)?;
        Ok(st)
    }

    pub fn set_floating_pet_mode(&self, mode: FloatingPetMode) -> Result<CompanionState> {
        let mut st = self.companion_state();
        st.floating_mode = mode;
        st.visible = mode != FloatingPetMode::Off;
        self.save_companion_state(&st)?;
        Ok(st)
    }

    pub fn bank_stats(&self) -> BankStats {
        let entries = self.store.list_bank_entries();
        compute_bank_stats(&entries)
    }

    /// Pulls recent main-thread dialogue and runs 0-Token L0 "抽丝剥茧" distillation for 1-click bank deposit!
    pub fn extract_recent_session_for_bank(&self) -> DistillReport {
        let recent = self.store.list_messages(COORDINATOR_SESSION_ID, true, 6);
        let raw = recent
            .into_iter()
            .filter(|m| m.id != "msg_welcome_0")
            .map(|m| format!("[{}] {}", m.role, m.content))
            .collect::<Vec<_>>()
            .join("\n\n");
        distill_context_l0(&raw)
    }

    /// Pre-Flight Draft Oracle (0 Tokens): predicts ETA, cost & risk BEFORE dispatching a task!
    pub fn predict_draft_oracle(
        &self,
        prompt: &str,
        expected_files: &[String],
        check_commands: &[String],
        profile: crate::types::ComputeProfile,
    ) -> TaskPrediction {
        let cal = self.oracle_calibration();
        let dead_ends = self.store.list_dead_ends();
        predict_draft_prompt(prompt, expected_files, check_commands, profile, &dead_ends, &cal)
    }

    pub fn reset_oracle_calibration(&self) -> Result<()> {
        self.store
            .set_meta("oracle_calibration", &serde_json::to_string(&OracleCalibration::default())?)
    }

    // ========================================================================
    // Notification Hub: Policy, Quiet Hours, In-App Inbox & Multi-Channel Dispatch
    // ========================================================================

    pub fn notify_policy(&self) -> NotifyPolicy {
        self.store
            .get_meta("notify_policy_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_notify_policy(&self, pol: &NotifyPolicy) -> Result<()> {
        self.store
            .set_meta("notify_policy_json", &serde_json::to_string(pol)?)
    }

    pub fn list_notifications(&self) -> Vec<NotificationRecord> {
        self.store
            .get_meta("notify_inbox_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save_notifications(&self, list: &[NotificationRecord]) -> Result<()> {
        let trimmed = if list.len() > 60 { &list[..60] } else { list };
        self.store
            .set_meta("notify_inbox_json", &serde_json::to_string(trimmed)?)
    }

    pub fn unread_notification_count(&self) -> usize {
        self.list_notifications().iter().filter(|n| !n.read).count()
    }

    pub fn mark_all_notifications_read(&self) -> Result<()> {
        let mut list = self.list_notifications();
        for item in &mut list {
            item.read = true;
        }
        self.save_notifications(&list)
    }

    pub fn clear_notifications(&self) -> Result<()> {
        self.save_notifications(&[])
    }

    pub fn toggle_notify_channel_enabled(&self, id: &str) -> Result<bool> {
        for mut ch in self.store.list_notify_channels() {
            if ch.id == id {
                ch.enabled = !ch.enabled;
                self.store.save_notify_channel(&ch)?;
                return Ok(ch.enabled);
            }
        }
        Ok(false)
    }

    /// Central Notification Hub: enforces `NotifyPolicy` & Quiet Hours, stores into In-App Inbox,
    /// triggers native OS desktop popup, and fans out asynchronously to all enabled external channels!
    pub fn dispatch_notification(
        &self,
        kind: NotifyEventKind,
        title: &str,
        body: &str,
    ) -> NotificationRecord {
        let pol = self.notify_policy();
        let hour = chrono::Local::now().hour() as u8;
        let (should_interrupt, reason) = pol.should_interrupt(kind, hour);
        let suppressed_by_quiet = !should_interrupt && pol.is_in_quiet_hours(hour);

        let mut results = Vec::new();
        if !should_interrupt {
            results.push(format!("静默拦截：{}", reason));
        } else {
            if pol.desktop_popup_enabled {
                match send_desktop_popup(title, body) {
                    Ok(()) => results.push("桌面弹窗：已送达".into()),
                    Err(e) => results.push(format!("桌面弹窗失败：{}", e)),
                }
            }
            let enabled_chs: Vec<_> = self
                .store
                .list_notify_channels()
                .into_iter()
                .filter(|c| c.enabled)
                .collect();
            if enabled_chs.is_empty() {
                results.push("站内通知箱已记录（未配置外部推送渠道）".into());
            } else {
                results.push(format!("已排入 {} 个外部渠道异步推送", enabled_chs.len()));
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    let t = title.to_string();
                    let b = body.to_string();
                    handle.spawn(async move {
                        for ch in enabled_chs {
                            let _ = send_channel_message(&ch, &t, &b).await;
                        }
                    });
                }
            }
        }

        let rec = NotificationRecord {
            id: format!("ntf_{}", &Uuid::new_v4().simple().to_string()[..8]),
            kind,
            title: title.to_string(),
            body: body.chars().take(280).collect(),
            created_at: Utc::now().to_rfc3339(),
            read: false,
            suppressed_by_quiet,
            delivery_results: results,
        };
        if pol.in_app_feed_enabled {
            let mut list = self.list_notifications();
            list.insert(0, rec.clone());
            let _ = self.save_notifications(&list);
        }
        rec
    }

    pub fn is_desktop_takeover_active(&self) -> bool {
        self.desktop_control_active.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn is_desktop_takeover_paused(&self) -> bool {
        self.desktop_control_paused.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn set_desktop_takeover_paused(&self, paused: bool) {
        self.desktop_control_paused
            .store(paused, std::sync::atomic::Ordering::SeqCst);
        if paused {
            self.desktop_control_active
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }

    pub async fn start_gateway(self: &Arc<Self>, bind_addr: Option<&str>) -> Result<String> {
        if let Some(addr) = self.gateway_addr() {
            return Ok(addr);
        }
        let target = bind_addr
            .map(String::from)
            .unwrap_or_else(|| format!("127.0.0.1:{}", DEFAULT_GATEWAY_PORT));
        let handle = start_local_gateway(Arc::clone(self), &target).await?;
        let addr_str = handle.addr.to_string();
        if let Ok(mut guard) = self.gateway_handle.lock() {
            *guard = Some(handle);
        }
        Ok(addr_str)
    }

    pub fn stop_gateway(&self) {
        if let Ok(mut guard) = self.gateway_handle.lock() {
            if let Some(mut h) = guard.take() {
                h.stop();
            }
        }
    }

    pub fn gateway_addr(&self) -> Option<String> {
        self.gateway_handle
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|h| h.addr.to_string()))
    }

    pub fn add_dead_end(&self, problem: &str, approach: &str, reason: &str) -> Result<DeadEndEntry> {
        let entry = DeadEndEntry {
            id: format!("de_{}", &Uuid::new_v4().to_string()[..8]),
            cwd: self.workspace_dir().to_string_lossy().to_string(),
            problem: problem.trim().to_string(),
            attempted_approach: approach.trim().to_string(),
            reason: reason.trim().to_string(),
            hit_count: 0,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_dead_end(&entry)?;
        Ok(entry)
    }

    pub fn default_compute_spec(&self) -> ComputeSpec {
        self.store
            .get_meta("default_compute_spec")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn set_default_compute_spec(&self, spec: &ComputeSpec) -> Result<()> {
        self.store
            .set_meta("default_compute_spec", &serde_json::to_string(spec)?)
    }

    pub fn get_decoupled_telemetry(&self) -> DecoupledTelemetry {
        self.store.compute_decoupled_telemetry()
    }


    pub fn save_notify_channel(
        &self,
        name: String,
        channel_type: String,
        two_way: bool,
        config: HashMap<String, String>,
    ) -> Result<NotifyChannelConfig> {
        let ch = NotifyChannelConfig {
            id: format!("ch_{}", &Uuid::new_v4().to_string()[..8]),
            name,
            channel_type,
            enabled: true,
            two_way_enabled: two_way,
            config,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_notify_channel(&ch)?;
        Ok(ch)
    }

    pub fn save_custom_workflow(
        &self,
        title: String,
        prompt: String,
        criteria: String,
        expected_files: Vec<String>,
        check_commands: Vec<String>,
        force_flagship: bool,
    ) -> Result<CustomWorkflow> {
        let wf = CustomWorkflow {
            id: format!("wf_{}", &Uuid::new_v4().to_string()[..8]),
            title,
            profession_id: self.profession_id(),
            prompt_skeleton: prompt,
            acceptance_criteria: criteria,
            expected_files,
            check_commands,
            force_flagship,
            use_count: 0,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.save_workflow(&wf)?;
        Ok(wf)
    }

    // ========================================================================
    // P0-1: Pure Rust Outbound MCP Client (Stdio + Streamable HTTP + 3-State Lazy)
    // ========================================================================

    pub fn list_external_mcp_servers(&self) -> Vec<ExternalMcpServer> {
        load_external_mcp_servers(&self.store)
    }

    pub fn upsert_external_mcp_server(&self, srv: ExternalMcpServer) -> Result<ExternalMcpServer> {
        mcp_upsert_server(&self.store, srv)
    }

    pub fn remove_external_mcp_server(&self, id: &str) -> Result<bool> {
        mcp_remove_server(&self.store, id)
    }

    pub fn set_external_mcp_mode(&self, id: &str, mode: PackMode) -> Result<bool> {
        mcp_set_mode(&self.store, id, mode)
    }

    pub fn import_external_mcp_json(&self, raw_json: &str) -> std::result::Result<Vec<ExternalMcpServer>, String> {
        mcp_import_json(&self.store, raw_json)
    }

    pub fn probe_external_mcp(&self, id: &str) -> std::result::Result<ExternalMcpServer, String> {
        mcp_probe_server(&self.store, id, Some(&self.secrets_vault))
    }

    pub fn call_external_mcp(
        &self,
        server_id: &str,
        tool_name: &str,
        arguments: serde_json::Value,
    ) -> std::result::Result<String, String> {
        mcp_call_tool(&self.store, server_id, tool_name, arguments, Some(&self.secrets_vault))
    }

    pub fn external_mcp_prompt_section(&self) -> String {
        let mounted = self
            .mounted_packs
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default();
        build_external_mcp_prompt_section(&self.store, &mounted)
    }

    // ========================================================================
    // P0-2: Zero-Migration Project-Native Rules Engine
    // ========================================================================

    pub fn evaluate_workspace_rules(&self, extra_files: &[String]) -> RulesEvalReport {
        let cwd = self.workspace_dir();
        let mut ctx_files: Vec<String> = extra_files.to_vec();
        let (_, _, diffs) = crate::git::get_workspace_diff(&cwd);
        for d in diffs {
            if !ctx_files.contains(&d.path) {
                ctx_files.push(d.path);
            }
        }
        evaluate_project_rules(&cwd, &ctx_files, DEFAULT_RULES_BUDGET_CHARS)
    }

    pub fn create_workspace_rule(
        &self,
        name: &str,
        description: &str,
        globs: &[String],
        body: &str,
    ) -> std::result::Result<String, String> {
        create_xyz_project_rule(&self.workspace_dir(), name, description, globs, body)
    }

    // ========================================================================
    // P0-3: Parallel Worktree Production Loop (Port Deconfliction & PR Draft)
    // ========================================================================

    pub fn current_worktree_port_allocation(&self) -> WorktreePortAllocation {
        let cwd = self.workspace_dir();
        let cwd_str = cwd.to_string_lossy().to_string();
        let is_primary = !cwd_str.contains(".focusdeck-worktrees");
        allocate_worktree_port_slot(&cwd_str, is_primary)
    }

    pub fn ensure_worktreeinclude(&self) -> std::result::Result<String, String> {
        ensure_default_worktreeinclude(&self.workspace_dir())
    }

    pub fn generate_workspace_pr_draft(&self) -> PrDraft {
        let cwd = self.workspace_dir();
        let tasks = self.store.list_tasks();
        generate_pr_draft(&cwd, &tasks)
    }

    // ========================================================================
    // P1-5: Custom Role Modes + Hard Permission Locks + Boomerang Pipelines
    // ========================================================================

    pub fn list_role_modes(&self) -> Vec<RoleModeDef> {
        list_all_role_modes(&self.store)
    }

    pub fn active_role_mode(&self) -> RoleModeDef {
        modes_active(&self.store)
    }

    pub fn set_active_role_mode(&self, mode_id: &str) -> std::result::Result<RoleModeDef, String> {
        modes_set_active(&self.store, mode_id)
    }

    pub fn save_custom_role_mode(&self, def: RoleModeDef) -> std::result::Result<RoleModeDef, String> {
        modes_save_custom(&self.store, def)
    }

    pub fn start_boomerang_pipeline(
        &self,
        preset_id: &str,
        goal: &str,
    ) -> std::result::Result<BoomerangPipeline, String> {
        create_boomerang_preset(&self.store, preset_id, goal)
    }

    pub fn active_boomerang_pipeline(&self) -> Option<BoomerangPipeline> {
        load_active_boomerang(&self.store)
    }

    pub fn advance_boomerang_pipeline(
        &self,
        handoff_summary: &str,
    ) -> std::result::Result<Option<BoomerangPipeline>, String> {
        advance_boomerang_step(&self.store, handoff_summary)
    }

    pub fn clear_boomerang_pipeline(&self) {
        clear_active_boomerang(&self.store);
    }

    // ========================================================================
    // P1-7: Multi-Model Arena Leaderboard & Winner Adoption
    // ========================================================================

    pub fn list_arena_races(&self) -> Vec<ArenaRace> {
        load_arena_races(&self.store)
    }

    pub fn inspect_arena_contender(&self, c: &crate::arena::ArenaContender) -> ArenaLiveMetrics {
        inspect_contender_metrics(&self.store, c)
    }

    pub fn arena_leaderboard(&self) -> Vec<ArenaModelStat> {
        load_arena_leaderboard(&self.store)
    }

    pub fn adopt_arena_winner(
        &self,
        race_id: &str,
        winner_slot: &str,
    ) -> std::result::Result<String, String> {
        arena_adopt_winner(&self.store, &self.workspace_dir(), race_id, winner_slot)
    }

    // ========================================================================
    // P2-8: Pure-Rust Zero-Dep RepoMap Indexer
    // ========================================================================

    pub fn build_workspace_repo_map(&self) -> RepoMapSummary {
        build_repo_map(&self.workspace_dir(), DEFAULT_REPOMAP_MAX_CHARS)
    }

    pub fn repo_map_attached(&self) -> bool {
        self.attach_repo_map.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn set_repo_map_attached(&self, enabled: bool) {
        self.attach_repo_map
            .store(enabled, std::sync::atomic::Ordering::SeqCst);
    }

    /// v2.1: Immediately requests cancellation of an active streaming coordinator turn.
    pub fn cancel_coordinator_turn(&self) {
        self.coordinator_cancel
            .store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut hb) = self.live_heartbeat.lock() {
            *hb = "正在停止本轮生成...".into();
        }
    }

    /// v2.2 AGY Output: Configurable max autonomous steps per turn (default 25, up to 60).
    pub fn max_agent_steps(&self) -> usize {
        self.store.get_guardrails().max_agent_steps.clamp(8, 60)
    }

    pub fn set_max_agent_steps(&self, steps: usize) -> Result<()> {
        let mut g = self.store.get_guardrails();
        g.max_agent_steps = steps.clamp(8, 60);
        self.store.save_guardrails(&g)
    }

    /// v2.2 AGY Output: Finds the most recent user message text for 1-click Regenerate (`↻ 重答`).
    pub fn last_user_prompt(&self) -> Option<String> {
        self.store
            .list_messages(COORDINATOR_SESSION_ID, false, 40)
            .into_iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content)
    }
}
