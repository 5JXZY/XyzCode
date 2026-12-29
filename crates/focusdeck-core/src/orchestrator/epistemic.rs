//! XyzCode v3.1 Epistemic Memory Orchestrator Facade:
//! Bridges the SQLite 4+1-Layer Engine, Living Pages, Git Archeology, Causal Oracle 4.0,
//! Procedural Skill Memory, Pet Caretaker Hooks, and External Coding-Agent MCP Snippets.

use super::FocusOrchestrator;
use crate::companion::{CompanionAction, GeneAxis};
use crate::epistemic_memory::{
    extract_entities_zero_token, screen_memory_defense, BankDirective, MemoryBankMeta,
    MemoryDefensePolicy, MemoryDefenseResult, MemoryEntity, MemoryFactType, MemoryObservation,
    MemoryUnit, SearchTrace, TriageVerdict,
};
use crate::living_pages::{
    build_roundtable_dual_disposition_prompt, compute_causal_oracle_advice, default_mirror_dir,
    epistemic_profile_for_profession, excavate_git_implicit_decisions, render_living_page_markdown,
    sync_living_pages_mirror, CausalOracleAdvice, DryRunPreview, LivingPage, MirrorSyncReport,
    XyzBrainBundle,
};
use crate::types::ToolCallRecord;
use anyhow::Result;
use chrono::Utc;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::Ordering;
use uuid::Uuid;

