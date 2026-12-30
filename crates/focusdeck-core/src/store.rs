//! Pure-Rust SQLite WAL + FTS5 Persistence Store (`rusqlite` bundled).
//!
//! Single source of truth for:
//! - Permanent Continuous Main Thread + FTS5 Verbatim Recall (survives soft compaction!)
//! - BYOK Providers, Tasks, L2 Outbox, 70/30 Ledger (with Decay hit tracking), Dead-End Tombstones
//! - Hidden Git Checkpoints, 5-Minute Execution Traces, L5 Self-Harness Proposals
//! - Durable `command_id` Idempotency Receipts (eliminates duplicate side effects!)

use crate::context_bank::{normalize_shortcut, BankEntry, HabitCandidate};
use crate::epistemic_memory::{
    extract_entities_zero_token, extract_multilingual_terms, interleave_fusion,
    local_semantic_similarity, parse_temporal_window, reciprocal_rank_fusion,
    screen_memory_defense, select_idf_selective_terms, triage_memory_zero_token, ArmCandidate,
    BankDirective, BoostLevel, CausalLinkDescriptor, EvidenceQuote,
    MemoryBankMeta, MemoryDefenseAction, MemoryDefensePolicy, MemoryDefenseResult, MemoryEntity,
    MemoryFactType, MemoryObservation, MemoryStatus, MemoryUnit, RetrievalArm, SearchTrace,
    TraceHitDetail, TriageVerdict, WeightComponents,
};
use crate::living_pages::{
    epistemic_profile_for_profession, reconcile_page_retractions, synthesize_living_page_content,
    LivingPage, LivingPageRevision, XyzBrainBundle, XYZBRAIN_SCHEMA_VERSION,
};
use crate::oracle::SpeculativeMove;
use crate::professions::ProfessionDomain;
use crate::types::{
    ChatMessage, CustomWorkflow, DeadEndEntry, DecoupledTelemetry, GitCheckpoint,
    GuardrailSettings, L5Proposal, LedgerEntry, NotifyChannelConfig, OutboxItem, OutboxLevel,
    ProviderConfig, Task, TaskTrace, VerbatimRecallHit,
};
use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

pub struct FocusStore {
    conn: Mutex<Connection>,
    /// Monotonic lock-free revision bumped on mutations so UI frames skip redundant SQLite queries (0% idle CPU!).
    rev: AtomicU64,
}

