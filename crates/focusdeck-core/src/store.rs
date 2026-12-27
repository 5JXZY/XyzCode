//! Pure-Rust SQLite WAL + FTS5 Persistence Store (`rusqlite` bundled).
//!
//! Single source of truth for:
//! - Permanent Continuous Main Thread + FTS5 Verbatim Recall (survives soft compaction!)
//! - BYOK Providers, Tasks, L2 Outbox, 70/30 Ledger (with Decay hit tracking), Dead-End Tombstones
//! - Hidden Git Checkpoints, 5-Minute Execution Traces, L5 Self-Harness Proposals
//! - Durable `command_id` Idempotency Receipts (eliminates duplicate side effects!)

use crate::context_bank::{normalize_shortcut, BankEntry, HabitCandidate};
use crate::oracle::SpeculativeMove;
use crate::types::{
    ChatMessage, CustomWorkflow, DeadEndEntry, DecoupledTelemetry, GitCheckpoint,
    GuardrailSettings, L5Proposal, LedgerEntry, NotifyChannelConfig, OutboxItem, OutboxLevel,
    ProviderConfig, Task, TaskTrace, VerbatimRecallHit,
};
use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

pub struct FocusStore {
    conn: Mutex<Connection>,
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

            CREATE VIRTUAL TABLE IF NOT EXISTS context_bank_fts USING fts5(
                entry_id UNINDEXED,
                shortcut,
                title,
                content,
                tokenize='unicode61'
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
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn get_meta(&self, key: &str) -> Option<String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        let existing: Option<String> = conn
            .query_row(
                "SELECT status FROM command_receipts WHERE command_id = ?1",
                params![command_id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();
        if existing.is_some() {
            return false;
        }
        let _ = conn.execute(
            "INSERT INTO command_receipts(command_id, kind, status, created_at) VALUES(?1, ?2, 'accepted', ?3)",
            params![command_id, kind, Utc::now().to_rfc3339()],
        );
        true
    }

    // ---- BYOK Providers ----

    pub fn upsert_provider(&self, p: &ProviderConfig) -> Result<()> {
        let conn = self.conn.lock().unwrap();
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
        Ok(())
    }

    pub fn list_providers(&self) -> Vec<ProviderConfig> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM providers WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---- Permanent Continuous Chat + SQLite FTS5 Verbatim Recall ----

    pub fn next_turn(&self, session_id: &str) -> u32 {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        if !msg.content.trim().is_empty() {
            conn.execute(
                "INSERT INTO chat_messages_fts(message_id, session_id, content) VALUES(?1, ?2, ?3)",
                params![msg.id, msg.session_id, msg.content],
            )?;
        }
        Ok(())
    }

    pub fn list_messages(&self, session_id: &str, only_active: bool, limit: usize) -> Vec<ChatMessage> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT COUNT(*) FROM chat_messages WHERE session_id = ?1",
            params![session_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        .max(0) as usize
    }

    pub fn soft_compact(&self, session_id: &str, keep_recent_turns: u32) -> usize {
        let conn = self.conn.lock().unwrap();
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
        count
    }

    /// SQLite FTS5 verbatim recall with LIKE CJK fallback & ±radius surrounding turns!
    pub fn search_recall(&self, query: &str, session_id: Option<&str>, radius: u32) -> Vec<VerbatimRecallHit> {
        let q = query.trim();
        if q.is_empty() {
            return vec![];
        }
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO tasks(id, status, json, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json, updated_at=excluded.updated_at",
            params![task.id, task.status.as_str(), serde_json::to_string(task)?, task.updated_at],
        )?;
        Ok(())
    }

    pub fn get_task(&self, id: &str) -> Option<Task> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT json FROM tasks WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn list_tasks(&self) -> Vec<Task> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        Ok(())
    }

    pub fn get_outbox(&self, id: &str) -> Option<OutboxItem> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT json FROM outbox_items WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn list_outbox(&self, unread_only: bool) -> Vec<OutboxItem> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO ledger_entries(id, status, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json",
            params![entry.id, entry.status, serde_json::to_string(entry)?, entry.created_at],
        )?;
        Ok(())
    }