impl FocusOrchestrator {
    /// Stable per-workspace + per-profession Bank ID (strict isolation across repos & professions,
    /// including distinct repos sharing the same leaf folder name!).
    pub fn active_memory_bank_id(&self) -> String {
        let ws = self.workspace_dir();
        let slug: String = ws
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("workspace")
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '_' })
            .collect();
        let canon = std::fs::canonicalize(&ws).unwrap_or(ws);
        let norm_full = canon.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        let path_hash = &crate::secrets_vault::sha256_hex(norm_full.as_bytes())[..8];
        let prof = self.profession_id();
        format!(
            "repo:{}-{}:{}",
            if slug.is_empty() { "ws" } else { &slug },
            path_hash,
            prof
        )
    }

    pub fn ensure_active_memory_bank(&self) -> MemoryBankMeta {
        let bank_id = self.active_memory_bank_id();
        let prof = self.resolved_profession();
        let ws_name = self
            .workspace_dir()
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Workspace")
            .to_string();
        let label = format!("{} · {}", ws_name, prof.name);
        self.store
            .ensure_memory_bank(&bank_id, &label, &prof.id, prof.domain, false)
            .unwrap_or_else(|_| MemoryBankMeta {
                bank_id,
                name: label,
                profession_id: prof.id,
                read_only: false,
                generation_id: "gen_fallback".into(),
                disposition: Default::default(),
                entity_labels: vec![],
                mcp_instructions: String::new(),
                updated_at: Utc::now().to_rfc3339(),
            })
    }

    pub fn epistemic_retain(
        &self,
        bank_id: Option<&str>,
        fact_type: MemoryFactType,
        content: &str,
        context: &str,
        tags: Vec<String>,
        source_session_id: Option<String>,
        source_turn: Option<u32>,
        causal_parent_id: Option<&str>,
    ) -> Result<(Option<MemoryUnit>, MemoryDefenseResult, TriageVerdict)> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        let policy = MemoryDefensePolicy::default();
        let res = self.store.retain_memory_unit(
            &bid,
            fact_type,
            content,
            context,
            tags,
            None,
            None,
            None,
            source_session_id,
            source_turn,
            causal_parent_id,
            &policy,
            None,
        )?;
        if res.0.is_some() {
            let _ = self.store.refresh_living_pages(&bid, "retain 增量沉淀");
        }
        Ok(res)
    }

    pub fn epistemic_recall(
        &self,
        bank_id: Option<&str>,
        query: &str,
        required_tag: Option<&str>,
        limit: usize,
        dedup_mode: bool,
    ) -> (Vec<MemoryUnit>, SearchTrace) {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        let (units, trace) = self
            .store
            .recall_epistemic_4way(&bid, query, required_tag, limit, dedup_mode);
        if trace.dead_end_intercepts > 0 {
            self.total_dead_end_intercepts
                .fetch_add(trace.dead_end_intercepts as u64, Ordering::Relaxed);
            self.record_companion_merit(
                CompanionAction::Guarding,
                15,
                GeneAxis::Guard,
                Some(&format!(
                    "提前拦截历史雷区 ×{}！省下 ~1 轮返工~",
                    trace.dead_end_intercepts
                )),
            );
        }
        if let Ok(mut slot) = self.last_recall_trace.lock() {
            *slot = Some(trace.clone());
        }
        (units, trace)
    }

    pub fn last_recall_trace(&self) -> Option<SearchTrace> {
        self.last_recall_trace.lock().ok().and_then(|g| g.clone())
    }

    /// 0-Token local disposition-aware Reflect over structured observations, directives & 4-way recall.
    pub fn epistemic_reflect(&self, bank_id: Option<&str>, query: &str) -> String {
        let meta = if let Some(bid) = bank_id {
            self.store
                .get_memory_bank(bid)
                .unwrap_or_else(|| self.ensure_active_memory_bank())
        } else {
            self.ensure_active_memory_bank()
        };
        let (recalled, trace) = self.epistemic_recall(Some(&meta.bank_id), query, None, 8, false);
        let directives = self.store.list_directives(&meta.bank_id);
        let observations = self.store.list_observations(&meta.bank_id);
        let pages = self.store.list_living_pages(&meta.bank_id);

        let mut out = format!(
            "### ◈ 认识论反思（{}）\n> {}\n> 召回耗时 {:.2}ms · 命中 {} 条记忆 · 硬指令 {} 条\n\n",
            meta.name,
            meta.disposition.prompt_hint(),
            trace.elapsed_ms,
            recalled.len(),
            directives.iter().filter(|d| d.enabled).count(),
        );
        if !directives.is_empty() {
            out.push_str("**★ 生效硬指令 (Directives)**\n");
            for d in directives.iter().filter(|d| d.enabled).take(5) {
                out.push_str(&format!("- [P{}] **{}**: {}\n", d.priority, d.title, d.rule));
            }
            out.push('\n');
        }
        if !recalled.is_empty() {
            out.push_str("**✦ 4 路召回证据**\n");
            for (i, u) in recalled.iter().enumerate() {
                out.push_str(&format!(
                    "- [{}] **[{}]** {} _(id: `{}` · 佐证×{})_\n",
                    i + 1,
                    u.fact_type.zh_label(),
                    u.content,
                    u.id,
                    u.proof_count
                ));
            }
            out.push('\n');
        }
        if !observations.is_empty() {
            out.push_str("**◆ 已沉淀认知 (Observations)**\n");
            for o in observations.iter().take(5) {
                out.push_str(&format!(
                    "- {} _(佐证×{} · 置信 {:.0}%)_\n",
                    o.claim,
                    o.proof_count,
                    o.confidence * 100.0
                ));
            }
            out.push('\n');
        }
        let non_empty_pages: Vec<&LivingPage> =
            pages.iter().filter(|p| !p.content.trim().is_empty()).collect();
        if !non_empty_pages.is_empty() {
            out.push_str("**◎ 关联活体页**\n");
            for p in non_empty_pages {
                out.push_str(&format!("- `{}.md`（v{}）：{}\n", p.slug, p.version, p.title));
            }
        }
        out
    }

    pub fn epistemic_retract(&self, unit_id: &str) -> Result<usize> {
        let updated_pages = self.store.retract_memory_unit(unit_id)?;
        self.record_companion_merit(
            CompanionAction::Compacting,
            10,
            GeneAxis::Guard,
            Some(&format!(
                "已撤销过时记忆并自动洗净 {} 张活体知识页死引用！",
                updated_pages
            )),
        );
        Ok(updated_pages)
    }

    pub fn epistemic_restore(&self, unit_id: &str) -> Result<usize> {
        self.store.restore_memory_unit(unit_id)
    }

    /// Dry-Run preview before committing sensitive documents or bulk text into Epistemic Memory.
    pub fn epistemic_dry_run(&self, bank_id: Option<&str>, raw_text: &str) -> DryRunPreview {
        let meta = if let Some(bid) = bank_id {
            self.store
                .get_memory_bank(bid)
                .unwrap_or_else(|| self.ensure_active_memory_bank())
        } else {
            self.ensure_active_memory_bank()
        };
        let policy = MemoryDefensePolicy::default();
        let def = screen_memory_defense(raw_text, &policy);
        let entities = extract_entities_zero_token(&def.sanitized_content, &meta.entity_labels);
        let est_units = def
            .sanitized_content
            .lines()
            .filter(|l| l.trim().chars().count() >= 14)
            .count()
            .clamp(1, 30);
        let affected_pages = self
            .store
            .list_living_pages(&meta.bank_id)
            .into_iter()
            .map(|p| format!("{}.md ({})", p.slug, p.title))
            .collect();
        DryRunPreview {
            bank_id: meta.bank_id,
            incoming_chars: raw_text.chars().count(),
            defense_hits: def.hit_count,
            defense_matched_types: def.matched_types,
            extracted_entities: entities,
            estimated_new_units: est_units,
            affected_pages,
            sample_sanitized_preview: def.sanitized_content.chars().take(360).collect(),
        }
    }

    /// 0-Token Git History Implicit-Decision Archeology: mines conventions & pitfalls on repo open!
    pub fn epistemic_run_git_archeology(&self, bank_id: Option<&str>) -> usize {
        let meta = if let Some(bid) = bank_id {
            self.store
                .get_memory_bank(bid)
                .unwrap_or_else(|| self.ensure_active_memory_bank())
        } else {
            self.ensure_active_memory_bank()
        };
        if meta.read_only {
            return 0;
        }
        let cwd = self.workspace_dir();
        let items = excavate_git_implicit_decisions(&cwd, 100);
        let existing_contents: std::collections::HashSet<String> = self
            .store
            .list_memory_units(&meta.bank_id, 200)
            .into_iter()
            .map(|u| u.content)
            .collect();
        let policy = MemoryDefensePolicy::default();
        let mut added = 0usize;
        for it in items {
            let line = format!("[git {}] {}", it.commit_hash, it.subject);
            if existing_contents.contains(&line) {
                continue;
            }
            if let Ok((Some(_), _, _)) = self.store.retain_memory_unit(
                &meta.bank_id,
                it.fact_type,
                &line,
                "git_archeology",
                vec!["scope:main".into(), "source:git".into()],
                Some(it.committed_at.clone()),
                None,
                Some(it.committed_at),
                None,
                None,
                None,
                &policy,
                Some(&meta.generation_id),
            ) {
                added += 1;
            }
        }
        if added > 0 {
            let _ = self.store.refresh_living_pages(&meta.bank_id, "Git 历史考古冷启动");
            self.record_companion_merit(
                CompanionAction::Exploring,
                18,
                GeneAxis::Explore,
                Some(&format!("从 Git 历史挖出 {} 条隐性约定与踩坑记录！", added)),
            );
        }
        added
    }

    /// One-way atomic mirror of Living Pages to `<workspace>/.xyzcode/memory-pages/<bank>/`.
    pub fn epistemic_sync_mirror(
        &self,
        bank_id: Option<&str>,
        target_dir: Option<&Path>,
        read_only: bool,
    ) -> Result<MirrorSyncReport> {
        let meta = if let Some(bid) = bank_id {
            self.store
                .get_memory_bank(bid)
                .unwrap_or_else(|| self.ensure_active_memory_bank())
        } else {
            self.ensure_active_memory_bank()
        };
        let pages = self.store.list_living_pages(&meta.bank_id);
        let mut history_map = BTreeMap::new();
        for p in &pages {
            history_map.insert(p.id.clone(), self.store.list_living_page_history(&p.id));
        }
        let dir = target_dir
            .map(Path::to_path_buf)
            .unwrap_or_else(|| default_mirror_dir(&self.workspace_dir(), &meta.bank_id));
        sync_living_pages_mirror(&dir, &meta.name, &pages, &history_map, read_only)
    }

    /// Causal Oracle 4.0: enriches draft prompt prediction with real historical Dead-Ends & Episodes.
    pub fn epistemic_causal_oracle_for_draft(&self, prompt: &str) -> CausalOracleAdvice {
        if prompt.trim().chars().count() < 4 {
            return CausalOracleAdvice::default();
        }
        let bank_id = self.active_memory_bank_id();
        if self.store.get_memory_bank(&bank_id).is_none() {
            return CausalOracleAdvice::default();
        }
        let (recalled, _) = self.store.recall_epistemic_4way(&bank_id, prompt, None, 6, false);
        compute_causal_oracle_advice(&recalled)
    }

    /// Builds the 0-LLM Epistemic Prompt Block injected on every turn (Directives + Living Pages +
    /// 4-Way Recall + Disposition + optional Red-Blue Dual-Disposition Roundtable grounding).
    pub fn epistemic_prompt_bundle(&self, user_query: &str) -> (String, SearchTrace) {
        let meta = self.ensure_active_memory_bank();
        let (recalled, trace) = self.epistemic_recall(Some(&meta.bank_id), user_query, None, 6, false);
        let directives = self.store.list_directives(&meta.bank_id);
        let pages = self.store.list_living_pages(&meta.bank_id);

        let mut blocks = Vec::new();
        blocks.push(format!(
            "【XyzCode 活体认识论记忆脑（{} · {}）】\n{}",
            meta.name,
            if meta.read_only { "只读标准库" } else { "活体读写库" },
            meta.disposition.prompt_hint()
        ));

        let active_dirs: Vec<&BankDirective> = directives.iter().filter(|d| d.enabled).collect();
        if !active_dirs.is_empty() {
            let mut s = String::from("▸ 硬指令 Directives（最高优先级，严禁违背）：\n");
            for d in active_dirs.iter().take(6) {
                s.push_str(&format!("  - [P{}] {}: {}\n", d.priority, d.title, d.rule));
            }
            blocks.push(s.trim_end().to_string());
        }

        // 0-LLM DB-direct read of populated Living Pages (compact excerpt)
        let mut page_lines = Vec::new();
        for p in pages.iter().filter(|p| !p.content.trim().is_empty()).take(3) {
            let preview: String = p.content.chars().take(420).collect();
            page_lines.push(format!("### 📖 {} (`{}.md` v{})\n{}", p.title, p.slug, p.version, preview));
        }
        if !page_lines.is_empty() {
            blocks.push(format!("▸ 常驻活体知识页（0-LLM 直读）：\n{}", page_lines.join("\n\n")));
        }

        if !recalled.is_empty() {
            let mut s = format!("▸ 4 路混合召回（{:.1}ms）：\n", trace.elapsed_ms);
            for u in &recalled {
                let preview: String = u.content.chars().take(200).collect();
                s.push_str(&format!(
                    "  - [{} · {}] {}\n",
                    u.fact_type.zh_label(),
                    u.id,
                    preview
                ));
            }
            blocks.push(s.trim_end().to_string());
        }

        // Dual-Disposition Red-Blue Adversarial Roundtable grounding when triggered
        if user_query.contains("红蓝对抗") || user_query.contains("圆桌") {
            let prof = self.resolved_profession();
            let profile = epistemic_profile_for_profession(&prof.id, prof.domain);
            let obs = self.store.list_observations(&meta.bank_id);
            blocks.push(build_roundtable_dual_disposition_prompt(&prof.name, &profile, &obs));
        }

        (blocks.join("\n\n"), trace)
    }

    /// 5th-Layer Procedural Skill Memory: captures machine/shell/browser/desktop recovery muscle memory!
    pub fn record_procedural_skill_from_tools(&self, tool_calls: &[ToolCallRecord], turn: u32) {
        if tool_calls.len() < 2 {
            return;
        }
        let bank = self.ensure_active_memory_bank();
        if bank.read_only {
            return;
        }
        // Pattern: tool failed earlier and a subsequent call of the same tool succeeded -> muscle memory!
        let mut prev_fail: Option<&ToolCallRecord> = None;
        for tc in tool_calls {
            if tc.status == "error" || tc.status == "blocked" {
                prev_fail = Some(tc);
            } else if matches!(tc.status.as_str(), "done" | "ok") {
                if let Some(fail) = prev_fail {
                    if fail.name == tc.name {
                        let fail_arg: String = fail.args_summary.chars().take(90).collect();
                        let ok_arg: String = tc.args_summary.chars().take(120).collect();
                        let lesson = format!(
                            "工具 `{}` 肌肉操作经验：参数 `{}` 曾失败，改为 `{}` 成功通过。",
                            tc.name, fail_arg, ok_arg
                        );
                        let _ = self.epistemic_retain(
                            Some(&bank.bank_id),
                            MemoryFactType::Procedural,
                            &lesson,
                            "procedural_recovery",
                            vec!["scope:main".into(), format!("tool:{}", tc.name)],
                            None,
                            Some(turn),
                            None,
                        );
                        prev_fail = None;
                    }
                }
            }
        }
    }

    pub fn add_bank_directive(&self, bank_id: Option<&str>, title: &str, rule: &str, priority: u8) -> Result<BankDirective> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        let d = BankDirective {
            id: format!("dir_{}", &Uuid::new_v4().to_string()[..8]),
            bank_id: bid,
            title: title.trim().to_string(),
            rule: rule.trim().to_string(),
            priority: priority.clamp(1, 10),
            enabled: true,
            created_at: Utc::now().to_rfc3339(),
        };
        self.store.upsert_directive(&d)?;
        Ok(d)
    }

    pub fn export_active_xyzbrain(&self, bank_id: Option<&str>) -> Result<XyzBrainBundle> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        self.store.export_xyzbrain(&bid)
    }

    pub fn import_xyzbrain_json(&self, json_str: &str, target_bank_id: Option<&str>) -> Result<MemoryBankMeta> {
        let bundle: XyzBrainBundle = serde_json::from_str(json_str)?;
        self.store.import_xyzbrain(&bundle, target_bank_id)
    }

    pub fn read_living_page_markdown(&self, bank_id: Option<&str>, slug: &str) -> Option<String> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        self.store
            .list_living_pages(&bid)
            .into_iter()
            .find(|p| p.slug == slug || p.id == slug)
            .map(|p| render_living_page_markdown(&p, true))
    }

    pub fn list_active_entities(&self, bank_id: Option<&str>) -> Vec<MemoryEntity> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        self.store.list_entities(&bid)
    }

    pub fn list_active_observations(&self, bank_id: Option<&str>) -> Vec<MemoryObservation> {
        let bid = bank_id
            .map(str::to_string)
            .unwrap_or_else(|| self.ensure_active_memory_bank().bank_id);
        self.store.list_observations(&bid)
    }

    /// Generates zero-Docker MCP connection config snippets for external coding agents!
    pub fn generate_mcp_connect_snippet(&self, target_agent: &str, port: u16) -> String {
        let bank_id = self.ensure_active_memory_bank().bank_id;
        let url = format!("http://127.0.0.1:{}/mcp/{}", port, bank_id);
        match target_agent.to_ascii_lowercase().as_str() {
            "claude-code" | "claude" => format!(
                "# Claude Code 一键接入 XyzCode 纯 Rust 本地记忆脑（0 Docker）\n\
                 # 先执行 `xyzcode gateway token create mcp-client read,chat` 生成 <TOKEN>\n\
                 claude mcp add --transport http --header \"Authorization: Bearer <TOKEN>\" xyzcode-memory \"{}\"",
                url
            ),
            "codex" => format!(
                "# ~/.codex/config.toml 追加（先执行 `xyzcode gateway token create codex read,chat` 获取 <TOKEN>）：\n\
                 [mcp_servers.xyzcode_memory]\n\
                 url = \"{}\"\n\
                 http_headers = {{ Authorization = \"Bearer <TOKEN>\" }}",
                url
            ),
            "cursor" => format!(
                "// ~/.cursor/mcp.json 加入（先执行 `xyzcode gateway token create cursor read,chat` 获取 <TOKEN>）：\n\
                 {{\n  \"mcpServers\": {{\n    \"xyzcode-memory\": {{\n      \"url\": \"{}\",\n      \"headers\": {{ \"Authorization\": \"Bearer <TOKEN>\" }}\n    }}\n  }}\n}}",
                url
            ),
            _ => format!(
                "# 通用 Streamable HTTP MCP 接入配置（兼容标准 Streamable HTTP MCP 客户端）\n\
                 Endpoint: {}\n\
                 Header  : Authorization: Bearer <TOKEN>  (通过 `xyzcode gateway token create client read,chat` 生成)\n\
                 Bank ID : {}\n\
                 启动命令: xyzcode gateway start --port {}",
                url, bank_id, port
            ),
        }
    }
}