impl FocusStore {
    pub fn open(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS providers (
                id TEXT PRIMARY KEY,
                json TEXT NOT NULL,
                is_default INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS chat_messages (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                turn INTEGER NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                compacted INTEGER NOT NULL DEFAULT 0,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_chat_sess_turn ON chat_messages(session_id, turn ASC);

            CREATE VIRTUAL TABLE IF NOT EXISTS chat_messages_fts USING fts5(
                message_id UNINDEXED,
                session_id UNINDEXED,
                content,
                tokenize = 'unicode61'
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS outbox_items (
                id TEXT PRIMARY KEY,
                level TEXT NOT NULL,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS ledger_entries (
                id TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS dead_ends (
                id TEXT PRIMARY KEY,
                cwd TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS git_checkpoints (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                turn INTEGER NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS task_traces (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS l5_proposals (
                id TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS custom_workflows (
                id TEXT PRIMARY KEY,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS notify_channels (
                id TEXT PRIMARY KEY,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS command_receipts (
                command_id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                status TEXT NOT NULL,
                result_json TEXT,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS compute_telemetry (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                profile TEXT NOT NULL,
                attach_ms INTEGER NOT NULL DEFAULT 0,
                handoff_ms INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS context_bank (
                id TEXT PRIMARY KEY,
                shortcut TEXT NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0,
                use_count INTEGER NOT NULL DEFAULT 0,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS habit_phrases (
                phrase_key TEXT PRIMARY KEY,
                phrase TEXT NOT NULL,
                count INTEGER NOT NULL DEFAULT 1,
                dismissed INTEGER NOT NULL DEFAULT 0,
                last_seen_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS speculative_moves (
                id TEXT PRIMARY KEY,
                target_id TEXT NOT NULL,
                step_order INTEGER NOT NULL DEFAULT 1,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            -- XyzCode v3.1 Epistemic Memory Substrate (4+1 Layers, Graph, Observations, Living Pages)
            CREATE TABLE IF NOT EXISTS memory_banks (
                bank_id TEXT PRIMARY KEY,
                generation_id TEXT NOT NULL,
                read_only INTEGER NOT NULL DEFAULT 0,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS memory_units (
                id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                fact_type TEXT NOT NULL,
                content TEXT NOT NULL,
                context TEXT NOT NULL DEFAULT '',
                tags_json TEXT NOT NULL DEFAULT '[]',
                occurred_start TEXT,
                occurred_end TEXT,
                mentioned_at TEXT NOT NULL,
                source_session_id TEXT,
                source_turn INTEGER,
                confidence REAL NOT NULL DEFAULT 0.85,
                proof_count INTEGER NOT NULL DEFAULT 1,
                generation_id TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'live',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_mem_units_bank_status ON memory_units(bank_id, status, mentioned_at DESC);

            CREATE VIRTUAL TABLE IF NOT EXISTS memory_units_fts USING fts5(
                unit_id UNINDEXED,
                bank_id UNINDEXED,
                content,
                context,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS memory_observations (
                id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                claim TEXT NOT NULL,
                proof_count INTEGER NOT NULL DEFAULT 1,
                confidence REAL NOT NULL DEFAULT 0.80,
                evidence_json TEXT NOT NULL DEFAULT '[]',
                tags_json TEXT NOT NULL DEFAULT '[]',
                last_mentioned_at TEXT NOT NULL,
                retracted_at TEXT,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_mem_obs_bank ON memory_observations(bank_id, updated_at DESC);

            CREATE TABLE IF NOT EXISTS memory_entities (
                id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                canonical_name TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT 'concept',
                mention_count INTEGER NOT NULL DEFAULT 1,
                updated_at TEXT NOT NULL,
                UNIQUE(bank_id, canonical_name)
            );

            CREATE TABLE IF NOT EXISTS memory_entity_aliases (
                bank_id TEXT NOT NULL,
                alias_lower TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                PRIMARY KEY(bank_id, alias_lower)
            );

            CREATE TABLE IF NOT EXISTS memory_unit_entities (
                unit_id TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                PRIMARY KEY(unit_id, entity_id)
            );

            CREATE TABLE IF NOT EXISTS memory_edges (
                src_id TEXT NOT NULL,
                dst_id TEXT NOT NULL,
                bank_id TEXT NOT NULL,
                link_type TEXT NOT NULL,
                weight REAL NOT NULL DEFAULT 1.0,
                created_at TEXT NOT NULL,
                CHECK(src_id != dst_id),
                PRIMARY KEY(src_id, dst_id, link_type)
            );
            CREATE INDEX IF NOT EXISTS idx_mem_edges_bank ON memory_edges(bank_id, src_id);

            CREATE TABLE IF NOT EXISTS archived_causal_links (
                unit_id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                links_json TEXT NOT NULL,
                archived_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS bank_directives (
                id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 5,
                enabled INTEGER NOT NULL DEFAULT 1,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS living_pages (
                id TEXT PRIMARY KEY,
                bank_id TEXT NOT NULL,
                slug TEXT NOT NULL,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                UNIQUE(bank_id, slug)
            );

            CREATE TABLE IF NOT EXISTS living_page_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                page_id TEXT NOT NULL,
                version INTEGER NOT NULL,
                previous_content TEXT NOT NULL,
                change_note TEXT NOT NULL,
                changed_at TEXT NOT NULL
            );

            -- XyzCode v3.2 Immutable Hybrid Review Sessions (Anti-Regrouping & 4-Quadrant Rework Compare)
            CREATE TABLE IF NOT EXISTS review_sessions (
                id TEXT PRIMARY KEY,
                workspace TEXT NOT NULL,
                rule_sha TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_review_sessions_ws ON review_sessions(workspace, created_at DESC);
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
            rev: AtomicU64::new(1),
        })
    }

    /// Lock-free monotonic write revision for zero-SQLite-overhead UI frame caching.
    pub fn revision(&self) -> u64 {
        self.rev.load(Ordering::Relaxed)
    }

    pub fn bump_revision(&self) {
        self.rev.fetch_add(1, Ordering::Relaxed);
    }

    /// Unified poison-safe SQLite lock helper (zero `.unwrap()` in production!).
    fn lock_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Storage-level Read-Only Knowledge Bank write guard.
    fn ensure_bank_writable(&self, bank_id: &str) -> Result<()> {
        let conn = self.lock_conn();
        let is_ro: i64 = conn
            .query_row(
                "SELECT read_only FROM memory_banks WHERE bank_id = ?1",
                params![bank_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        if is_ro != 0 {
            anyhow::bail!("只读标准知识库 '{}' 禁止写入或修改", bank_id);
        }
        Ok(())
    }

    pub fn get_meta(&self, key: &str) -> Option<String> {
        let conn = self.lock_conn();
        conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.set_meta_quiet(key, value)?;
        self.bump_revision();
        Ok(())
    }

    /// Writes a meta value without invalidating UI frame caches (ideal for debounced composer drafts).
    pub fn set_meta_quiet(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO meta(key, value) VALUES(?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_guardrails(&self) -> GuardrailSettings {
        self.get_meta("guardrails")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_guardrails(&self, g: &GuardrailSettings) -> Result<()> {
        self.set_meta("guardrails", &serde_json::to_string(g)?)
    }

    // ---- Durable Command Idempotency (Failure #14 defense) ----

    pub fn claim_command(&self, command_id: &str, kind: &str) -> bool {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT OR IGNORE INTO command_receipts(command_id, kind, status, created_at) VALUES(?1, ?2, 'accepted', ?3)",
            params![command_id, kind, Utc::now().to_rfc3339()],
        )
        .map(|rows| rows == 1)
        .unwrap_or(false)
    }

    // ---- BYOK Providers ----

    pub fn upsert_provider(&self, p: &ProviderConfig) -> Result<()> {
        let conn = self.lock_conn();
        if p.is_default {
            conn.execute("UPDATE providers SET is_default = 0", [])?;
            // Also sync json flags on other providers
            let mut stmt = conn.prepare("SELECT id, json FROM providers WHERE id != ?1")?;
            let rows: Vec<(String, String)> = stmt
                .query_map(params![p.id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .flatten()
                .collect();
            drop(stmt);
            for (id, raw) in rows {
                if let Ok(mut other) = serde_json::from_str::<ProviderConfig>(&raw) {
                    other.is_default = false;
                    let _ = conn.execute(
                        "UPDATE providers SET json = ?1 WHERE id = ?2",
                        params![serde_json::to_string(&other)?, id],
                    );
                }
            }
        }
        conn.execute(
            "INSERT INTO providers(id, json, is_default, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json, is_default=excluded.is_default, updated_at=excluded.updated_at",
            params![p.id, serde_json::to_string(p)?, if p.is_default { 1 } else { 0 }, p.updated_at],
        )?;
        self.bump_revision();
        Ok(())
    }

    pub fn list_providers(&self) -> Vec<ProviderConfig> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM providers ORDER BY is_default DESC, updated_at DESC") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn get_default_provider(&self) -> Option<ProviderConfig> {
        self.list_providers()
            .into_iter()
            .find(|p| p.enabled && p.is_default)
            .or_else(|| self.list_providers().into_iter().find(|p| p.enabled))
    }

    pub fn delete_provider(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM providers WHERE id = ?1", params![id])?;
        self.bump_revision();
        Ok(())
    }

    // ---- Permanent Continuous Chat + SQLite FTS5 Verbatim Recall ----

    pub fn next_turn(&self, session_id: &str) -> u32 {
        let conn = self.lock_conn();
        let mx: u32 = conn
            .query_row(
                "SELECT COALESCE(MAX(turn), 0) FROM chat_messages WHERE session_id = ?1",
                params![session_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        mx + 1
    }

    pub fn append_message(&self, msg: &ChatMessage) -> Result<()> {
        let conn = self.lock_conn();
        let raw = serde_json::to_string(msg)?;
        conn.execute(
            "INSERT INTO chat_messages(id, session_id, turn, role, content, compacted, json, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET content=excluded.content, compacted=excluded.compacted, json=excluded.json",
            params![
                msg.id,
                msg.session_id,
                msg.turn,
                msg.role,
                msg.content,
                if msg.compacted { 1 } else { 0 },
                raw,
                msg.created_at
            ],
        )?;
        conn.execute("DELETE FROM chat_messages_fts WHERE message_id = ?1", params![msg.id])?;
        self.bump_revision();
        if !msg.content.trim().is_empty() {
            conn.execute(
                "INSERT INTO chat_messages_fts(message_id, session_id, content) VALUES(?1, ?2, ?3)",
                params![msg.id, msg.session_id, msg.content],
            )?;
        }
        Ok(())
    }

    pub fn list_messages(&self, session_id: &str, only_active: bool, limit: usize) -> Vec<ChatMessage> {
        let conn = self.lock_conn();
        let sql = if only_active {
            "SELECT json FROM (SELECT json, turn, created_at FROM chat_messages WHERE session_id = ?1 AND compacted = 0 ORDER BY turn DESC, created_at DESC LIMIT ?2) ORDER BY turn ASC, created_at ASC"
        } else {
            "SELECT json FROM (SELECT json, turn, created_at FROM chat_messages WHERE session_id = ?1 ORDER BY turn DESC, created_at DESC LIMIT ?2) ORDER BY turn ASC, created_at ASC"
        };
        let Ok(mut stmt) = conn.prepare(sql) else { return vec![] };
        stmt.query_map(params![session_id, limit as i64], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn count_messages(&self, session_id: &str) -> usize {
        let conn = self.lock_conn();
        conn.query_row(
            "SELECT COUNT(*) FROM chat_messages WHERE session_id = ?1",
            params![session_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        .max(0) as usize
    }

    pub fn soft_compact(&self, session_id: &str, keep_recent_turns: u32) -> usize {
        let conn = self.lock_conn();
        let max_turn: u32 = conn
            .query_row(
                "SELECT COALESCE(MAX(turn), 0) FROM chat_messages WHERE session_id = ?1",
                params![session_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let cutoff = max_turn.saturating_sub(keep_recent_turns);
        if cutoff == 0 {
            return 0;
        }
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, json FROM chat_messages WHERE session_id = ?1 AND turn <= ?2 AND compacted = 0",
        ) else {
            return 0;
        };
        let rows: Vec<(String, String)> = stmt
            .query_map(params![session_id, cutoff], |r| Ok((r.get(0)?, r.get(1)?)))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        drop(stmt);

        let mut count = 0;
        for (id, raw) in rows {
            if let Ok(mut m) = serde_json::from_str::<ChatMessage>(&raw) {
                m.compacted = true;
                if let Ok(updated) = serde_json::to_string(&m) {
                    let _ = conn.execute(
                        "UPDATE chat_messages SET compacted = 1, json = ?1 WHERE id = ?2",
                        params![updated, id],
                    );
                    count += 1;
                }
            }
        }
        if count > 0 {
            self.bump_revision();
        }
        count
    }

    /// SQLite FTS5 verbatim recall with LIKE CJK fallback & ±radius surrounding turns!
    pub fn search_recall(&self, query: &str, session_id: Option<&str>, radius: u32) -> Vec<VerbatimRecallHit> {
        let q = query.trim();
        if q.is_empty() {
            return vec![];
        }
        let conn = self.lock_conn();
        let fts_expr: String = q
            .split_whitespace()
            .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" OR ");

        let mut ids: Vec<String> = Vec::new();
        let fts_sql = if session_id.is_some() {
            "SELECT message_id FROM chat_messages_fts WHERE session_id = ?1 AND chat_messages_fts MATCH ?2 LIMIT 8"
        } else {
            "SELECT message_id FROM chat_messages_fts WHERE chat_messages_fts MATCH ?1 LIMIT 8"
        };
        if let Ok(mut stmt) = conn.prepare(fts_sql) {
            if let Some(sid) = session_id {
                if let Ok(iter) = stmt.query_map(params![sid, fts_expr], |r| r.get::<_, String>(0)) {
                    ids.extend(iter.flatten());
                }
            } else if let Ok(iter) = stmt.query_map(params![fts_expr], |r| r.get::<_, String>(0)) {
                ids.extend(iter.flatten());
            }
        }

        if ids.is_empty() {
            let escaped = q
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            let like = format!("%{}%", escaped);
            let like_sql = if session_id.is_some() {
                "SELECT id FROM chat_messages WHERE session_id = ?1 AND content LIKE ?2 ESCAPE '\\' ORDER BY created_at DESC LIMIT 8"
            } else {
                "SELECT id FROM chat_messages WHERE content LIKE ?1 ESCAPE '\\' ORDER BY created_at DESC LIMIT 8"
            };
            if let Ok(mut stmt) = conn.prepare(like_sql) {
                if let Some(sid) = session_id {
                    if let Ok(iter) = stmt.query_map(params![sid, like], |r| r.get::<_, String>(0)) {
                        ids.extend(iter.flatten());
                    }
                } else if let Ok(iter) = stmt.query_map(params![like], |r| r.get::<_, String>(0)) {
                    ids.extend(iter.flatten());
                }
            }
        }

        let mut hits = Vec::new();
        for id in ids {
            let raw: Option<String> = conn
                .query_row("SELECT json FROM chat_messages WHERE id = ?1", params![id], |r| r.get(0))
                .optional()
                .ok()
                .flatten();
            let Some(raw) = raw else { continue };
            let Ok(msg) = serde_json::from_str::<ChatMessage>(&raw) else { continue };
            let lo = msg.turn.saturating_sub(radius).max(1);
            let hi = msg.turn + radius;
            let surrounding: Vec<ChatMessage> = conn
                .prepare("SELECT json FROM chat_messages WHERE session_id = ?1 AND turn BETWEEN ?2 AND ?3 ORDER BY turn ASC")
                .ok()
                .and_then(|mut s| {
                    s.query_map(params![msg.session_id, lo, hi], |r| r.get::<_, String>(0))
                        .ok()
                        .map(|it| it.flatten().filter_map(|x| serde_json::from_str(&x).ok()).collect())
                })
                .unwrap_or_default();

            hits.push(VerbatimRecallHit {
                message_id: msg.id,
                session_id: msg.session_id,
                turn: msg.turn,
                role: msg.role,
                snippet: msg.content.chars().take(240).collect(),
                created_at: msg.created_at,
                surrounding,
            });
        }
        hits
    }

    // ---- Tasks ----

    pub fn save_task(&self, task: &Task) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO tasks(id, status, json, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json, updated_at=excluded.updated_at",
            params![task.id, task.status.as_str(), serde_json::to_string(task)?, task.updated_at],
        )?;
        self.bump_revision();
        Ok(())
    }

    pub fn get_task(&self, id: &str) -> Option<Task> {
        let conn = self.lock_conn();
        conn.query_row("SELECT json FROM tasks WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn list_tasks(&self) -> Vec<Task> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM tasks ORDER BY updated_at DESC LIMIT 120") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    // ---- Outbox L2 ----

    pub fn save_outbox(&self, item: &OutboxItem) -> Result<()> {
        let conn = self.lock_conn();
        let lvl = match item.level {
            OutboxLevel::L0 => "L0",
            OutboxLevel::L1 => "L1",
            OutboxLevel::L2 => "L2",
        };
        conn.execute(
            "INSERT INTO outbox_items(id, level, status, json, updated_at) VALUES(?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json, updated_at=excluded.updated_at",
            params![item.id, lvl, item.status, serde_json::to_string(item)?, item.updated_at],
        )?;
        self.bump_revision();
        Ok(())
    }

    pub fn get_outbox(&self, id: &str) -> Option<OutboxItem> {
        let conn = self.lock_conn();
        conn.query_row("SELECT json FROM outbox_items WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn list_outbox(&self, unread_only: bool) -> Vec<OutboxItem> {
        let conn = self.lock_conn();
        let sql = if unread_only {
            "SELECT json FROM outbox_items WHERE status = 'unread' ORDER BY updated_at DESC LIMIT 80"
        } else {
            "SELECT json FROM outbox_items ORDER BY updated_at DESC LIMIT 80"
        };
        let Ok(mut stmt) = conn.prepare(sql) else { return vec![] };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    // ---- 70/30 Ledger (with Decay hit tracking) ----

    pub fn save_ledger(&self, entry: &LedgerEntry) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO ledger_entries(id, status, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json",
            params![entry.id, entry.status, serde_json::to_string(entry)?, entry.created_at],
        )?;
        Ok(())
    }

    pub fn list_ledger(&self, active_only: bool) -> Vec<LedgerEntry> {
        let conn = self.lock_conn();
        let sql = if active_only {
            "SELECT json FROM ledger_entries WHERE status = 'active' ORDER BY created_at DESC LIMIT 100"
        } else {
            "SELECT json FROM ledger_entries ORDER BY created_at DESC LIMIT 100"
        };
        let Ok(mut stmt) = conn.prepare(sql) else { return vec![] };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn bump_ledger_hit(&self, id: &str) {
        self.bump_ledger_hits_batch(&[id.to_string()]);
    }

    /// Single-transaction batch hit counter update (eliminates O(N^2) pre-turn SQLite thrashing!).
    pub fn bump_ledger_hits_batch(&self, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        let id_set: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
        let conn = self.lock_conn();
        let rows: Vec<(String, String)> = conn
            .prepare("SELECT id, json FROM ledger_entries WHERE status = 'active'")
            .ok()
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                    .ok()
                    .map(|it| it.flatten().collect())
            })
            .unwrap_or_default();
        let now = Utc::now().to_rfc3339();
        if let Ok(tx) = conn.unchecked_transaction() {
            for (id, raw) in rows {
                if !id_set.contains(id.as_str()) {
                    continue;
                }
                if let Ok(mut e) = serde_json::from_str::<LedgerEntry>(&raw) {
                    e.hit_count += 1;
                    e.last_hit_at = Some(now.clone());
                    if let Ok(updated) = serde_json::to_string(&e) {
                        let _ = tx.execute(
                            "UPDATE ledger_entries SET json = ?1 WHERE id = ?2",
                            params![updated, id],
                        );
                    }
                }
            }
            let _ = tx.commit();
        }
    }

    // ---- Dead-End Negative Samples ----

    pub fn save_dead_end(&self, entry: &DeadEndEntry) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO dead_ends(id, cwd, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![entry.id, entry.cwd, serde_json::to_string(entry)?, entry.created_at],
        )?;
        Ok(())
    }

    pub fn list_dead_ends(&self) -> Vec<DeadEndEntry> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM dead_ends ORDER BY created_at DESC LIMIT 100") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_dead_end(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM dead_ends WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---- Hidden Git Checkpoints ----

    pub fn add_checkpoint(&self, ckpt: &GitCheckpoint) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO git_checkpoints(id, task_id, turn, json, created_at) VALUES(?1, ?2, ?3, ?4, ?5)",
            params![ckpt.id, ckpt.task_id, ckpt.turn, serde_json::to_string(ckpt)?, ckpt.created_at],
        )?;
        Ok(())
    }

    pub fn list_checkpoints(&self, task_id: Option<&str>) -> Vec<GitCheckpoint> {
        let conn = self.lock_conn();
        let sql = if task_id.is_some() {
            "SELECT json FROM git_checkpoints WHERE task_id = ?1 ORDER BY turn DESC, created_at DESC LIMIT 40"
        } else {
            "SELECT json FROM git_checkpoints ORDER BY created_at DESC LIMIT 40"
        };
        let Ok(mut stmt) = conn.prepare(sql) else { return vec![] };
        let rows: Vec<String> = if let Some(tid) = task_id {
            stmt.query_map(params![tid], |r| r.get::<_, String>(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        } else {
            stmt.query_map([], |r| r.get::<_, String>(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        };
        rows.into_iter()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn toggle_checkpoint_pin(&self, id: &str) -> Result<bool> {
        let conn = self.lock_conn();
        let Some(raw) = conn
            .query_row("SELECT json FROM git_checkpoints WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
            .optional()?
        else {
            return Ok(false);
        };
        let mut ckpt: GitCheckpoint = serde_json::from_str(&raw)?;
        ckpt.pinned = !ckpt.pinned;
        conn.execute(
            "UPDATE git_checkpoints SET json = ?1 WHERE id = ?2",
            params![serde_json::to_string(&ckpt)?, id],
        )?;
        Ok(ckpt.pinned)
    }

    pub fn delete_checkpoints_by_ids(&self, ids: &[String]) -> Result<usize> {
        let conn = self.lock_conn();
        let mut count = 0usize;
        for id in ids {
            count += conn.execute("DELETE FROM git_checkpoints WHERE id = ?1", params![id])?;
        }
        Ok(count)
    }

    /// F1: Atomically copies conversation history up to `up_to_turn` into a new forked session.
    pub fn fork_conversation_as_of(
        &self,
        source_session: &str,
        up_to_turn: u32,
        new_session_id: &str,
    ) -> Result<(usize, usize)> {
        let msgs = self.list_messages(source_session, false, 500);
        let mut copied = 0usize;
        let prefix: String = new_session_id.chars().take(10).collect();
        for mut m in msgs.into_iter().filter(|m| m.turn <= up_to_turn) {
            m.id = format!("fork_{}_{}", prefix, m.turn);
            m.session_id = new_session_id.to_string();
            let _ = self.append_message(&m);
            copied += 1;
        }
        let ledger_count = self.list_ledger(true).len();
        Ok((copied, ledger_count))
    }

    /// Seamlessly upgrades built-in welcome message (`msg_welcome_0`) to latest XyzCode copy without touching user messages.
    pub fn migrate_welcome_message(&self, new_content: &str, new_model_label: &str) {
        if let Ok(conn) = self.conn.lock() {
            let existing: Option<String> = conn
                .query_row("SELECT json FROM chat_messages WHERE id = 'msg_welcome_0'", [], |r| r.get(0))
                .optional()
                .ok()
                .flatten();
            if let Some(raw) = existing {
                if let Ok(mut msg) = serde_json::from_str::<ChatMessage>(&raw) {
                    if msg.content.contains("FocusDeck") {
                        msg.content = new_content.to_string();
                        msg.model_label = Some(new_model_label.to_string());
                        if let Ok(j) = serde_json::to_string(&msg) {
                            let _ = conn.execute(
                                "UPDATE chat_messages SET content = ?1, json = ?2 WHERE id = 'msg_welcome_0'",
                                params![msg.content, j],
                            );
                        }
                    }
                }
            }
        }
    }

    // ---- F4: Decoupled Compute Telemetry (FS-Direct ratio + Attach/Handoff latency) ----

    pub fn record_telemetry(&self, kind: &str, profile: &str, attach_ms: u64, handoff_ms: u64) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute(
                "INSERT INTO compute_telemetry(kind, profile, attach_ms, handoff_ms, created_at) VALUES(?1, ?2, ?3, ?4, ?5)",
                params![kind, profile, attach_ms as i64, handoff_ms as i64, Utc::now().to_rfc3339()],
            );
            self.bump_revision();
        }
    }

    pub fn compute_decoupled_telemetry(&self) -> DecoupledTelemetry {
        let conn = self.lock_conn();
        let fs_direct_calls: u64 = conn
            .query_row("SELECT COUNT(*) FROM compute_telemetry WHERE kind = 'fs_direct'", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            .max(0) as u64;
        let compute_exec_calls: u64 = conn
            .query_row("SELECT COUNT(*) FROM compute_telemetry WHERE kind = 'compute_exec'", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            .max(0) as u64;
        let total = fs_direct_calls + compute_exec_calls;
        let fs_direct_ratio_pct = if total == 0 {
            100
        } else {
            ((fs_direct_calls * 100) / total) as u32
        };
        let avg_attach_ms: u64 = conn
            .query_row(
                "SELECT COALESCE(CAST(AVG(attach_ms) AS INTEGER), 0) FROM compute_telemetry WHERE kind = 'compute_exec'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            .max(0) as u64;
        let avg_handoff_ms: u64 = conn
            .query_row(
                "SELECT COALESCE(CAST(AVG(handoff_ms) AS INTEGER), 0) FROM compute_telemetry WHERE kind = 'compute_exec'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            .max(0) as u64;
        let (last_attach_ms, last_handoff_ms): (u64, u64) = conn
            .query_row(
                "SELECT attach_ms, handoff_ms FROM compute_telemetry WHERE kind = 'compute_exec' ORDER BY id DESC LIMIT 1",
                [],
                |r| Ok((r.get::<_, i64>(0).unwrap_or(0).max(0) as u64, r.get::<_, i64>(1).unwrap_or(0).max(0) as u64)),
            )
            .unwrap_or((0, 0));

        DecoupledTelemetry {
            fs_direct_calls,
            compute_exec_calls,
            fs_direct_ratio_pct,
            avg_attach_ms,
            avg_handoff_ms,
            last_attach_ms,
            last_handoff_ms,
        }
    }

    // ---- 5-Minute Execution Traces & L5 Proposals ----

    pub fn add_trace(&self, tr: &TaskTrace) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO task_traces(id, task_id, json, created_at) VALUES(?1, ?2, ?3, ?4)",
            params![tr.id, tr.task_id, serde_json::to_string(tr)?, tr.created_at],
        )?;
        Ok(())
    }

    pub fn list_traces(&self, limit: usize) -> Vec<TaskTrace> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM task_traces ORDER BY created_at DESC LIMIT ?1") else {
            return vec![];
        };
        stmt.query_map(params![limit as i64], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn save_l5_proposal(&self, p: &L5Proposal) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO l5_proposals(id, status, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json",
            params![p.id, p.status, serde_json::to_string(p)?, p.created_at],
        )?;
        Ok(())
    }

    pub fn list_l5_proposals(&self) -> Vec<L5Proposal> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM l5_proposals ORDER BY created_at DESC LIMIT 30") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    // ---- Custom Workflows & Notification Channels ----

    pub fn save_workflow(&self, wf: &CustomWorkflow) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO custom_workflows(id, json, created_at) VALUES(?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![wf.id, serde_json::to_string(wf)?, wf.created_at],
        )?;
        Ok(())
    }

    pub fn list_workflows(&self) -> Vec<CustomWorkflow> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM custom_workflows ORDER BY created_at DESC LIMIT 60") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_workflow(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM custom_workflows WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn save_notify_channel(&self, ch: &NotifyChannelConfig) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO notify_channels(id, json, created_at) VALUES(?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![ch.id, serde_json::to_string(ch)?, ch.created_at],
        )?;
        self.bump_revision();
        Ok(())
    }

    pub fn list_notify_channels(&self) -> Vec<NotifyChannelConfig> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare("SELECT json FROM notify_channels ORDER BY created_at DESC LIMIT 40") else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_notify_channel(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM notify_channels WHERE id = ?1", params![id])?;
        self.bump_revision();
        Ok(())
    }

    // ---- Context Bank (SQLite WAL + FTS5 + 0-Token Habit Phrases) ----

    pub fn upsert_bank_entry(&self, entry: &BankEntry) -> Result<()> {
        let conn = self.lock_conn();
        let raw = serde_json::to_string(entry)?;
        conn.execute(
            "INSERT INTO context_bank(id, shortcut, pinned, use_count, json, updated_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET shortcut=excluded.shortcut, pinned=excluded.pinned, use_count=excluded.use_count, json=excluded.json, updated_at=excluded.updated_at",
            params![
                entry.id,
                entry.shortcut,
                if entry.pinned { 1 } else { 0 },
                entry.use_count,
                raw,
                entry.updated_at
            ],
        )?;
        self.bump_revision();
        Ok(())
    }

    pub fn list_bank_entries(&self) -> Vec<BankEntry> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT json FROM context_bank ORDER BY pinned DESC, use_count DESC, updated_at DESC LIMIT 200",
        ) else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_bank_entry(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM context_bank WHERE id = ?1", params![id])?;
        self.bump_revision();
        Ok(())
    }

    pub fn bump_bank_use(&self, id: &str) -> Option<BankEntry> {
        let mut all = self.list_bank_entries();
        if let Some(entry) = all.iter_mut().find(|e| e.id == id) {
            entry.use_count += 1;
            let now = Utc::now().to_rfc3339();
            entry.last_used_at = Some(now.clone());
            entry.updated_at = now;
            let cloned = entry.clone();
            let _ = self.upsert_bank_entry(&cloned);
            return Some(cloned);
        }
        None
    }

    pub fn record_habit_phrase(&self, phrase: &str) {
        let key = phrase.trim().to_lowercase();
        if key.is_empty() {
            return;
        }
        let now = Utc::now().to_rfc3339();
        let conn = self.lock_conn();
        let _ = conn.execute(
            "INSERT INTO habit_phrases(phrase_key, phrase, count, dismissed, last_seen_at)
             VALUES(?1, ?2, 1, 0, ?3)
             ON CONFLICT(phrase_key) DO UPDATE SET count = count + 1, last_seen_at = excluded.last_seen_at",
            params![key, phrase.trim(), now],
        );
        self.bump_revision();
    }

    pub fn list_habit_candidates(&self, min_count: u32) -> Vec<HabitCandidate> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT phrase, count, last_seen_at FROM habit_phrases WHERE dismissed = 0 AND count >= ?1 ORDER BY count DESC, last_seen_at DESC LIMIT 8",
        ) else {
            return vec![];
        };
        stmt.query_map(params![min_count], |r| {
            let phrase: String = r.get(0)?;
            let count: u32 = r.get(1)?;
            let last_seen_at: String = r.get(2)?;
            Ok(HabitCandidate {
                suggested_shortcut: normalize_shortcut("", &phrase),
                phrase,
                count,
                last_seen_at,
            })
        })
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect()
    }

    pub fn dismiss_habit_phrase(&self, phrase: &str) -> Result<()> {
        let key = phrase.trim().to_lowercase();
        let conn = self.lock_conn();
        conn.execute("UPDATE habit_phrases SET dismissed = 1 WHERE phrase_key = ?1", params![key])?;
        Ok(())
    }

    // ---- Task Oracle Speculative Next-Move Queue ----

    pub fn save_speculative_move(&self, mv: &SpeculativeMove) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO speculative_moves(id, target_id, step_order, status, json, updated_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET step_order=excluded.step_order, status=excluded.status, json=excluded.json, updated_at=excluded.updated_at",
            params![
                mv.id,
                mv.target_id,
                mv.step_order,
                format!("{:?}", mv.status).to_lowercase(),
                serde_json::to_string(mv)?,
                mv.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn list_speculative_moves(&self, target_id: Option<&str>) -> Vec<SpeculativeMove> {
        let conn = self.lock_conn();
        let rows: Vec<String> = if let Some(tid) = target_id {
            let Ok(mut stmt) = conn.prepare(
                "SELECT json FROM speculative_moves WHERE target_id = ?1 ORDER BY step_order ASC, updated_at ASC LIMIT 40",
            ) else {
                return vec![];
            };
            stmt.query_map(params![tid], |r| r.get(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        } else {
            let Ok(mut stmt) = conn.prepare(
                "SELECT json FROM speculative_moves ORDER BY updated_at DESC LIMIT 80",
            ) else {
                return vec![];
            };
            stmt.query_map([], |r| r.get(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        };
        rows.into_iter()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_speculative_move(&self, id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute("DELETE FROM speculative_moves WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ========================================================================
    // XyzCode v3.1 Epistemic Memory Substrate (Banks, Units, Observations,
    // Entities/Aliases, Causal Edges, Directives, Living Pages, 4-Way Recall)
    // ========================================================================

    pub fn ensure_memory_bank(
        &self,
        bank_id: &str,
        name: &str,
        profession_id: &str,
        domain: ProfessionDomain,
        read_only: bool,
    ) -> Result<MemoryBankMeta> {
        if let Some(existing) = self.get_memory_bank(bank_id) {
            return Ok(existing);
        }
        let profile = epistemic_profile_for_profession(profession_id, domain);
        let now = Utc::now().to_rfc3339();
        let gen_id = format!("gen_{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let meta = MemoryBankMeta {
            bank_id: bank_id.to_string(),
            name: name.to_string(),
            profession_id: profession_id.to_string(),
            read_only,
            generation_id: gen_id.clone(),
            disposition: profile.disposition,
            entity_labels: profile.entity_labels.clone(),
            mcp_instructions: format!(
                "你是接入 XyzCode 本地纯 Rust 记忆库「{}」的智能体。{}。开工前先读活体知识页，重要踩坑与决策请调用 retain 沉淀。",
                name,
                profile.disposition.prompt_hint()
            ),
            updated_at: now.clone(),
        };
        {
            let conn = self.lock_conn();
            conn.execute(
                "INSERT INTO memory_banks(bank_id, generation_id, read_only, json, updated_at) VALUES(?1, ?2, ?3, ?4, ?5)",
                params![bank_id, gen_id, if read_only { 1 } else { 0 }, serde_json::to_string(&meta)?, now],
            )?;
        }
        // Seed 3 default Living Pages for this profession (body starts empty -> presentation-only notice on read!)
        for (slug, title, ptype, query) in profile.default_pages {
            let page = LivingPage {
                id: format!("page_{}_{}", bank_id.replace(':', "_"), slug),
                bank_id: bank_id.to_string(),
                slug: slug.to_string(),
                title: title.to_string(),
                page_type: ptype.to_string(),
                source_query: query.to_string(),
                content: String::new(),
                tags: vec![format!("type:{}", ptype), format!("profession:{}", profession_id)],
                max_tokens: 1600,
                based_on: Vec::new(),
                version: 1,
                updated_at: now.clone(),
            };
            let _ = self.upsert_living_page(&page, None);
        }
        Ok(meta)
    }

    pub fn get_memory_bank(&self, bank_id: &str) -> Option<MemoryBankMeta> {
        let conn = self.lock_conn();
        let raw: Option<String> = conn
            .query_row(
                "SELECT json FROM memory_banks WHERE bank_id = ?1",
                params![bank_id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();
        raw.and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn list_memory_banks(&self) -> Vec<MemoryBankMeta> {
        let conn = self.lock_conn();
        let Ok(mut stmt) =
            conn.prepare("SELECT json FROM memory_banks ORDER BY read_only DESC, updated_at DESC")
        else {
            return vec![];
        };
        stmt.query_map([], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn set_memory_bank_read_only(&self, bank_id: &str, read_only: bool) -> Result<()> {
        if let Some(mut meta) = self.get_memory_bank(bank_id) {
            meta.read_only = read_only;
            meta.updated_at = Utc::now().to_rfc3339();
            let conn = self.lock_conn();
            conn.execute(
                "UPDATE memory_banks SET read_only = ?2, json = ?3, updated_at = ?4 WHERE bank_id = ?1",
                params![bank_id, if read_only { 1 } else { 0 }, serde_json::to_string(&meta)?, meta.updated_at],
            )?;
        }
        Ok(())
    }

    /// Deletes a bank and all its data atomically (any in-flight background job holding an older
    /// `generation_id` will immediately fail `assert_bank_generation` instead of resurrecting ghost rows!).
    pub fn delete_memory_bank(&self, bank_id: &str) -> Result<()> {
        self.ensure_bank_writable(bank_id)?;
        let conn = self.lock_conn();
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM memory_units_fts WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM memory_edges WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM archived_causal_links WHERE bank_id = ?1", params![bank_id])?;
        tx.execute(
            "DELETE FROM memory_unit_entities WHERE unit_id IN (SELECT id FROM memory_units WHERE bank_id = ?1)",
            params![bank_id],
        )?;
        tx.execute("DELETE FROM memory_entity_aliases WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM memory_entities WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM memory_observations WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM memory_units WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM bank_directives WHERE bank_id = ?1", params![bank_id])?;
        tx.execute(
            "DELETE FROM living_page_history WHERE page_id IN (SELECT id FROM living_pages WHERE bank_id = ?1)",
            params![bank_id],
        )?;
        tx.execute("DELETE FROM living_pages WHERE bank_id = ?1", params![bank_id])?;
        tx.execute("DELETE FROM memory_banks WHERE bank_id = ?1", params![bank_id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn assert_bank_generation(&self, bank_id: &str, expected_generation_id: &str) -> Result<()> {
        let bank = self
            .get_memory_bank(bank_id)
            .ok_or_else(|| anyhow::anyhow!("记忆库 '{}' 已被删除", bank_id))?;
        if bank.generation_id != expected_generation_id {
            anyhow::bail!(
                "记忆库 '{}' 已被重建（generation mismatch），拒绝写入过期后台任务数据",
                bank_id
            );
        }
        Ok(())
    }

    /// Retains a memory unit with:
    /// - Read-only Knowledge Bank protection
    /// - 45-pattern Memory Defense screening (`Allow`/`Redact`/`Block`)
    /// - 0-Token Triage & `stated_after` temporal immutability guard
    /// - Automatic native-script entity extraction + entity alias resolution + causal edge linking
    pub fn retain_memory_unit(
        &self,
        bank_id: &str,
        fact_type: MemoryFactType,
        raw_content: &str,
        context: &str,
        tags: Vec<String>,
        occurred_start: Option<String>,
        occurred_end: Option<String>,
        mentioned_at: Option<String>,
        source_session_id: Option<String>,
        source_turn: Option<u32>,
        causal_parent_id: Option<&str>,
        defense_policy: &MemoryDefensePolicy,
        expected_generation_id: Option<&str>,
    ) -> Result<(Option<MemoryUnit>, MemoryDefenseResult, TriageVerdict)> {
        let bank = self.ensure_memory_bank(
            bank_id,
            bank_id,
            "fullstack",
            ProfessionDomain::Engineering,
            false,
        )?;
        if bank.read_only {
            anyhow::bail!("记忆库「{}」为只读标准知识库，禁止写入修改", bank.name);
        }
        if let Some(exp_gen) = expected_generation_id {
            self.assert_bank_generation(bank_id, exp_gen)?;
        }

        // 1. 45-pattern Memory Defense screen BEFORE touching storage
        let defense = screen_memory_defense(raw_content, defense_policy);
        if defense.action == MemoryDefenseAction::Block {
            return Ok((None, defense, TriageVerdict::Chatter));
        }
        let clean_content = defense.sanitized_content.trim().to_string();
        if clean_content.is_empty() {
            return Ok((None, defense, TriageVerdict::Chatter));
        }

        let now = Utc::now().to_rfc3339();
        let mentioned = mentioned_at.unwrap_or_else(|| now.clone());

        // Idempotent exact-content dedup: if an identical live unit already exists in this bank,
        // reinforce its `proof_count` instead of inserting duplicate rows!
        // IMPORTANT: drop the `conn` MutexGuard BEFORE calling `self.list_memory_units` (no re-entrant lock!).
        let existing_dup_id: Option<String> = {
            let conn = self.lock_conn();
            let dup_id: Option<String> = conn
                .query_row(
                    "SELECT id FROM memory_units WHERE bank_id = ?1 AND fact_type = ?2 AND content = ?3 AND status = 'live' LIMIT 1",
                    params![bank_id, fact_type.as_str(), clean_content],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(ref existing_id) = dup_id {
                conn.execute(
                    "UPDATE memory_units SET proof_count = proof_count + 1, updated_at = ?2 WHERE id = ?1",
                    params![existing_id, now],
                )?;
            }
            dup_id
        };
        if let Some(existing_id) = existing_dup_id {
            let updated = self
                .list_memory_units(bank_id, 500)
                .into_iter()
                .find(|u| u.id == existing_id);
            return Ok((updated, defense, TriageVerdict::Restates(existing_id)));
        }

        // 2. 0-Token Triage against existing live observations
        let existing_obs = self.list_observations(bank_id);
        let verdict = triage_memory_zero_token(&clean_content, &mentioned, &existing_obs, false);
        if verdict == TriageVerdict::Chatter && fact_type == MemoryFactType::World {
            return Ok((None, defense, verdict));
        }

        let unit_id = format!("mem_{}", &uuid::Uuid::new_v4().to_string()[..10]);
        let unit = MemoryUnit {
            id: unit_id.clone(),
            bank_id: bank_id.to_string(),
            fact_type,
            content: clean_content.clone(),
            context: context.to_string(),
            tags: tags.clone(),
            occurred_start: occurred_start.or_else(|| Some(mentioned.clone())),
            occurred_end,
            mentioned_at: mentioned.clone(),
            source_session_id,
            source_turn,
            confidence: if matches!(fact_type, MemoryFactType::Constraint | MemoryFactType::DeadEnd) {
                0.95
            } else {
                0.85
            },
            proof_count: 1,
            generation_id: bank.generation_id.clone(),
            status: MemoryStatus::Live,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        {
            let conn = self.lock_conn();
            conn.execute(
                "INSERT INTO memory_units(
                    id, bank_id, fact_type, content, context, tags_json,
                    occurred_start, occurred_end, mentioned_at, source_session_id, source_turn,
                    confidence, proof_count, generation_id, status, created_at, updated_at
                 ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
                params![
                    unit.id,
                    unit.bank_id,
                    unit.fact_type.as_str(),
                    unit.content,
                    unit.context,
                    serde_json::to_string(&unit.tags)?,
                    unit.occurred_start,
                    unit.occurred_end,
                    unit.mentioned_at,
                    unit.source_session_id,
                    unit.source_turn,
                    unit.confidence,
                    unit.proof_count,
                    unit.generation_id,
                    unit.status.as_str(),
                    unit.created_at,
                    unit.updated_at,
                ],
            )?;
            let _ = conn.execute(
                "INSERT INTO memory_units_fts(unit_id, bank_id, content, context) VALUES(?1, ?2, ?3, ?4)",
                params![unit.id, unit.bank_id, unit.content, unit.context],
            );
        }

        // 3. Extract & link native-script entities (respecting controlled taxonomy & existing aliases)
        let entities = extract_entities_zero_token(&clean_content, &bank.entity_labels);
        let mut linked_entity_ids = Vec::new();
        for (ename, elabel) in entities {
            if let Ok(eid) = self.upsert_entity_and_link(bank_id, &ename, &elabel, &unit.id) {
                linked_entity_ids.push(eid);
            }
        }
        // Connect co-occurring units sharing an entity (graph arm!)
        if !linked_entity_ids.is_empty() {
            let conn = self.lock_conn();
            for eid in &linked_entity_ids {
                if let Ok(mut stmt) = conn.prepare(
                    "SELECT unit_id FROM memory_unit_entities WHERE entity_id = ?1 AND unit_id != ?2 LIMIT 6",
                ) {
                    let peers: Vec<String> = stmt
                        .query_map(params![eid, unit.id], |r| r.get(0))
                        .ok()
                        .into_iter()
                        .flatten()
                        .flatten()
                        .collect();
                    for peer_id in peers {
                        let _ = conn.execute(
                            "INSERT OR IGNORE INTO memory_edges(src_id, dst_id, bank_id, link_type, weight, created_at)
                             VALUES(?1, ?2, ?3, 'relates_to', 0.85, ?4)",
                            params![unit.id, peer_id, bank_id, now],
                        );
                    }
                }
            }
        }

        // 4. Optional causal edge (guaranteed non-self-loop via CHECK + Rust guard)
        if let Some(parent_id) = causal_parent_id {
            if let Some(link) = CausalLinkDescriptor::validated(&unit.id, parent_id, "caused_by", 1.0) {
                let _ = self.add_memory_edge(bank_id, &link);
            }
        }

        // 5. Update/Refine Observations (proof_count += 1, exact evidence quote, never silent overwrite)
        match &verdict {
            TriageVerdict::Restates(obs_id) => {
                let _ = self.reinforce_observation(
                    obs_id,
                    EvidenceQuote {
                        unit_id: unit.id.clone(),
                        quote: clean_content.chars().take(180).collect(),
                        mentioned_at: mentioned.clone(),
                    },
                );
            }
            TriageVerdict::Changes(obs_id) => {
                let _ = self.revise_observation_with_contradiction(
                    obs_id,
                    &clean_content,
                    EvidenceQuote {
                        unit_id: unit.id.clone(),
                        quote: clean_content.chars().take(180).collect(),
                        mentioned_at: mentioned.clone(),
                    },
                );
            }
            TriageVerdict::New => {
                if clean_content.chars().count() >= 14 {
                    let obs = MemoryObservation {
                        id: format!("obs_{}", &uuid::Uuid::new_v4().to_string()[..10]),
                        bank_id: bank_id.to_string(),
                        claim: clean_content.chars().take(240).collect(),
                        proof_count: 1,
                        confidence: unit.confidence,
                        evidence: vec![EvidenceQuote {
                            unit_id: unit.id.clone(),
                            quote: clean_content.chars().take(180).collect(),
                            mentioned_at: mentioned.clone(),
                        }],
                        tags,
                        last_mentioned_at: mentioned,
                        retracted_at: None,
                        updated_at: now,
                    };
                    let _ = self.upsert_observation(&obs);
                }
            }
            TriageVerdict::Chatter => {}
        }

        Ok((Some(unit), defense, verdict))
    }

    pub fn add_memory_edge(&self, bank_id: &str, link: &CausalLinkDescriptor) -> Result<()> {
        if link.from_unit_id == link.to_unit_id {
            return Ok(()); // Double-guard against self-loops
        }
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO memory_edges(src_id, dst_id, bank_id, link_type, weight, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(src_id, dst_id, link_type) DO UPDATE SET weight = MAX(weight, excluded.weight)",
            params![
                link.from_unit_id,
                link.to_unit_id,
                bank_id,
                link.link_type,
                link.weight,
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    pub fn list_memory_edges(&self, bank_id: &str) -> Vec<CausalLinkDescriptor> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT src_id, dst_id, link_type, weight FROM memory_edges WHERE bank_id = ?1 LIMIT 400",
        ) else {
            return vec![];
        };
        stmt.query_map(params![bank_id], |r| {
            Ok(CausalLinkDescriptor {
                from_unit_id: r.get(0)?,
                to_unit_id: r.get(1)?,
                link_type: r.get(2)?,
                weight: r.get(3)?,
            })
        })
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect()
    }

    /// Invalidates (retracts) a memory unit:
    /// - Snapshots its incident causal edges into `archived_causal_links` for lossless Undo (`#2864`)
    /// - Removes live FTS5 & edge rows + runs incremental entity prune maintenance (recomputes `mention_count`)
    /// - Reconciles all Living Pages in the bank via `RetractedGrounding` so stale citations vanish immediately!
    pub fn retract_memory_unit(&self, unit_id: &str) -> Result<usize> {
        let now = Utc::now().to_rfc3339();
        let bank_id: String = {
            let conn = self.lock_conn();
            let bid: Option<String> = conn
                .query_row(
                    "SELECT bank_id FROM memory_units WHERE id = ?1",
                    params![unit_id],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(bid) = bid else {
                return Ok(0);
            };
            // Storage-level Read-Only Knowledge Bank protection (no caller can bypass!)
            let is_ro: i64 = conn
                .query_row(
                    "SELECT read_only FROM memory_banks WHERE bank_id = ?1",
                    params![bid],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if is_ro != 0 {
                anyhow::bail!("只读标准知识库 '{}' 禁止撤销或修改记忆", bid);
            }
            // Snapshot causal links before deletion so restore rematerializes them!
            let links: Vec<CausalLinkDescriptor> = {
                let mut stmt = conn.prepare(
                    "SELECT src_id, dst_id, link_type, weight FROM memory_edges
                     WHERE src_id = ?1 OR dst_id = ?1",
                )?;
                stmt.query_map(params![unit_id], |r| {
                    Ok(CausalLinkDescriptor {
                        from_unit_id: r.get(0)?,
                        to_unit_id: r.get(1)?,
                        link_type: r.get(2)?,
                        weight: r.get(3)?,
                    })
                })?
                .flatten()
                .collect()
            };
            if !links.is_empty() {
                conn.execute(
                    "INSERT INTO archived_causal_links(unit_id, bank_id, links_json, archived_at)
                     VALUES(?1, ?2, ?3, ?4)
                     ON CONFLICT(unit_id) DO UPDATE SET links_json = excluded.links_json, archived_at = excluded.archived_at",
                    params![unit_id, bid, serde_json::to_string(&links)?, now],
                )?;
            }
            conn.execute(
                "UPDATE memory_units SET status = 'invalidated', updated_at = ?2 WHERE id = ?1",
                params![unit_id, now],
            )?;
            conn.execute("DELETE FROM memory_units_fts WHERE unit_id = ?1", params![unit_id])?;
            conn.execute(
                "DELETE FROM memory_edges WHERE src_id = ?1 OR dst_id = ?1",
                params![unit_id],
            )?;

            // Event-driven entity maintenance pass: prune orphaned entities & recompute exact mention_count
            let affected_entities: Vec<String> = {
                let mut stmt = conn.prepare(
                    "SELECT entity_id FROM memory_unit_entities WHERE unit_id = ?1",
                )?;
                stmt.query_map(params![unit_id], |r| r.get(0))?
                    .flatten()
                    .collect()
            };
            conn.execute("DELETE FROM memory_unit_entities WHERE unit_id = ?1", params![unit_id])?;
            for eid in affected_entities {
                let remaining: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM memory_unit_entities WHERE entity_id = ?1",
                        params![eid],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                if remaining == 0 {
                    let _ = conn.execute("DELETE FROM memory_entity_aliases WHERE entity_id = ?1", params![eid]);
                    let _ = conn.execute("DELETE FROM memory_entities WHERE id = ?1", params![eid]);
                } else {
                    let _ = conn.execute(
                        "UPDATE memory_entities SET mention_count = ?2, updated_at = ?3 WHERE id = ?1",
                        params![eid, remaining, now],
                    );
                }
            }
            bid
        };

        // Reconcile Living Pages with `RetractedGrounding`!
        let live_ids = self.live_memory_id_set(&bank_id);
        let mut updated_pages = 0usize;
        for mut page in self.list_living_pages(&bank_id) {
            let prev = page.content.clone();
            let retracted = reconcile_page_retractions(&mut page, &live_ids);
            if !retracted.is_empty() {
                let _ = self.upsert_living_page(
                    &page,
                    Some((&prev, &format!("反向撤销清理 {} 条作废引用", retracted.retracted_facts.len()))),
                );
                updated_pages += 1;
            }
        }
        Ok(updated_pages)
    }

    /// Undoes a retraction and rematerializes snapshotted causal links + entity graph links!
    pub fn restore_memory_unit(&self, unit_id: &str) -> Result<usize> {
        let now = Utc::now().to_rfc3339();
        let (bank_id, content, restored_links): (String, String, usize) = {
            let conn = self.lock_conn();
            let row: Option<(String, String, String, String)> = conn
                .query_row(
                    "SELECT bank_id, content, context, status FROM memory_units WHERE id = ?1",
                    params![unit_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let Some((bank_id, content, context, status)) = row else {
                return Ok(0);
            };
            let is_ro: i64 = conn
                .query_row(
                    "SELECT read_only FROM memory_banks WHERE bank_id = ?1",
                    params![bank_id],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if is_ro != 0 {
                anyhow::bail!("只读标准知识库 '{}' 禁止恢复修改", bank_id);
            }
            if status == "live" {
                return Ok(0); // Idempotent: prevent duplicate FTS5 entries on repeated restore!
            }
            conn.execute(
                "UPDATE memory_units SET status = 'live', updated_at = ?2 WHERE id = ?1",
                params![unit_id, now],
            )?;
            let _ = conn.execute("DELETE FROM memory_units_fts WHERE unit_id = ?1", params![unit_id]);
            let _ = conn.execute(
                "INSERT INTO memory_units_fts(unit_id, bank_id, content, context) VALUES(?1, ?2, ?3, ?4)",
                params![unit_id, bank_id, content, context],
            );

            let mut restored_links = 0usize;
            let archived: Option<String> = conn
                .query_row(
                    "SELECT links_json FROM archived_causal_links WHERE unit_id = ?1",
                    params![unit_id],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(json) = archived {
                if let Ok(links) = serde_json::from_str::<Vec<CausalLinkDescriptor>>(&json) {
                    for l in links {
                        if let Some(valid) = CausalLinkDescriptor::validated(
                            &l.from_unit_id,
                            &l.to_unit_id,
                            &l.link_type,
                            l.weight,
                        ) {
                            if conn
                                .execute(
                                    "INSERT OR IGNORE INTO memory_edges(src_id, dst_id, bank_id, link_type, weight, created_at)
                                     VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
                                    params![valid.from_unit_id, valid.to_unit_id, bank_id, valid.link_type, valid.weight, now],
                                )
                                .is_ok()
                            {
                                restored_links += 1;
                            }
                        }
                    }
                }
                let _ = conn.execute("DELETE FROM archived_causal_links WHERE unit_id = ?1", params![unit_id]);
            }
            (bank_id, content, restored_links)
        };

        // Rematerialize entities & links that were pruned when the unit was retracted!
        let labels = self
            .get_memory_bank(&bank_id)
            .map(|b| b.entity_labels)
            .unwrap_or_default();
        for (ename, elabel) in extract_entities_zero_token(&content, &labels) {
            let _ = self.upsert_entity_and_link(&bank_id, &ename, &elabel, unit_id);
        }

        // Recompile Living Pages so the restored unit immediately reappears in pages & mirrors!
        let _ = self.refresh_living_pages(&bank_id, "restore 恢复重建");

        Ok(restored_links)
    }

    pub fn live_memory_id_set(&self, bank_id: &str) -> std::collections::HashSet<String> {
        let conn = self.lock_conn();
        let mut set = std::collections::HashSet::new();
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id FROM memory_units WHERE bank_id = ?1 AND status = 'live'",
        ) {
            for id in stmt.query_map(params![bank_id], |r| r.get::<_, String>(0)).ok().into_iter().flatten().flatten() {
                set.insert(id);
            }
        }
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id FROM memory_observations WHERE bank_id = ?1 AND retracted_at IS NULL",
        ) {
            for id in stmt.query_map(params![bank_id], |r| r.get::<_, String>(0)).ok().into_iter().flatten().flatten() {
                set.insert(id);
            }
        }
        set
    }

    pub fn list_memory_units(&self, bank_id: &str, limit: usize) -> Vec<MemoryUnit> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, bank_id, fact_type, content, context, tags_json, occurred_start, occurred_end,
                    mentioned_at, source_session_id, source_turn, confidence, proof_count, generation_id,
                    status, created_at, updated_at
             FROM memory_units WHERE bank_id = ?1 AND status = 'live'
             ORDER BY mentioned_at DESC LIMIT ?2",
        ) else {
            return vec![];
        };
        stmt.query_map(params![bank_id, limit as i64], |r| {
            let tags_s: String = r.get(5)?;
            Ok(MemoryUnit {
                id: r.get(0)?,
                bank_id: r.get(1)?,
                fact_type: MemoryFactType::parse(&r.get::<_, String>(2)?),
                content: r.get(3)?,
                context: r.get(4)?,
                tags: serde_json::from_str(&tags_s).unwrap_or_default(),
                occurred_start: r.get(6)?,
                occurred_end: r.get(7)?,
                mentioned_at: r.get(8)?,
                source_session_id: r.get(9)?,
                source_turn: r.get(10)?,
                confidence: r.get(11)?,
                proof_count: r.get(12)?,
                generation_id: r.get(13)?,
                status: MemoryStatus::parse(&r.get::<_, String>(14)?),
                created_at: r.get(15)?,
                updated_at: r.get(16)?,
            })
        })
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect()
    }

    /// 4-Way Parallel Pure-Rust Local Recall (<5ms):
    /// 1. BM25/FTS5 with IDF-selective query term pruning
    /// 2. Local CJK 2-gram + word semantic similarity
    /// 3. 2-Hop entity/causal graph spreading activation
    /// 4. Chinese + English temporal window proximity
    /// Supports both Rank-Space Boosted RRF (`dedup_mode = false`) & `interleave_fusion` (`dedup_mode = true`)!
    pub fn recall_epistemic_4way(
        &self,
        bank_id: &str,
        query: &str,
        required_tag: Option<&str>,
        limit: usize,
        dedup_mode: bool,
    ) -> (Vec<MemoryUnit>, SearchTrace) {
        let started = std::time::Instant::now();
        let now = Utc::now();
        let all_live = self.list_memory_units(bank_id, 500);
        // Optional branch/client tag scoping (strict isolation: only `scope:main` or exact matching tag!)
        let scoped: Vec<MemoryUnit> = if let Some(req_tag) = required_tag {
            all_live
                .into_iter()
                .filter(|u| {
                    u.tags.iter().any(|t| t == "scope:main" || t.eq_ignore_ascii_case(req_tag))
                })
                .collect()
        } else {
            all_live
        };

        let mut by_id: std::collections::HashMap<String, MemoryUnit> = scoped
            .iter()
            .cloned()
            .map(|u| (u.id.clone(), u))
            .collect();

        // Build per-bank lightweight doc-frequency table for IDF-selective BM25 pruning
        let total_docs = (scoped.len().max(1)) as f64;
        let mut df_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for u in &scoped {
            let unique_terms: std::collections::HashSet<String> =
                extract_multilingual_terms(&u.content).into_iter().collect();
            for t in unique_terms {
                *df_counts.entry(t).or_insert(0) += 1;
            }
        }
        let doc_freqs: std::collections::HashMap<String, f64> = df_counts
            .into_iter()
            .map(|(k, c)| (k, c as f64 / total_docs))
            .collect();

        let query_terms = extract_multilingual_terms(query);
        let selective_terms = select_idf_selective_terms(&query_terms, &doc_freqs, 6, 0.65);

        // --- Arm 1: IDF-Selective BM25 / FTS5 (+ CJK substring/TF-IDF fallback because `unicode61`
        // treats unspaced Chinese clauses as single tokens and misses 2-gram queries!) ---
        let mut bm25_arm = Vec::new();
        let mut bm25_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        if !selective_terms.is_empty() {
            let fts_query = selective_terms
                .iter()
                .map(|t| format!("\"{}\"", t.replace('"', "")))
                .collect::<Vec<_>>()
                .join(" OR ");
            let conn = self.lock_conn();
            if let Ok(mut stmt) = conn.prepare(
                "SELECT unit_id, bm25(memory_units_fts) AS rank_score
                 FROM memory_units_fts
                 WHERE bank_id = ?1 AND memory_units_fts MATCH ?2
                 ORDER BY rank_score ASC LIMIT 40",
            ) {
                if let Ok(rows) = stmt.query_map(params![bank_id, fts_query], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
                }) {
                    for (uid, raw_bm25) in rows.flatten() {
                        if by_id.contains_key(&uid) && bm25_seen.insert(uid.clone()) {
                            bm25_arm.push(ArmCandidate {
                                unit_id: uid,
                                arm: RetrievalArm::Bm25,
                                raw_score: (-raw_bm25).max(0.01),
                            });
                        }
                    }
                }
            }
            drop(conn);

            // CJK-aware IDF-weighted lexical fallback for continuous Chinese phrases missed by `unicode61`
            let has_cjk_term = selective_terms
                .iter()
                .any(|t| t.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)));
            if bm25_arm.is_empty() || has_cjk_term {
                let mut cjk_scored: Vec<(String, f64)> = Vec::new();
                for u in &scoped {
                    if bm25_seen.contains(&u.id) {
                        continue;
                    }
                    let hay = format!("{} {}", u.content, u.context).to_lowercase();
                    let mut score = 0.0f64;
                    for term in &selective_terms {
                        if hay.contains(term.as_str()) {
                            let df = doc_freqs.get(term).copied().unwrap_or(0.05).clamp(0.01, 1.0);
                            score += (1.0 / df).ln_1p();
                        }
                    }
                    if score > 0.0 {
                        cjk_scored.push((u.id.clone(), score));
                    }
                }
                cjk_scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                for (uid, sc) in cjk_scored.into_iter().take(40usize.saturating_sub(bm25_arm.len())) {
                    bm25_arm.push(ArmCandidate {
                        unit_id: uid,
                        arm: RetrievalArm::Bm25,
                        raw_score: sc,
                    });
                }
            }
        }

        // --- Arm 2: Local CJK 2-gram + Word Semantic ---
        let mut semantic_scored: Vec<(String, f64)> = scoped
            .iter()
            .map(|u| (u.id.clone(), local_semantic_similarity(query, &u.content)))
            .filter(|(_, s)| *s >= 0.08)
            .collect();
        semantic_scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        let semantic_arm: Vec<ArmCandidate> = semantic_scored
            .into_iter()
            .take(40)
            .map(|(uid, score)| ArmCandidate {
                unit_id: uid,
                arm: RetrievalArm::Semantic,
                raw_score: score,
            })
            .collect();

        // --- Arm 3: 2-Hop Entity / Causal Graph Spreading Activation ---
        let mut seed_ids: Vec<String> = semantic_arm
            .iter()
            .take(4)
            .chain(bm25_arm.iter().take(4))
            .map(|c| c.unit_id.clone())
            .collect();
        seed_ids.sort();
        seed_ids.dedup();

        let edges = self.list_memory_edges(bank_id);
        let mut adj: std::collections::HashMap<&str, Vec<(&str, f64)>> = std::collections::HashMap::new();
        for e in &edges {
            adj.entry(e.from_unit_id.as_str()).or_default().push((e.to_unit_id.as_str(), e.weight));
            adj.entry(e.to_unit_id.as_str()).or_default().push((e.from_unit_id.as_str(), e.weight * 0.85));
        }
        let mut activation: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        for seed in &seed_ids {
            if let Some(n1) = adj.get(seed.as_str()) {
                for &(hop1, w1) in n1 {
                    *activation.entry(hop1.to_string()).or_insert(0.0) += 0.70 * w1;
                    if let Some(n2) = adj.get(hop1) {
                        for &(hop2, w2) in n2 {
                            if hop2 != seed.as_str() {
                                *activation.entry(hop2.to_string()).or_insert(0.0) += 0.30 * w1 * w2;
                            }
                        }
                    }
                }
            }
        }
        let mut graph_scored: Vec<(String, f64)> = activation
            .into_iter()
            .filter(|(uid, _)| by_id.contains_key(uid))
            .collect();
        graph_scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        let graph_arm: Vec<ArmCandidate> = graph_scored
            .into_iter()
            .take(30)
            .map(|(uid, act)| ArmCandidate {
                unit_id: uid,
                arm: RetrievalArm::Graph,
                raw_score: act,
            })
            .collect();

        // --- Arm 4: Chinese + English Temporal Proximity ---
        let temp_window = parse_temporal_window(query, now);
        let has_content_or_graph_hit =
            !semantic_arm.is_empty() || !bm25_arm.is_empty() || !graph_arm.is_empty();
        let allow_recency_fallback = query.trim().is_empty() || has_content_or_graph_hit;
        let mut temporal_scored: Vec<(String, f64)> = Vec::new();
        for u in &scoped {
            let dt = u
                .occurred_start
                .as_deref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .or_else(|| chrono::DateTime::parse_from_rfc3339(&u.mentioned_at).ok())
                .map(|d| d.with_timezone(&Utc));
            if let Some(d) = dt {
                if let Some(ref win) = temp_window {
                    if d >= win.start && d <= win.end {
                        let mid = win.start + (win.end - win.start) / 2;
                        let span = (win.end - win.start).num_seconds().abs().max(60) as f64;
                        let dist = (d - mid).num_seconds().abs() as f64;
                        let prox = (1.0 - (dist / span)).clamp(0.15, 1.0);
                        temporal_scored.push((u.id.clone(), prox));
                    }
                } else if allow_recency_fallback {
                    let age_days = (now - d).num_hours().max(0) as f64 / 24.0;
                    let rec = (-age_days / 21.0).exp();
                    if rec >= 0.25 {
                        temporal_scored.push((u.id.clone(), rec));
                    }
                }
            }
        }
        temporal_scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        let temporal_arm: Vec<ArmCandidate> = temporal_scored
            .into_iter()
            .take(30)
            .map(|(uid, sc)| ArmCandidate {
                unit_id: uid,
                arm: RetrievalArm::Temporal,
                raw_score: sc,
            })
            .collect();

        // Dynamic Rank-Space Boosting: boost Temporal when query names a time window, Graph for causal/error queries
        let mut boosts = std::collections::HashMap::new();
        if temp_window.is_some() {
            boosts.insert(RetrievalArm::Temporal, BoostLevel::High);
        }
        let ql = query.to_ascii_lowercase();
        if ql.contains("为什么") || ql.contains("报错") || ql.contains("踩坑") || ql.contains("关系") || ql.contains("why") || ql.contains("error") {
            boosts.insert(RetrievalArm::Graph, BoostLevel::Medium);
        }

        let mut arm_counts = std::collections::BTreeMap::new();
        arm_counts.insert("semantic".to_string(), semantic_arm.len());
        arm_counts.insert("bm25".to_string(), bm25_arm.len());
        arm_counts.insert("graph".to_string(), graph_arm.len());
        arm_counts.insert("temporal".to_string(), temporal_arm.len());

        let arms = vec![
            (RetrievalArm::Semantic, semantic_arm),
            (RetrievalArm::Bm25, bm25_arm),
            (RetrievalArm::Graph, graph_arm),
            (RetrievalArm::Temporal, temporal_arm),
        ];

        let merged = if dedup_mode {
            interleave_fusion(&arms)
        } else {
            reciprocal_rank_fusion(&arms, &boosts, 30, 60.0)
        };

        let mut results = Vec::new();
        let mut hits = Vec::new();
        let mut dead_end_intercepts = 0usize;

        for (final_idx, mc) in merged.into_iter().take(limit.max(1)).enumerate() {
            if let Some(u) = by_id.remove(&mc.unit_id) {
                if u.fact_type == MemoryFactType::DeadEnd {
                    dead_end_intercepts += 1;
                }
                let act = mc.arm_scores.get("graph").copied().unwrap_or(0.0);
                let sem = mc.arm_scores.get("semantic").copied().unwrap_or(0.0);
                let rec = mc.arm_scores.get("temporal").copied().unwrap_or(0.4);
                let freq = ((u.proof_count as f64).ln_1p() / 3.0).clamp(0.1, 1.0);
                let weights = WeightComponents::compute(act, sem, rec, freq);
                hits.push(TraceHitDetail {
                    unit_id: u.id.clone(),
                    fact_type: u.fact_type,
                    content: u.content.clone(),
                    source_turn: u.source_turn,
                    proof_count: u.proof_count,
                    mentioned_at: u.mentioned_at.clone(),
                    rrf_rank: mc.rrf_rank,
                    final_rank: final_idx + 1,
                    source_ranks: mc.source_ranks,
                    weights,
                });
                results.push(u);
            }
        }

        let trace = SearchTrace {
            bank_id: bank_id.to_string(),
            query: query.to_string(),
            temporal_window: temp_window.map(|w| w.matched_phrase),
            elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
            arm_counts,
            hits,
            dead_end_intercepts,
            directives_applied: self.list_directives(bank_id).iter().filter(|d| d.enabled).count(),
            living_pages_loaded: self
                .list_living_pages(bank_id)
                .into_iter()
                .filter(|p| !p.content.trim().is_empty())
                .map(|p| p.title)
                .collect(),
        };

        (results, trace)
    }

    // ---- Observations ----

    pub fn upsert_observation(&self, obs: &MemoryObservation) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO memory_observations(
                id, bank_id, claim, proof_count, confidence, evidence_json, tags_json,
                last_mentioned_at, retracted_at, updated_at
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(id) DO UPDATE SET
                claim=excluded.claim, proof_count=excluded.proof_count, confidence=excluded.confidence,
                evidence_json=excluded.evidence_json, tags_json=excluded.tags_json,
                last_mentioned_at=excluded.last_mentioned_at, retracted_at=excluded.retracted_at,
                updated_at=excluded.updated_at",
            params![
                obs.id,
                obs.bank_id,
                obs.claim,
                obs.proof_count,
                obs.confidence,
                serde_json::to_string(&obs.evidence)?,
                serde_json::to_string(&obs.tags)?,
                obs.last_mentioned_at,
                obs.retracted_at,
                obs.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn list_observations(&self, bank_id: &str) -> Vec<MemoryObservation> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, bank_id, claim, proof_count, confidence, evidence_json, tags_json,
                    last_mentioned_at, retracted_at, updated_at
             FROM memory_observations WHERE bank_id = ?1 AND retracted_at IS NULL
             ORDER BY proof_count DESC, updated_at DESC LIMIT 80",
        ) else {
            return vec![];
        };
        stmt.query_map(params![bank_id], |r| {
            let ev_s: String = r.get(5)?;
            let tg_s: String = r.get(6)?;
            Ok(MemoryObservation {
                id: r.get(0)?,
                bank_id: r.get(1)?,
                claim: r.get(2)?,
                proof_count: r.get(3)?,
                confidence: r.get(4)?,
                evidence: serde_json::from_str(&ev_s).unwrap_or_default(),
                tags: serde_json::from_str(&tg_s).unwrap_or_default(),
                last_mentioned_at: r.get(7)?,
                retracted_at: r.get(8)?,
                updated_at: r.get(9)?,
            })
        })
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect()
    }

    pub fn reinforce_observation(&self, obs_id: &str, quote: EvidenceQuote) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let conn = self.lock_conn();
        let row: Option<(u32, f64, String)> = conn
            .query_row(
                "SELECT proof_count, confidence, evidence_json FROM memory_observations WHERE id = ?1",
                params![obs_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((pc, conf, ev_json)) = row {
            let mut evs: Vec<EvidenceQuote> = serde_json::from_str(&ev_json).unwrap_or_default();
            evs.push(quote.clone());
            if evs.len() > 10 {
                evs.drain(0..evs.len() - 10);
            }
            let next_conf = (conf + 0.04).clamp(0.10, 0.99);
            conn.execute(
                "UPDATE memory_observations
                 SET proof_count = ?2, confidence = ?3, evidence_json = ?4, last_mentioned_at = ?5, updated_at = ?6
                 WHERE id = ?1",
                params![obs_id, pc + 1, next_conf, serde_json::to_string(&evs)?, quote.mentioned_at, now],
            )?;
        }
        Ok(())
    }

    pub fn revise_observation_with_contradiction(
        &self,
        obs_id: &str,
        new_claim: &str,
        quote: EvidenceQuote,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let conn = self.lock_conn();
        let row: Option<(f64, String)> = conn
            .query_row(
                "SELECT confidence, evidence_json FROM memory_observations WHERE id = ?1",
                params![obs_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((conf, ev_json)) = row {
            let mut evs: Vec<EvidenceQuote> = serde_json::from_str(&ev_json).unwrap_or_default();
            evs.push(quote.clone());
            // Contradiction double-penalizes prior confidence and refines claim instead of silent wipe
            let next_conf = (conf - 0.16).clamp(0.35, 0.95);
            conn.execute(
                "UPDATE memory_observations
                 SET claim = ?2, confidence = ?3, evidence_json = ?4, last_mentioned_at = ?5, updated_at = ?6
                 WHERE id = ?1",
                params![
                    obs_id,
                    new_claim.chars().take(240).collect::<String>(),
                    next_conf,
                    serde_json::to_string(&evs)?,
                    quote.mentioned_at,
                    now
                ],
            )?;
        }
        Ok(())
    }

    // ---- Entities & First-Class Alias Merge (Fixes fragmented entities #3216) ----

    fn upsert_entity_and_link(
        &self,
        bank_id: &str,
        name: &str,
        label: &str,
        unit_id: &str,
    ) -> Result<String> {
        let trimmed = name.trim();
        let lower = trimmed.to_lowercase();
        let now = Utc::now().to_rfc3339();
        let conn = self.lock_conn();
        // Check alias map first so `rust-lang` resolves straight to canonical `Rust`
        let resolved: Option<String> = conn
            .query_row(
                "SELECT entity_id FROM memory_entity_aliases WHERE bank_id = ?1 AND alias_lower = ?2",
                params![bank_id, lower],
                |r| r.get(0),
            )
            .optional()?;
        let eid = if let Some(id) = resolved {
            conn.execute(
                "UPDATE memory_entities SET mention_count = mention_count + 1, updated_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
            id
        } else {
            let existing: Option<String> = conn
                .query_row(
                    "SELECT id FROM memory_entities WHERE bank_id = ?1 AND canonical_name = ?2",
                    params![bank_id, trimmed],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(id) = existing {
                conn.execute(
                    "UPDATE memory_entities SET mention_count = mention_count + 1, updated_at = ?2 WHERE id = ?1",
                    params![id, now],
                )?;
                id
            } else {
                let id = format!("ent_{}", &uuid::Uuid::new_v4().to_string()[..8]);
                conn.execute(
                    "INSERT INTO memory_entities(id, bank_id, canonical_name, label, mention_count, updated_at)
                     VALUES(?1, ?2, ?3, ?4, 1, ?5)",
                    params![id, bank_id, trimmed, label, now],
                )?;
                conn.execute(
                    "INSERT OR IGNORE INTO memory_entity_aliases(bank_id, alias_lower, entity_id) VALUES(?1, ?2, ?3)",
                    params![bank_id, lower, id],
                )?;
                id
            }
        };
        conn.execute(
            "INSERT OR IGNORE INTO memory_unit_entities(unit_id, entity_id) VALUES(?1, ?2)",
            params![unit_id, eid],
        )?;
        Ok(eid)
    }

    pub fn list_entities(&self, bank_id: &str) -> Vec<MemoryEntity> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, bank_id, canonical_name, label, mention_count FROM memory_entities
             WHERE bank_id = ?1 ORDER BY mention_count DESC LIMIT 80",
        ) else {
            return vec![];
        };
        let mut ents: Vec<MemoryEntity> = stmt
            .query_map(params![bank_id], |r| {
                Ok(MemoryEntity {
                    id: r.get(0)?,
                    bank_id: r.get(1)?,
                    canonical_name: r.get(2)?,
                    label: r.get(3)?,
                    aliases: Vec::new(),
                    mention_count: r.get(4)?,
                })
            })
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        for e in &mut ents {
            if let Ok(mut asmt) = conn.prepare(
                "SELECT alias_lower FROM memory_entity_aliases WHERE entity_id = ?1",
            ) {
                e.aliases = asmt
                    .query_map(params![e.id], |r| r.get::<_, String>(0))
                    .ok()
                    .into_iter()
                    .flatten()
                    .flatten()
                    .collect();
            }
        }
        ents
    }

    /// Merges `source_entity_id` into `target_entity_id`, migrating aliases & unit postings cleanly!
    pub fn merge_entities(
        &self,
        bank_id: &str,
        source_entity_id: &str,
        target_entity_id: &str,
    ) -> Result<()> {
        if source_entity_id == target_entity_id {
            return Ok(());
        }
        self.ensure_bank_writable(bank_id)?;
        let now = Utc::now().to_rfc3339();
        let conn = self.lock_conn();
        let src_name: Option<String> = conn
            .query_row(
                "SELECT canonical_name FROM memory_entities WHERE id = ?1 AND bank_id = ?2",
                params![source_entity_id, bank_id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(sn) = src_name {
            conn.execute(
                "INSERT OR REPLACE INTO memory_entity_aliases(bank_id, alias_lower, entity_id) VALUES(?1, ?2, ?3)",
                params![bank_id, sn.to_lowercase(), target_entity_id],
            )?;
        }
        conn.execute(
            "UPDATE memory_entity_aliases SET entity_id = ?1 WHERE entity_id = ?2 AND bank_id = ?3",
            params![target_entity_id, source_entity_id, bank_id],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO memory_unit_entities(unit_id, entity_id)
             SELECT unit_id, ?1 FROM memory_unit_entities WHERE entity_id = ?2",
            params![target_entity_id, source_entity_id],
        )?;
        conn.execute(
            "DELETE FROM memory_unit_entities WHERE entity_id = ?1",
            params![source_entity_id],
        )?;
        conn.execute("DELETE FROM memory_entities WHERE id = ?1", params![source_entity_id])?;
        let new_cnt: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM memory_unit_entities WHERE entity_id = ?1",
                params![target_entity_id],
                |r| r.get(0),
            )
            .unwrap_or(1);
        conn.execute(
            "UPDATE memory_entities SET mention_count = ?2, updated_at = ?3 WHERE id = ?1",
            params![target_entity_id, new_cnt.max(1), now],
        )?;
        Ok(())
    }

    // ---- Hard Directives ----

    pub fn upsert_directive(&self, d: &BankDirective) -> Result<()> {
        self.ensure_bank_writable(&d.bank_id)?;
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO bank_directives(id, bank_id, priority, enabled, json, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET priority=excluded.priority, enabled=excluded.enabled, json=excluded.json",
            params![
                d.id,
                d.bank_id,
                d.priority,
                if d.enabled { 1 } else { 0 },
                serde_json::to_string(d)?,
                d.created_at
            ],
        )?;
        Ok(())
    }

    pub fn list_directives(&self, bank_id: &str) -> Vec<BankDirective> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT json FROM bank_directives WHERE bank_id = ?1 ORDER BY priority DESC, created_at ASC",
        ) else {
            return vec![];
        };
        stmt.query_map(params![bank_id], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn delete_directive(&self, id: &str) -> Result<()> {
        let bank_id: Option<String> = {
            let conn = self.lock_conn();
            conn.query_row(
                "SELECT bank_id FROM bank_directives WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?
        };
        if let Some(bid) = bank_id {
            self.ensure_bank_writable(&bid)?;
        }
        let conn = self.lock_conn();
        conn.execute("DELETE FROM bank_directives WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---- Living Pages + Refresh History ----

    pub fn upsert_living_page(
        &self,
        page: &LivingPage,
        prev_snapshot: Option<(&str, &str)>,
    ) -> Result<()> {
        let conn = self.lock_conn();
        if let Some((prev_content, note)) = prev_snapshot {
            let _ = conn.execute(
                "INSERT INTO living_page_history(page_id, version, previous_content, change_note, changed_at)
                 VALUES(?1, ?2, ?3, ?4, ?5)",
                params![page.id, page.version.saturating_sub(1), prev_content, note, page.updated_at],
            );
        }
        conn.execute(
            "INSERT INTO living_pages(id, bank_id, slug, json, updated_at)
             VALUES(?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(bank_id, slug) DO UPDATE SET json=excluded.json, updated_at=excluded.updated_at",
            params![page.id, page.bank_id, page.slug, serde_json::to_string(page)?, page.updated_at],
        )?;
        Ok(())
    }

    pub fn list_living_pages(&self, bank_id: &str) -> Vec<LivingPage> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT json FROM living_pages WHERE bank_id = ?1 ORDER BY slug ASC",
        ) else {
            return vec![];
        };
        stmt.query_map(params![bank_id], |r| r.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }

    pub fn list_living_page_history(&self, page_id: &str) -> Vec<LivingPageRevision> {
        let conn = self.lock_conn();
        let Ok(mut stmt) = conn.prepare(
            "SELECT id, page_id, version, previous_content, change_note, changed_at
             FROM living_page_history WHERE page_id = ?1 ORDER BY id DESC LIMIT 20",
        ) else {
            return vec![];
        };
        stmt.query_map(params![page_id], |r| {
            Ok(LivingPageRevision {
                id: r.get(0)?,
                page_id: r.get(1)?,
                version: r.get(2)?,
                previous_content: r.get(3)?,
                change_note: r.get(4)?,
                changed_at: r.get(5)?,
            })
        })
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect()
    }

    /// Deterministically refreshes all Living Pages in a bank within hard `max_tokens` budgets.
    pub fn refresh_living_pages(&self, bank_id: &str, note: &str) -> Result<usize> {
        self.ensure_bank_writable(bank_id)?;
        let units = self.list_memory_units(bank_id, 200);
        let obs = self.list_observations(bank_id);
        let pages = self.list_living_pages(bank_id);
        let mut refreshed = 0usize;
        for mut page in pages {
            let prev = page.content.clone();
            let (body, grounded, _trunc) = synthesize_living_page_content(&page, &units, &obs);
            if body != prev {
                page.content = body;
                page.based_on = grounded;
                page.version += 1;
                page.updated_at = Utc::now().to_rfc3339();
                self.upsert_living_page(&page, Some((&prev, note)))?;
                refreshed += 1;
            }
        }
        Ok(refreshed)
    }

    // ---- Worktree Branch Memory Merge-Back & Discarded Dead-End Archive ----

    /// Promotes verified branch-scoped memories (`branch:<name>`) into `scope:main` upon PR/Cockpit approval!
    pub fn merge_branch_memories_to_main(&self, bank_id: &str, branch_tag: &str) -> Result<usize> {
        self.ensure_bank_writable(bank_id)?;
        let units = self.list_memory_units(bank_id, 300);
        let now = Utc::now().to_rfc3339();
        let mut promoted = 0usize;
        let conn = self.lock_conn();
        for mut u in units {
            if u.tags.iter().any(|t| t == branch_tag) && !u.tags.iter().any(|t| t == "scope:main") {
                u.tags.push("scope:main".to_string());
                conn.execute(
                    "UPDATE memory_units SET tags_json = ?2, updated_at = ?3 WHERE id = ?1",
                    params![u.id, serde_json::to_string(&u.tags)?, now],
                )?;
                promoted += 1;
            }
        }
        Ok(promoted)
    }

    /// Converts discarded experimental branch findings into `DeadEnd` tombstones with causal link.
    pub fn archive_branch_as_dead_end(
        &self,
        bank_id: &str,
        branch_name: &str,
        reason: &str,
    ) -> Result<()> {
        let _ = self.retain_memory_unit(
            bank_id,
            MemoryFactType::DeadEnd,
            &format!("废弃探索分支「{}」：{}", branch_name, reason),
            "worktree_discard",
            vec!["scope:main".to_string(), format!("branch:{}", branch_name)],
            None,
            None,
            None,
            None,
            None,
            None,
            &MemoryDefensePolicy::default(),
            None,
        );
        Ok(())
    }

    // ---- Portable `.xyzbrain` Export / Import / Clone (Credential-Stripped!) ----

    pub fn export_xyzbrain(&self, bank_id: &str) -> Result<XyzBrainBundle> {
        let bank = self
            .get_memory_bank(bank_id)
            .ok_or_else(|| anyhow::anyhow!("未找到记忆库 '{}'", bank_id))?;
        let bundle = XyzBrainBundle {
            schema_version: XYZBRAIN_SCHEMA_VERSION,
            exported_at: Utc::now().to_rfc3339(),
            bank,
            directives: self.list_directives(bank_id),
            living_pages: self.list_living_pages(bank_id),
            observations: self.list_observations(bank_id),
            entities: self.list_entities(bank_id),
        };
        Ok(bundle.sanitized())
    }

    pub fn import_xyzbrain(
        &self,
        bundle: &XyzBrainBundle,
        target_bank_id: Option<&str>,
    ) -> Result<MemoryBankMeta> {
        let safe = bundle.clone().sanitized();
        let new_bank_id = target_bank_id
            .map(|s| s.to_string())
            .unwrap_or_else(|| safe.bank.bank_id.clone());
        let now = Utc::now().to_rfc3339();
        let mut meta = safe.bank;
        meta.bank_id = new_bank_id.clone();
        meta.generation_id = format!("gen_{}", &uuid::Uuid::new_v4().to_string()[..8]);
        meta.updated_at = now.clone();
        let final_read_only = meta.read_only;
        {
            let conn = self.lock_conn();
            conn.execute(
                "INSERT INTO memory_banks(bank_id, generation_id, read_only, json, updated_at)
                 VALUES(?1, ?2, 0, ?3, ?4)
                 ON CONFLICT(bank_id) DO UPDATE SET generation_id=excluded.generation_id, read_only=0, json=excluded.json, updated_at=excluded.updated_at",
                params![
                    meta.bank_id,
                    meta.generation_id,
                    serde_json::to_string(&meta)?,
                    now
                ],
            )?;
        }
        for mut d in safe.directives {
            d.bank_id = new_bank_id.clone();
            d.id = format!("dir_{}", &uuid::Uuid::new_v4().to_string()[..8]);
            self.upsert_directive(&d)?;
        }
        for mut p in safe.living_pages {
            p.bank_id = new_bank_id.clone();
            p.id = format!("page_{}_{}", new_bank_id.replace(':', "_"), p.slug);
            self.upsert_living_page(&p, None)?;
        }
        for mut o in safe.observations {
            o.bank_id = new_bank_id.clone();
            o.id = format!("obs_{}", &uuid::Uuid::new_v4().to_string()[..10]);
            self.upsert_observation(&o)?;
        }
        // Also restore exported canonical entities + aliases (previously dropped on `.xyzbrain` import!)
        {
            let conn = self.lock_conn();
            for e in safe.entities {
                let eid = format!("ent_{}", &uuid::Uuid::new_v4().to_string()[..8]);
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO memory_entities(id, bank_id, canonical_name, label, mention_count, updated_at)
                     VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
                    params![eid, new_bank_id, e.canonical_name, e.label, e.mention_count.max(1), now],
                );
                let real_eid: String = conn
                    .query_row(
                        "SELECT id FROM memory_entities WHERE bank_id = ?1 AND canonical_name = ?2",
                        params![new_bank_id, e.canonical_name],
                        |r| r.get(0),
                    )
                    .unwrap_or(eid);
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO memory_entity_aliases(bank_id, alias_lower, entity_id) VALUES(?1, ?2, ?3)",
                    params![new_bank_id, e.canonical_name.to_lowercase(), real_eid],
                );
                for alias in e.aliases {
                    let al = alias.trim().to_lowercase();
                    if !al.is_empty() {
                        let _ = conn.execute(
                            "INSERT OR IGNORE INTO memory_entity_aliases(bank_id, alias_lower, entity_id) VALUES(?1, ?2, ?3)",
                            params![new_bank_id, al, real_eid],
                        );
                    }
                }
            }
            if final_read_only {
                let _ = conn.execute(
                    "UPDATE memory_banks SET read_only = 1 WHERE bank_id = ?1",
                    params![new_bank_id],
                );
            }
        }
        Ok(meta)
    }

    // ---- v3.2 Hybrid Review Sessions (Immutable Snapshots for Resume & 4-Quadrant Compare) ----

    pub fn save_review_session(
        &self,
        snap: &crate::hybrid_review::ReviewSessionSnapshot,
    ) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "INSERT INTO review_sessions(id, workspace, rule_sha, json, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![
                snap.id,
                snap.workspace,
                snap.rule_config_sha256,
                serde_json::to_string(snap)?,
                snap.created_at
            ],
        )?;
        Ok(())
    }

    pub fn list_review_sessions(
        &self,
        workspace: Option<&str>,
        limit: usize,
    ) -> Vec<crate::hybrid_review::ReviewSessionSnapshot> {
        let conn = self.lock_conn();
        let rows: Vec<String> = if let Some(ws) = workspace {
            let Ok(mut stmt) = conn.prepare(
                "SELECT json FROM review_sessions WHERE workspace = ?1 ORDER BY created_at DESC LIMIT ?2",
            ) else {
                return vec![];
            };
            stmt.query_map(params![ws, limit as i64], |r| r.get(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        } else {
            let Ok(mut stmt) = conn.prepare(
                "SELECT json FROM review_sessions ORDER BY created_at DESC LIMIT ?1",
            ) else {
                return vec![];
            };
            stmt.query_map(params![limit as i64], |r| r.get(0))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .collect()
        };
        rows.into_iter()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect()
    }
}