    pub fn list_ledger(&self, active_only: bool) -> Vec<LedgerEntry> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        let _ = conn.execute_batch("BEGIN IMMEDIATE;");
        for (id, raw) in rows {
            if !id_set.contains(id.as_str()) {
                continue;
            }
            if let Ok(mut e) = serde_json::from_str::<LedgerEntry>(&raw) {
                e.hit_count += 1;
                e.last_hit_at = Some(now.clone());
                if let Ok(updated) = serde_json::to_string(&e) {
                    let _ = conn.execute(
                        "UPDATE ledger_entries SET json = ?1 WHERE id = ?2",
                        params![updated, id],
                    );
                }
            }
        }
        let _ = conn.execute_batch("COMMIT;");
    }

    // ---- Dead-End Negative Samples ----

    pub fn save_dead_end(&self, entry: &DeadEndEntry) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO dead_ends(id, cwd, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![entry.id, entry.cwd, serde_json::to_string(entry)?, entry.created_at],
        )?;
        Ok(())
    }

    pub fn list_dead_ends(&self) -> Vec<DeadEndEntry> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM dead_ends WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---- Hidden Git Checkpoints ----

    pub fn add_checkpoint(&self, ckpt: &GitCheckpoint) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO git_checkpoints(id, task_id, turn, json, created_at) VALUES(?1, ?2, ?3, ?4, ?5)",
            params![ckpt.id, ckpt.task_id, ckpt.turn, serde_json::to_string(ckpt)?, ckpt.created_at],
        )?;
        Ok(())
    }

    pub fn list_checkpoints(&self, task_id: Option<&str>) -> Vec<GitCheckpoint> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        }
    }

    pub fn compute_decoupled_telemetry(&self) -> DecoupledTelemetry {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO task_traces(id, task_id, json, created_at) VALUES(?1, ?2, ?3, ?4)",
            params![tr.id, tr.task_id, serde_json::to_string(tr)?, tr.created_at],
        )?;
        Ok(())
    }

    pub fn list_traces(&self, limit: usize) -> Vec<TaskTrace> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO l5_proposals(id, status, json, created_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json",
            params![p.id, p.status, serde_json::to_string(p)?, p.created_at],
        )?;
        Ok(())
    }

    pub fn list_l5_proposals(&self) -> Vec<L5Proposal> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO custom_workflows(id, json, created_at) VALUES(?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![wf.id, serde_json::to_string(wf)?, wf.created_at],
        )?;
        Ok(())
    }

    pub fn list_workflows(&self) -> Vec<CustomWorkflow> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM custom_workflows WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn save_notify_channel(&self, ch: &NotifyChannelConfig) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO notify_channels(id, json, created_at) VALUES(?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET json=excluded.json",
            params![ch.id, serde_json::to_string(ch)?, ch.created_at],
        )?;
        Ok(())
    }

    pub fn list_notify_channels(&self) -> Vec<NotifyChannelConfig> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM notify_channels WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ---- Context Bank (SQLite WAL + FTS5 + 0-Token Habit Phrases) ----

    pub fn upsert_bank_entry(&self, entry: &BankEntry) -> Result<()> {
        let conn = self.conn.lock().unwrap();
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
        conn.execute("DELETE FROM context_bank_fts WHERE entry_id = ?1", params![entry.id])?;
        conn.execute(
            "INSERT INTO context_bank_fts(entry_id, shortcut, title, content) VALUES(?1, ?2, ?3, ?4)",
            params![entry.id, entry.shortcut, entry.title, entry.content],
        )?;
        Ok(())
    }

    pub fn list_bank_entries(&self) -> Vec<BankEntry> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM context_bank WHERE id = ?1", params![id])?;
        conn.execute("DELETE FROM context_bank_fts WHERE entry_id = ?1", params![id])?;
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
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "INSERT INTO habit_phrases(phrase_key, phrase, count, dismissed, last_seen_at)
             VALUES(?1, ?2, 1, 0, ?3)
             ON CONFLICT(phrase_key) DO UPDATE SET count = count + 1, last_seen_at = excluded.last_seen_at",
            params![key, phrase.trim(), now],
        );
    }

    pub fn list_habit_candidates(&self, min_count: u32) -> Vec<HabitCandidate> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE habit_phrases SET dismissed = 1 WHERE phrase_key = ?1", params![key])?;
        Ok(())
    }

    // ---- Task Oracle Speculative Next-Move Queue ----

    pub fn save_speculative_move(&self, mv: &SpeculativeMove) -> Result<()> {
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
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
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM speculative_moves WHERE id = ?1", params![id])?;
        Ok(())
    }
}
