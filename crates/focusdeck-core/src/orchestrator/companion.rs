//! Digital Egg Companion, 240-Species Dex, Pasture, Retention & Focus Timer orchestration.

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, CompanionState, EggArchetype, GeneAxis};
use crate::pet_dex::{resolve_species, PetFamily, PetSpecies};
use crate::pet_ecosystem::{
    answer_pet_riddle, breed_chroma_egg, check_or_invite_visitor, daily_pet_riddle,
    evaluate_pet_achievements, feed_pet_from_git_commit, mark_daily_delight, place_snack_in_bowl,
    rubber_duck_analyze, toggle_pasture_member, unlock_pet_skill, CommitFeastReport,
    DailyTaskKind, PetRiddle, PetSkill, RubberDuckReply, SnackItem,
};
use crate::pet_retention::{
    advance_adventure, apply_jogress_code, encode_jogress_code, evaluate_secret_recipes,
    export_profile_svg, open_mystery_chest, render_profile_markdown, HabitatDecor, PetAccessory,
};
use anyhow::Result;
use chrono::Timelike;
use std::path::{Path, PathBuf};

impl FocusOrchestrator {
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
            EggArchetype::ZenCat => PetFamily::Frost,
            EggArchetype::StarFox => PetFamily::Astral,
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
        st.boost_mood(12);
        let _ = evaluate_pet_achievements(&mut st);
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
        let line = if !st.catchphrase.trim().is_empty() && st.interactions % 2 == 1 {
            format!("「{}」", st.catchphrase.trim())
        } else {
            st.pet_greeting()
        };
        if st.adopted {
            st.boost_mood(6);
            let xp_gain = if st.flow_resonance_active() { 3 } else { 2 };
            let (evolved, evo_line) = st.award_merit(CompanionAction::Idle, xp_gain, GeneAxis::Explore, None);
            let _ = evaluate_pet_achievements(&mut st);
            let _ = self.save_companion_state(&st);
            let out = if evolved { evo_line } else { line };
            if let Ok(mut rt) = self.companion_rt.lock() {
                rt.heart_pop_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
                rt.trigger_action(
                    if evolved { CompanionAction::Celebrating } else { CompanionAction::Idle },
                    Some(out.clone()),
                    xp_gain,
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
        let _ = evaluate_pet_achievements(&mut st);
        let _ = self.save_companion_state(&st);
        // Real work automatically charges Metaverse Resonance Energy!
        let mut meta = self.metaverse_state();
        meta.charge_resonance(((delta_xp / 2).max(4).min(18)) as u32);
        let _ = self.save_metaverse_state(&meta);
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
        let _ = evaluate_pet_achievements(&mut st);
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
        st.boost_mood(10);
        let _ = evaluate_pet_achievements(&mut st);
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
            let _ = evaluate_secret_recipes(&mut st, chrono::Local::now().hour());
            let _ = evaluate_pet_achievements(&mut st);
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

    // ---- v2.3 Pet Companion 2.0: Custom Catchphrase, Achievements & Geek Riddle Mini-Game ----

    pub fn set_companion_catchphrase(&self, phrase: &str) -> Result<String, String> {
        let mut st = self.companion_state();
        let clean: String = phrase.trim().chars().take(48).collect();
        st.catchphrase = clean.clone();
        if !clean.is_empty() {
            st.push_diary(format!("学会了你的专属口头禅：「{}」", clean));
        }
        self.save_companion_state(&st).map_err(|e| e.to_string())?;
        Ok(if clean.is_empty() {
            "已清空专属口头禅，恢复默认陪伴语录".into()
        } else {
            format!("已设置宠物专属口头禅：「{}」", clean)
        })
    }

    pub fn refresh_companion_achievements(&self) -> Vec<&'static str> {
        let mut st = self.companion_state();
        let newly = evaluate_pet_achievements(&mut st);
        if !newly.is_empty() {
            let _ = self.save_companion_state(&st);
        }
        newly
    }

    pub fn current_companion_riddle(&self) -> PetRiddle {
        let st = self.companion_state();
        daily_pet_riddle(st.quiz_solved as usize)
    }

    pub fn answer_companion_riddle(&self, riddle_id: usize, choice_idx: usize) -> (bool, String) {
        let mut st = self.companion_state();
        let (ok, msg) = answer_pet_riddle(&mut st, riddle_id, choice_idx);
        let _ = self.save_companion_state(&st);
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                if ok { CompanionAction::Celebrating } else { CompanionAction::Comforting },
                Some(msg.clone()),
                if ok { 25 } else { 5 },
                ok,
                6,
            );
        }
        (ok, msg)
    }

