//! XyzCode v3.0 Orchestrator Facade for Mind-Read Intent, Meta-Profession Synthesizer,
//! Privacy Shield (PII Vault), Universal Document Drop-In, Redline/HTML Export, Moodboard & Adversarial Roundtable.

use super::FocusOrchestrator;
use crate::mind_read::{
    check_story_continuity, export_deliverable_html, extract_document_text,
    infer_intent_from_input, scan_legal_citations, ExtractedDocument, MindReadSuggestion,
    PersonalMindGraph,
};
use crate::professions::{
    resolve_profession, synthesize_custom_profession, CustomProfessionPack, ResolvedProfession,
};
use crate::tools::ImageAttachment;
use crate::types::{ComputeProfile, ComputeSpec};
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;

impl FocusOrchestrator {
    // ---- Custom Meta-Professions & Active Resolved Profession ----

    pub fn list_custom_professions(&self) -> Vec<CustomProfessionPack> {
        self.store
            .get_meta("custom_professions")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_custom_professions(&self, list: &[CustomProfessionPack]) -> Result<()> {
        self.store
            .set_meta("custom_professions", &serde_json::to_string(list)?)
    }

    pub fn create_custom_profession(&self, description: &str) -> Result<CustomProfessionPack> {
        let pack = synthesize_custom_profession(description);
        let mut all = self.list_custom_professions();
        all.insert(0, pack.clone());
        all.truncate(24);
        self.save_custom_professions(&all)?;
        self.switch_profession_with_mind_graph(&pack.id)?;
        Ok(pack)
    }

    pub fn delete_custom_profession(&self, id: &str) -> Result<()> {
        let mut all = self.list_custom_professions();
        all.retain(|p| p.id != id);
        self.save_custom_professions(&all)?;
        if self.profession_id() == id {
            let _ = self.set_profession_id("fullstack");
        }
        Ok(())
    }

    pub fn resolved_profession(&self) -> ResolvedProfession {
        let pid = self.profession_id();
        let customs = self.list_custom_professions();
        resolve_profession(&pid, &customs)
    }

    pub fn switch_profession_with_mind_graph(&self, prof_id: &str) -> Result<ResolvedProfession> {
        self.set_profession_id(prof_id)?;
        let _ = self.store.set_meta("active_prof_role_idx", "0");
        let mut mg = self.personal_mind_graph();
        mg.record_profession(prof_id);
        self.save_personal_mind_graph(&mg);
        Ok(self.resolved_profession())
    }

    pub fn active_prof_role_slot_idx(&self) -> usize {
        self.store
            .get_meta("active_prof_role_idx")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0)
    }

    pub fn set_active_prof_role_slot_idx(&self, idx: usize) {
        let _ = self.store.set_meta("active_prof_role_idx", &idx.to_string());
    }

    // ---- 0-Token Live Mind-Read Sniffer & Personal Mind-Graph ----

    pub fn infer_live_intent(&self, text: &str, dropped_files: &[String]) -> MindReadSuggestion {
        let pid = self.profession_id();
        let customs = self.list_custom_professions();
        infer_intent_from_input(text, dropped_files, &pid, &customs)
    }