    // ========================================================================
    // Digital Egg Metaverse ("EggVerse") Engine Facade
    // ========================================================================

    pub fn metaverse_state(&self) -> crate::pet_metaverse::MetaverseState {
        self.store
            .get_meta("xyz_pet_metaverse_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_metaverse_state(&self, state: &crate::pet_metaverse::MetaverseState) -> Result<()> {
        self.store
            .set_meta("xyz_pet_metaverse_json", &serde_json::to_string(state)?)
    }

    pub fn metaverse_move_avatar(&self, nx: f32, ny: f32) -> Result<()> {
        let mut ms = self.metaverse_state();
        ms.avatar_x = nx.clamp(0.08, 0.92);
        ms.avatar_y = ny.clamp(0.16, 0.88);
        self.save_metaverse_state(&ms)
    }

    pub fn metaverse_travel(&self, biome: crate::pet_metaverse::MetaverseBiome) -> Result<String, String> {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let msg = ms.travel_or_unlock_biome(biome, &mut st)?;
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        Ok(msg)
    }

    pub fn metaverse_build_landmark(&self, kind: crate::pet_metaverse::LandmarkKind) -> Result<String, String> {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let msg = ms.craft_and_place_landmark(kind, &mut st)?;
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        let _ = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::CraftOrVerify);
        Ok(msg)
    }

    pub fn metaverse_wave_peer(&self, peer_id: &str) -> Result<String, String> {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let msg = ms.wave_at_peer(peer_id, &mut st)?;
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        let _ = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::BondOrSocial);
        Ok(msg)
    }

    pub fn metaverse_harvest_daily(&self) -> Result<String, String> {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let msg = ms.harvest_daily_homestead(&mut st)?;
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        let _ = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::BondOrSocial);
        Ok(msg)
    }

    pub fn metaverse_strike_boss(&self, use_ult: bool) -> crate::pet_metaverse::RaidStrikeResult {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let res = ms.strike_world_boss(use_ult, &mut st);
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        let _ = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::CraftOrVerify);
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                if res.boss_defeated || res.is_resonance_crit {
                    CompanionAction::Celebrating
                } else {
                    CompanionAction::Exploring
                },
                Some(res.summary.clone()),
                if res.boss_defeated { 25 } else { 6 },
                res.boss_defeated,
                8,
            );
        }
        res
    }

    pub fn metaverse_export_passport(&self) -> String {
        let st = self.companion_state();
        let ms = self.metaverse_state();
        let prof = self.resolved_profession();
        let pass = crate::pet_metaverse::MetaversePassport {
            v: 1,
            nickname: st.nickname.clone(),
            role_title: prof.name.clone(),
            family: st.family,
            species_id: st.species_id.max(1),
            stage: st.stage(),
            motto: if st.catchphrase.trim().is_empty() {
                "在 XyzCode 元宇宙一起优雅造物！".into()
            } else {
                st.catchphrase.clone()
            },
            biome: ms.current_biome,
            prosperity: ms.prosperity_score(),
            bosses_cleared: ms.boss.defeated_count,
            relics_count: ms.relics.len(),
        };
        crate::pet_metaverse::encode_metaverse_passport(&pass)
    }

    pub fn metaverse_import_friend(&self, code: &str) -> Result<String, String> {
        let mut ms = self.metaverse_state();
        let mut st = self.companion_state();
        let msg = ms.import_friend_passport(code, &mut st)?;
        let _ = self.save_companion_state(&st);
        let _ = self.save_metaverse_state(&ms);
        Ok(msg)
    }

    // ========================================================================
    // Command-Aware Pet Stance Reactions, Guilt-Free Streaks & Daily 3 Quests
    // ========================================================================

    pub fn pet_retention_hub(&self) -> crate::pet_reactions::PetRetentionHub {
        let mut hub: crate::pet_reactions::PetRetentionHub = self
            .store
            .get_meta("xyz_pet_retention_hub_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let today = chrono::Local::now().date_naive();
        let prev_date = hub.quest_date.clone();
        let _ = hub.touch_today(today);
        if hub.quest_date != prev_date {
            let _ = self.save_pet_retention_hub(&hub);
        }
        hub
    }

    pub fn save_pet_retention_hub(&self, hub: &crate::pet_reactions::PetRetentionHub) -> Result<()> {
        self.store
            .set_meta("xyz_pet_retention_hub_json", &serde_json::to_string(hub)?)
    }

    pub fn advance_pet_daily_quest(
        &self,
        kind: crate::pet_reactions::DailyQuestKind,
    ) -> Option<String> {
        let mut hub = self.pet_retention_hub();
        let today = chrono::Local::now().date_naive();
        let (sd, xp, chest, note) = hub.advance_quest(kind, today);
        let _ = self.save_pet_retention_hub(&hub);
        if sd > 0 || xp > 0 || chest {
            let mut st = self.companion_state();
            st.stardust = st.stardust.saturating_add(sd);
            if chest {
                st.pending_chests = st.pending_chests.saturating_add(1);
            }
            if xp > 0 {
                let _ = st.award_merit(CompanionAction::Celebrating, xp, GeneAxis::Guard, None);
            }
            let _ = evaluate_pet_achievements(&mut st);
            let _ = self.save_companion_state(&st);
        }
        note
    }

    /// Evaluates any user prompt or terminal command, triggers a live pet reaction bubble + animation,
    /// updates Mood/XP/Stardust, records it in the Stance Echo Log, and advances Daily Quests.
    pub fn pet_react_to_command(
        &self,
        raw_input: &str,
        is_terminal_or_craft: bool,
    ) -> crate::pet_reactions::PetCommandReaction {
        let mut st = self.companion_state();
        let reaction = crate::pet_reactions::evaluate_command_reaction(
            raw_input,
            st.nature,
            &st.nickname,
            &st.catchphrase,
            crate::pet_reactions::local_now_hour(),
        );
        if st.adopted {
            st.stardust = st.stardust.saturating_add(reaction.stardust_bonus);
            st.mood = ((st.mood as i32) + reaction.mood_delta).clamp(40, 100) as u8;
            let (evolved, evo_line) = if reaction.xp_bonus > 0 {
                st.award_merit(reaction.action, reaction.xp_bonus, GeneAxis::Coding, None)
            } else {
                (false, String::new())
            };
            let _ = evaluate_pet_achievements(&mut st);
            let _ = self.save_companion_state(&st);
            if let Ok(mut rt) = self.companion_rt.lock() {
                let bubble = if evolved {
                    evo_line
                } else {
                    format!("【{}】{}", reaction.stance_badge, reaction.speech)
                };
                rt.trigger_action(
                    if evolved { CompanionAction::Celebrating } else { reaction.action },
                    Some(bubble),
                    reaction.xp_bonus,
                    evolved,
                    12,
                );
                if reaction.heart_pop {
                    rt.heart_pop_until =
                        Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
            }
        }
        let mut hub = self.pet_retention_hub();
        let today = chrono::Local::now().date_naive();
        let _ = hub.touch_today(today);
        hub.record_reaction(reaction.clone());
        let q_kind = if is_terminal_or_craft {
            crate::pet_reactions::DailyQuestKind::CraftOrVerify
        } else {
            crate::pet_reactions::DailyQuestKind::ChatOrDebug
        };
        let (q_sd, q_xp, q_chest, _) = hub.advance_quest(q_kind, today);
        let _ = self.save_pet_retention_hub(&hub);
        if q_sd > 0 || q_xp > 0 || q_chest {
            let mut st2 = self.companion_state();
            st2.stardust = st2.stardust.saturating_add(q_sd);
            if q_chest {
                st2.pending_chests = st2.pending_chests.saturating_add(1);
            }
            if q_xp > 0 {
                let _ = st2.award_merit(CompanionAction::Celebrating, q_xp, GeneAxis::Guard, None);
            }
            let _ = evaluate_pet_achievements(&mut st2);
            let _ = self.save_companion_state(&st2);
        }
        reaction
    }

    /// User taps "回应它" on the pet's command stance bubble -> instant bond, mood & quest progress!
    pub fn reply_to_pet_stance(&self) -> String {
        let mut st = self.companion_state();
        st.boost_mood(4);
        let (evolved, evo_line) = st.award_merit(CompanionAction::Celebrating, 5, GeneAxis::Explore, None);
        let _ = evaluate_pet_achievements(&mut st);
        let nick = st.nickname.clone();
        let _ = self.save_companion_state(&st);
        let quest_note = self.advance_pet_daily_quest(crate::pet_reactions::DailyQuestKind::BondOrSocial);
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(if evolved { evo_line } else { "嘿嘿，主人回应我啦！状态直接拉满~".into() }),
                5,
                evolved,
                8,
            );
            rt.heart_pop_until =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
        }
        if let Some(qn) = quest_note {
            format!("已回应「{}」（+5 XP · 心情 {}%）· {}", nick, st.mood, qn)
        } else {
            format!("已回应「{}」（+5 XP · 心情 {}%），默契又加深啦！", nick, st.mood)
        }
    }

    // ========================================================================
    // Pet SQLite Memory Soul · Anti-Amnesia Relay · 3-Tier Autonomous Delegation
    // ========================================================================

    pub fn pet_delegation_mode(&self) -> crate::pet_brain::PetDelegationMode {
        self.store
            .get_meta(crate::pet_brain::META_PET_DELEGATION_MODE)
            .map(|s| crate::pet_brain::PetDelegationMode::from_id(&s))
            .unwrap_or_default()
    }

    pub fn set_pet_delegation_mode(
        &self,
        mode: crate::pet_brain::PetDelegationMode,
    ) -> anyhow::Result<()> {
        self.store
            .set_meta(crate::pet_brain::META_PET_DELEGATION_MODE, mode.id())?;
        if let Ok(mut rt) = self.companion_rt.lock() {
            rt.trigger_action(
                CompanionAction::Celebrating,
                Some(format!("已切换委托模式：{} — {}", mode.short_label(), mode.desc())),
                0,
                false,
                7,
            );
        }
        Ok(())
    }

    pub fn pet_taste_rules(&self) -> Vec<crate::pet_brain::PetTasteRule> {
        self.store
            .get_meta(crate::pet_brain::META_PET_TASTE_RULES)
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn add_pet_taste_rule(
        &self,
        note: &str,
        source: &str,
    ) -> anyhow::Result<Option<crate::pet_brain::PetTasteRule>> {
        let Some(new_rule) = crate::pet_brain::distill_taste_rule_from_note(note, source) else {
            return Ok(None);
        };
        let mut rules = self.pet_taste_rules();
        if rules.iter().any(|r| r.rule.eq_ignore_ascii_case(&new_rule.rule)) {
            return Ok(None);
        }
        rules.insert(0, new_rule.clone());
        rules.truncate(24);
        let json = serde_json::to_string(&rules)?;
        self.store
            .set_meta(crate::pet_brain::META_PET_TASTE_RULES, &json)?;
        // Also persist into Epistemic Brain Constraint layer so LLM reasoning obeys it too
        let bank_id = self.active_memory_bank_id();
        let _ = self.epistemic_retain(
            Some(&bank_id),
            crate::epistemic_memory::MemoryFactType::Constraint,
            &format!("[宠物已记住主人红线] {}", new_rule.rule),
            source,
            vec!["scope:pet_taste".into()],
            None,
            None,
            None,
        );
        self.append_pet_decision_log(crate::pet_brain::PetDecisionRecord {
            id: format!("pdec_{}", &uuid::Uuid::new_v4().to_string()[..8]),
            outbox_id: String::new(),
            title: "记住主人拍板口味".into(),
            action: "learned_taste".into(),
            reason: new_rule.rule.clone(),
            mode: self.pet_delegation_mode(),
            created_at: chrono::Utc::now().to_rfc3339(),
        });
        Ok(Some(new_rule))
    }

    pub fn remove_pet_taste_rule(&self, id: &str) -> anyhow::Result<()> {
        let mut rules = self.pet_taste_rules();
        rules.retain(|r| r.id != id);
        let json = serde_json::to_string(&rules)?;
        self.store
            .set_meta(crate::pet_brain::META_PET_TASTE_RULES, &json)
    }

    pub fn pet_decision_log(&self) -> Vec<crate::pet_brain::PetDecisionRecord> {
        self.store
            .get_meta(crate::pet_brain::META_PET_DECISION_LOG)
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn append_pet_decision_log(&self, rec: crate::pet_brain::PetDecisionRecord) {
        let mut log = self.pet_decision_log();
        log.insert(0, rec);
        log.truncate(40);
        if let Ok(json) = serde_json::to_string(&log) {
            let _ = self
                .store
                .set_meta(crate::pet_brain::META_PET_DECISION_LOG, &json);
        }
    }

    /// <5ms zero-token SQLite Relay Brief for fresh sessions / `/new-part`.
    pub fn pet_session_relay_brief(&self) -> crate::pet_brain::PetSessionRelayBrief {
        let all_msgs = self
            .store
            .list_messages(crate::types::COORDINATOR_SESSION_ID, false, 180);
        let tasks = self.store.list_tasks();
        let unread_l2 = self.store.list_outbox(true);
        let tastes = self.pet_taste_rules();
        crate::pet_brain::build_session_relay_brief(&all_msgs, &tasks, &unread_l2, &tastes)
    }

    pub fn pet_advise_l2(
        &self,
        item: &crate::types::OutboxItem,
        task: Option<&crate::types::Task>,
        drift: Option<&crate::types::WorkspaceDriftReport>,
    ) -> crate::pet_brain::PetAutoDecisionVerdict {
        let mode = self.pet_delegation_mode();
        let tastes = self.pet_taste_rules();
        crate::pet_brain::evaluate_l2_for_pet_delegation(mode, item, task, drift, &tastes)
    }

    /// Evaluates a single unread L2 outbox card and, under Lv.2 / Lv.3 when all safety gates pass,
    /// automatically approves & merges it with a full audit log entry + 15s Undo Merge safety net.
    pub fn pet_evaluate_and_act_l2(self: &std::sync::Arc<Self>, outbox_id: &str) -> Option<String> {
        let mode = self.pet_delegation_mode();
        if mode == crate::pet_brain::PetDelegationMode::Advisor {
            return None;
        }
        let item = self.store.get_outbox(outbox_id)?;
        if item.status != "unread" {
            return None;
        }
        let task = item.task_id.as_deref().and_then(|tid| self.store.get_task(tid));
        let drift = self.check_outbox_drift(outbox_id);
        let verdict = self.pet_advise_l2(&item, task.as_ref(), drift.as_ref());
        match verdict {
            crate::pet_brain::PetAutoDecisionVerdict::Approve { reason } => {
                let note = format!("[🐾 {}] {}", mode.short_label(), reason);
                match self.act_outbox(outbox_id, "approve", &note) {
                    Ok(msg) => {
                        self.append_pet_decision_log(crate::pet_brain::PetDecisionRecord {
                            id: format!("pdec_{}", &uuid::Uuid::new_v4().to_string()[..8]),
                            outbox_id: item.id.clone(),
                            title: item.title.clone(),
                            action: "auto_approved".into(),
                            reason: reason.clone(),
                            mode,
                            created_at: chrono::Utc::now().to_rfc3339(),
                        });
                        if let Ok(mut rt) = self.companion_rt.lock() {
                            rt.trigger_action(
                                CompanionAction::Celebrating,
                                Some(format!("🐾 已按{}替主人自动拍板「{}」", mode.short_label(), item.title)),
                                15,
                                false,
                                10,
                            );
                        }
                        Some(format!("🐾 宠物已自动代批：{}", msg))
                    }
                    Err(e) => {
                        self.append_pet_decision_log(crate::pet_brain::PetDecisionRecord {
                            id: format!("pdec_{}", &uuid::Uuid::new_v4().to_string()[..8]),
                            outbox_id: item.id.clone(),
                            title: item.title.clone(),
                            action: "escalated".into(),
                            reason: format!("自动合并遇阻，已交还主人：{}", e),
                            mode,
                            created_at: chrono::Utc::now().to_rfc3339(),
                        });
                        Some(format!("🐾 自动代批遇阻已交还主人：{}", e))
                    }
                }
            }
            crate::pet_brain::PetAutoDecisionVerdict::Escalate { reason } => {
                self.append_pet_decision_log(crate::pet_brain::PetDecisionRecord {
                    id: format!("pdec_{}", &uuid::Uuid::new_v4().to_string()[..8]),
                    outbox_id: item.id.clone(),
                    title: item.title.clone(),
                    action: "escalated".into(),
                    reason: reason.clone(),
                    mode,
                    created_at: chrono::Utc::now().to_rfc3339(),
                });
                None
            }
            crate::pet_brain::PetAutoDecisionVerdict::AdviseOnly { .. } => None,
        }
    }

    /// Sweeps all currently unread L2 cards immediately (e.g. when user switches into Lv.2 / Lv.3).
    pub fn pet_sweep_unread_l2(self: &std::sync::Arc<Self>) -> Vec<String> {
        let unread = self.store.list_outbox(true);
        let mut results = Vec::new();
        for it in unread {
            if let Some(msg) = self.pet_evaluate_and_act_l2(&it.id) {
                results.push(msg);
            }
        }
        results
    }
}