    pub fn personal_mind_graph(&self) -> PersonalMindGraph {
        self.store
            .get_meta("personal_mind_graph")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_personal_mind_graph(&self, mg: &PersonalMindGraph) {
        if let Ok(raw) = serde_json::to_string(mg) {
            let _ = self.store.set_meta("personal_mind_graph", &raw);
        }
    }

    pub fn record_mind_graph_next_move(&self, label: &str) {
        let mut mg = self.personal_mind_graph();
        mg.record_next_move(label);
        self.save_personal_mind_graph(&mg);
    }

    // ---- Local 0-Token Privacy Shield (PII Vault) ----

    pub fn pii_shield_enabled(&self) -> bool {
        self.pii_shield.lock().map(|s| s.enabled).unwrap_or(false)
    }

    pub fn set_pii_shield_enabled(&self, on: bool) {
        if let Ok(mut s) = self.pii_shield.lock() {
            s.enabled = on;
        }
    }

    pub fn set_pii_custom_terms(&self, raw_csv: &str) {
        let terms: Vec<String> = raw_csv
            .split(|c: char| matches!(c, ',' | '，' | ';' | '；' | '\n'))
            .map(|s| s.trim().to_string())
            .filter(|s| s.chars().count() >= 2)
            .collect();
        if let Ok(mut s) = self.pii_shield.lock() {
            s.custom_terms = terms;
        }
    }

    pub fn pii_mapped_count(&self) -> usize {
        self.pii_shield
            .lock()
            .map(|s| s.placeholder_to_real.len())
            .unwrap_or(0)
    }

    pub fn redact_with_pii_shield(&self, text: &str) -> (String, usize) {
        self.pii_shield
            .lock()
            .map(|mut s| s.redact(text))
            .unwrap_or_else(|_| (text.to_string(), 0))
    }

    pub fn restore_with_pii_shield(&self, text: &str) -> (String, usize) {
        self.pii_shield
            .lock()
            .map(|s| s.restore(text))
            .unwrap_or_else(|_| (text.to_string(), 0))
    }

    // ---- Universal Pure-Rust Document Extraction & HTML Deliverable Export ----

    pub fn parse_dropped_document(&self, path: &Path) -> Result<ExtractedDocument, String> {
        extract_document_text(path, 16_000)
    }

    pub fn export_artifact_as_html(&self, title: &str, markdown: &str) -> Result<String, String> {
        let prof = self.resolved_profession();
        let slug: String = title
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .take(32)
            .collect();
        let fname = if slug.is_empty() {
            format!("deliverable_{}.html", &uuid::Uuid::new_v4().to_string()[..6])
        } else {
            format!("{}.html", slug)
        };
        let out_path = self.workspace_dir().join(".focusdeck-artifacts").join(fname);
        export_deliverable_html(title, &prof.name, markdown, &out_path)
    }

    // ---- Phase 2: Moodboard Visual Wall, Grounding Guards & Red-Blue Adversarial Roundtable ----

    pub fn add_moodboard_image(&self, img: ImageAttachment) -> usize {
        if let Ok(mut list) = self.moodboard_images.lock() {
            list.push(img);
            if list.len() > 8 {
                let excess = list.len() - 8;
                list.drain(0..excess);
            }
            return list.len();
        }
        0
    }

    pub fn list_moodboard_images(&self) -> Vec<ImageAttachment> {
        self.moodboard_images
            .lock()
            .map(|l| l.clone())
            .unwrap_or_default()
    }

    pub fn remove_moodboard_image(&self, idx: usize) {
        if let Ok(mut list) = self.moodboard_images.lock() {
            if idx < list.len() {
                list.remove(idx);
            }
        }
    }

    pub fn scan_reply_legal_citations(&self, reply_text: &str) -> Vec<String> {
        scan_legal_citations(reply_text)
    }

    pub fn check_reply_story_continuity(&self, reply_text: &str) -> Vec<String> {
        let ledger = self.store.list_ledger(true);
        check_story_continuity(reply_text, &ledger)
    }

    /// Phase 2: Launches a 2-Perspective Red-Team vs Blue-Team Adversarial Roundtable
    /// tailored to the active profession (e.g. 我方律师 vs 对方红队律师 / 艺术导演 vs 商业制片)!
    pub fn launch_adversarial_roundtable(
        self: &Arc<Self>,
        topic: &str,
    ) -> Result<(crate::types::Task, crate::types::Task)> {
        let prof = self.resolved_profession();
        let (role_a, dir_a, role_b, dir_b) = prof.adversarial_pair;
        let spec = ComputeSpec {
            profile: ComputeProfile::FsDirect,
            remote_target: None,
            ssh_jump_host: None,
            gpu_required: false,
        };
        let prompt_a = format!(
            "【专家圆桌 · 蓝方视角：{}】\n职责立场：{}\n\n请围绕以下主题给出结构化深度方案：\n{}",
            role_a,
            dir_a,
            topic.trim()
        );
        let prompt_b = format!(
            "【专家圆桌 · 红方对抗视角：{}】\n职责立场：{}\n\n请围绕以下主题进行最严苛的挑刺、风险排雷与反面压力测试，逐条给出修正对策：\n{}",
            role_b,
            dir_b,
            topic.trim()
        );
        let t_a = self.dispatch_task_with_compute(
            &format!("[蓝方·{}] {}", role_a, topic.chars().take(18).collect::<String>()),
            &prompt_a,
            "输出结构化可执行方案与核心亮点",
            vec![],
            vec![],
            true,
            None,
            spec.clone(),
            None,
        )?;
        let t_b = self.dispatch_task_with_compute(
            &format!("[红方·{}] {}", role_b, topic.chars().take(18).collect::<String>()),
            &prompt_b,
            "逐条列出高危盲区、反驳依据与避坑修正措施",
            vec![],
            vec![],
            true,
            None,
            spec,
            None,
        )?;
        Ok((t_a, t_b))
    }
}
