//! Hermes Agent session history, read directly from `$HERMES_HOME/state.db`.
//!
//! Hermes keeps every conversation (CLI, TUI, Desktop, gateway platforms) in a
//! single SQLite database: `sessions` holds the per-session metadata and
//! counters, `messages` holds the transcript rows. The gateway is the only
//! writer, so DroidGear opens the file **read-only** and never touches it —
//! there is no delete/rename surface here on purpose, `hermes sessions` owns
//! those mutations.
//!
//! Note: older Hermes versions wrote `$HERMES_HOME/sessions/*.jsonl`; those
//! files are *not* read here. Only the canonical SQLite store is surfaced, so
//! the list never mixes two generations of the same conversation.
//!
//! Open strategy: read-only first. A WAL database that still needs recovery
//! cannot be opened read-only (SQLite would have to write the `-shm` index), so
//! a failed open falls back to copying `state.db` plus its `-wal`/`-shm`
//! sidecars into a temp directory and reading that snapshot. The copy is
//! throwaway; the live store stays untouched either way.

use crate::{
    hermes,
    session_cache::{sqlite_db_fingerprint, BoundedLru, FileFingerprint, SessionListPage},
    sessions::{ContentBlock, SessionUsageBreakdown, TokenUsage},
};
use rusqlite::{Connection, OpenFlags, Row};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

type HermesDbFp = (Option<FileFingerprint>, Option<FileFingerprint>);
type HermesListCache = BoundedLru<(PathBuf, HermesDbFp), Vec<HermesSessionSummary>>;
type HermesDetailCache = BoundedLru<(PathBuf, String, HermesDbFp), HermesSessionDetail>;

fn hermes_list_cache() -> &'static HermesListCache {
    static CACHE: OnceLock<HermesListCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(4))
}

fn hermes_detail_cache() -> &'static HermesDetailCache {
    static CACHE: OnceLock<HermesDetailCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(32))
}

/// Token accounting for one session, mirroring the other session readers so
/// the GUI/TUI token widgets work unchanged.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HermesTokenUsage {
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub cache_read_tokens: f64,
    pub cache_creation_tokens: f64,
    pub reasoning_tokens: f64,
    pub total_tokens: f64,
    pub cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HermesSessionSummary {
    pub id: String,
    pub title: String,
    /// Where the conversation came from (`cli`, `desktop`, `tui`, `local`,
    /// `weixin`, `kanban`, …).
    pub source: String,
    pub model: String,
    pub model_provider: String,
    /// The session's working directory, used as the project label.
    pub project: String,
    /// Start of the conversation, milliseconds since the Unix epoch.
    pub started_at: f64,
    /// Last activity (falls back to the start), milliseconds.
    pub modified_at: f64,
    pub message_count: u32,
    pub tool_call_count: u32,
    pub token_usage: HermesTokenUsage,
    pub pinned: bool,
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<String>,
    pub profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HermesSessionMessage {
    pub id: String,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    pub content: Vec<ContentBlock>,
    /// Message timestamp (RFC 3339), matching the other session readers.
    pub timestamp: String,
    /// False for rows Hermes compacted or deactivated (kept for context).
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HermesSessionDetail {
    pub summary: HermesSessionSummary,
    pub messages: Vec<HermesSessionMessage>,
    /// Per-task usage from `session_model_usage`. Hermes books the main turn
    /// under `task = ""` and everything it runs on the side (approval,
    /// title/vision generation, background review, compression) under its own
    /// task, so these rows explain why the session total can exceed the
    /// transcript's usage. See [`crate::sessions::SessionUsageBreakdown`].
    pub usage_breakdown: Vec<SessionUsageBreakdown>,
}

/// Longest title derived from the first user message.
const TITLE_LIMIT: usize = 60;
/// Longest tool-call argument excerpt kept in a transcript line.
const TOOL_ARGS_LIMIT: usize = 120;

/// `state.db` path for an explicit home directory (tests and custom paths).
pub fn hermes_state_db_path_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(hermes::hermes_home_dir_for_home(home_dir)?.join("state.db"))
}

/// `state.db` path for the current user (WSL-aware on Windows).
pub fn hermes_state_db_path() -> Result<PathBuf, String> {
    Ok(hermes::hermes_home_dir()?.join("state.db"))
}

/// A read-only connection plus the snapshot directory that backs it, when the
/// live database could not be opened directly.
struct StateDb {
    conn: Connection,
    _snapshot: Option<tempfile::TempDir>,
}

fn open_read_only(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(2000))?;
    // Force a read of the header + schema so a WAL store that needs recovery
    // fails here (and we fall back to the snapshot) instead of mid-query.
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
    Ok(conn)
}

fn open_snapshot(path: &Path) -> Result<StateDb, String> {
    let dir = tempfile::tempdir().map_err(|e| format!("Failed to create temp dir: {e}"))?;
    let target = dir.path().join("state.db");
    fs::copy(path, &target).map_err(|e| format!("Failed to copy Hermes state database: {e}"))?;
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", path.to_string_lossy()));
        if sidecar.is_file() {
            let copy = PathBuf::from(format!("{}{suffix}", target.to_string_lossy()));
            fs::copy(&sidecar, &copy)
                .map_err(|e| format!("Failed to copy Hermes state database sidecar: {e}"))?;
        }
    }
    let conn = Connection::open(&target)
        .map_err(|e| format!("Failed to open Hermes state database snapshot: {e}"))?;
    conn.busy_timeout(Duration::from_millis(2000))
        .map_err(|e| format!("Failed to set database busy timeout: {e}"))?;
    Ok(StateDb {
        conn,
        _snapshot: Some(dir),
    })
}

fn open_state_db(path: &Path) -> Result<StateDb, String> {
    match open_read_only(path) {
        Ok(conn) => Ok(StateDb {
            conn,
            _snapshot: None,
        }),
        Err(error) => {
            log::warn!(
                "Hermes state database could not be opened read-only ({error}); reading a snapshot"
            );
            open_snapshot(path)
        }
    }
}

fn has_table(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
        rusqlite::params![name],
        |_| Ok(true),
    )
    .unwrap_or(false)
}

fn title_from_text(text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut title: String = normalized.chars().take(TITLE_LIMIT).collect();
    if normalized.chars().count() > TITLE_LIMIT {
        title.push('…');
    }
    title
}

fn sanitize_count(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

impl HermesTokenUsage {
    pub fn to_token_usage(&self) -> crate::sessions::TokenUsage {
        crate::sessions::TokenUsage {
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            cache_creation_tokens: self.cache_creation_tokens,
            cache_read_tokens: self.cache_read_tokens,
            thinking_tokens: self.reasoning_tokens,
        }
    }
}

fn epoch_ms_to_rfc3339(ms: f64) -> String {
    chrono::DateTime::from_timestamp_millis(ms.round() as i64)
        .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn epoch_secs_to_ms(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value * 1000.0
    } else {
        0.0
    }
}

/// Column list shared by the list and detail queries. The trailing expression
/// resolves the display title: stored title, then the desktop display name,
/// then the first user message Hermes recorded.
const SUMMARY_SELECT: &str = r"
SELECT
    s.id,
    s.source,
    s.model,
    s.billing_provider,
    s.cwd,
    s.started_at,
    s.last_activity_at,
    s.message_count,
    s.tool_call_count,
    s.input_tokens,
    s.output_tokens,
    s.cache_read_tokens,
    s.cache_write_tokens,
    s.reasoning_tokens,
    s.estimated_cost_usd,
    s.pinned,
    s.archived,
    s.parent_session_id,
    s.profile_name,
    COALESCE(
        NULLIF(TRIM(s.title), ''),
        NULLIF(TRIM(s.display_name), ''),
        (
            SELECT m.content FROM messages m
            WHERE m.session_id = s.id
              AND m.role = 'user'
              AND TRIM(COALESCE(m.content, '')) <> ''
            ORDER BY m.id
            LIMIT 1
        )
    ) AS resolved_title
FROM sessions s
";

fn summary_from_row(row: &Row<'_>) -> rusqlite::Result<HermesSessionSummary> {
    let started_at: f64 = row.get::<_, Option<f64>>(5)?.unwrap_or(0.0);
    let last_activity: Option<f64> = row.get(6)?;
    let input_tokens = sanitize_count(row.get::<_, Option<f64>>(9)?.unwrap_or(0.0));
    let output_tokens = sanitize_count(row.get::<_, Option<f64>>(10)?.unwrap_or(0.0));
    let cache_read_tokens = sanitize_count(row.get::<_, Option<f64>>(11)?.unwrap_or(0.0));
    let cache_write_tokens = sanitize_count(row.get::<_, Option<f64>>(12)?.unwrap_or(0.0));
    let reasoning_tokens = sanitize_count(row.get::<_, Option<f64>>(13)?.unwrap_or(0.0));
    let cost = sanitize_count(row.get::<_, Option<f64>>(14)?.unwrap_or(0.0));
    let raw_title: Option<String> = row.get(19)?;
    let title = raw_title
        .as_deref()
        .map(title_from_text)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Untitled session".to_string());

    Ok(HermesSessionSummary {
        id: row.get(0)?,
        title,
        source: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
        model: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
        model_provider: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        project: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        started_at: epoch_secs_to_ms(started_at),
        modified_at: epoch_secs_to_ms(last_activity.unwrap_or(started_at)),
        message_count: row.get::<_, Option<i64>>(7)?.unwrap_or(0).max(0) as u32,
        tool_call_count: row.get::<_, Option<i64>>(8)?.unwrap_or(0).max(0) as u32,
        token_usage: HermesTokenUsage {
            input_tokens,
            output_tokens,
            cache_read_tokens,
            cache_creation_tokens: cache_write_tokens,
            reasoning_tokens,
            total_tokens: input_tokens + output_tokens + cache_read_tokens + cache_write_tokens,
            cost,
        },
        pinned: row.get::<_, Option<i64>>(15)?.unwrap_or(0) != 0,
        archived: row.get::<_, Option<i64>>(16)?.unwrap_or(0) != 0,
        parent_session_id: row.get(17)?,
        profile: row.get::<_, Option<String>>(18)?.unwrap_or_default(),
    })
}

fn query_summaries(
    conn: &Connection,
    filter: &str,
    params: &[&dyn rusqlite::ToSql],
) -> Result<Vec<HermesSessionSummary>, String> {
    let sql = format!("{SUMMARY_SELECT} {filter}");
    let mut statement = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to read Hermes sessions: {e}"))?;
    let rows = statement
        .query_map(params, summary_from_row)
        .map_err(|e| format!("Failed to read Hermes sessions: {e}"))?;
    let mut sessions = Vec::new();
    for row in rows {
        let session = row.map_err(|e| format!("Failed to read Hermes session: {e}"))?;
        sessions.push(session);
    }
    Ok(sessions)
}

fn read_summaries(conn: &Connection) -> Result<Vec<HermesSessionSummary>, String> {
    if !has_table(conn, "sessions") {
        return Ok(Vec::new());
    }
    query_summaries(
        conn,
        "WHERE COALESCE(s.hidden, 0) = 0 \
         ORDER BY COALESCE(s.last_activity_at, s.started_at) DESC, s.id",
        &[],
    )
}

fn read_summary(conn: &Connection, id: &str) -> Result<HermesSessionSummary, String> {
    if !has_table(conn, "sessions") {
        return Err("Hermes state database has no sessions table".to_string());
    }
    let mut sessions = query_summaries(conn, "WHERE s.id = ?1", &[&id])?;
    sessions
        .pop()
        .ok_or_else(|| "Hermes session not found".to_string())
}

fn parse_tool_calls(raw: &str) -> Vec<ContentBlock> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(calls) = value.as_array() else {
        return Vec::new();
    };
    calls
        .iter()
        .map(|call| {
            let name = call["function"]["name"]
                .as_str()
                .or_else(|| call["name"].as_str())
                .unwrap_or("tool");
            let arguments = call["function"]["arguments"]
                .as_str()
                .or_else(|| call["arguments"].as_str())
                .unwrap_or("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let excerpt: String = arguments.chars().take(TOOL_ARGS_LIMIT).collect();
            let summary = if excerpt.is_empty() {
                name.to_string()
            } else {
                format!("{name}: {excerpt}")
            };
            ContentBlock {
                content_type: "toolCall".to_string(),
                text: Some(summary),
                thinking: None,
            }
        })
        .collect()
}

fn text_block(text: &str) -> ContentBlock {
    ContentBlock {
        content_type: "text".to_string(),
        text: Some(text.to_string()),
        thinking: None,
    }
}

fn message_blocks(
    role: &str,
    content: Option<&str>,
    reasoning: Option<&str>,
    tool_calls: Option<&str>,
) -> Vec<ContentBlock> {
    let mut blocks = Vec::new();
    if role == "assistant" {
        if let Some(reasoning) = reasoning.map(str::trim).filter(|v| !v.is_empty()) {
            blocks.push(ContentBlock {
                content_type: "thinking".to_string(),
                text: None,
                thinking: Some(reasoning.to_string()),
            });
        }
    }
    if let Some(content) = content.map(str::trim).filter(|v| !v.is_empty()) {
        blocks.push(text_block(content));
    }
    if let Some(tool_calls) = tool_calls {
        blocks.extend(parse_tool_calls(tool_calls));
    }
    blocks
}

fn read_messages(conn: &Connection, session_id: &str) -> Result<Vec<HermesSessionMessage>, String> {
    if !has_table(conn, "messages") {
        return Ok(Vec::new());
    }
    // `display_kind = 'hidden'` marks rows Hermes replaced in the transcript
    // (interrupted turns, internal notices); they stay in the table only for
    // model context.
    let mut statement = conn
        .prepare(
            "SELECT id, message_uid, role, content, reasoning, reasoning_content, \
                    tool_calls, tool_name, timestamp, active, compacted, display_kind \
             FROM messages \
             WHERE session_id = ?1 AND COALESCE(display_kind, '') <> 'hidden' \
             ORDER BY id",
        )
        .map_err(|e| format!("Failed to read Hermes messages: {e}"))?;
    let rows = statement
        .query_map([session_id], |row| {
            let row_id: i64 = row.get(0)?;
            let uid: Option<String> = row.get(1)?;
            let role: String = row.get::<_, Option<String>>(2)?.unwrap_or_default();
            let content: Option<String> = row.get(3)?;
            let reasoning: Option<String> = row.get(4)?;
            let reasoning_content: Option<String> = row.get(5)?;
            let tool_calls: Option<String> = row.get(6)?;
            let tool_name: Option<String> = row.get(7)?;
            let timestamp: Option<f64> = row.get(8)?;
            let active: i64 = row.get::<_, Option<i64>>(9)?.unwrap_or(1);
            let compacted: i64 = row.get::<_, Option<i64>>(10)?.unwrap_or(0);
            Ok((
                row_id,
                uid,
                role,
                content,
                reasoning,
                reasoning_content,
                tool_calls,
                tool_name,
                timestamp,
                active,
                compacted,
            ))
        })
        .map_err(|e| format!("Failed to read Hermes messages: {e}"))?;

    let mut messages = Vec::new();
    for row in rows {
        let (
            row_id,
            uid,
            role,
            content,
            reasoning,
            reasoning_content,
            tool_calls,
            tool_name,
            timestamp,
            active,
            compacted,
        ) = row.map_err(|e| format!("Failed to read Hermes message: {e}"))?;
        if role == "session_meta" {
            continue;
        }
        let reasoning = reasoning
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .or(reasoning_content.as_deref());
        let blocks = message_blocks(&role, content.as_deref(), reasoning, tool_calls.as_deref());
        if blocks.is_empty() {
            continue;
        }
        messages.push(HermesSessionMessage {
            id: uid.unwrap_or_else(|| row_id.to_string()),
            role,
            tool_name: tool_name.filter(|value| !value.trim().is_empty()),
            content: blocks,
            timestamp: epoch_ms_to_rfc3339(epoch_secs_to_ms(timestamp.unwrap_or(0.0))),
            is_active: active != 0 && compacted == 0,
        });
    }
    Ok(messages)
}

fn list_from_db_cached(db_path: &Path) -> Result<Vec<HermesSessionSummary>, String> {
    if !db_path.is_file() {
        return Ok(Vec::new());
    }
    let key = (db_path.to_path_buf(), sqlite_db_fingerprint(db_path));
    hermes_list_cache().get_or_try_insert_with(key, || {
        let db = open_state_db(db_path)?;
        read_summaries(&db.conn)
    })
}

fn list_page_from_db(
    db_path: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<HermesSessionSummary>, String> {
    if !db_path.is_file() {
        return Ok(SessionListPage {
            items: Vec::new(),
            total: 0,
            next_offset: 0,
            has_more: false,
        });
    }
    let db = open_state_db(db_path)?;
    if !has_table(&db.conn, "sessions") {
        return Ok(SessionListPage {
            items: Vec::new(),
            total: 0,
            next_offset: 0,
            has_more: false,
        });
    }

    let total: usize = db
        .conn
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE COALESCE(hidden, 0) = 0",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| format!("Failed to count Hermes sessions: {e}"))?
        .max(0) as usize;

    let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
    let offset_i64 = i64::try_from(offset).unwrap_or(i64::MAX);
    let items = query_summaries(
        &db.conn,
        "WHERE COALESCE(s.hidden, 0) = 0 \
         ORDER BY COALESCE(s.last_activity_at, s.started_at) DESC, s.id \
         LIMIT ?1 OFFSET ?2",
        &[&limit_i64, &offset_i64],
    )?;
    let next_offset = offset.saturating_add(items.len()).min(total);
    Ok(SessionListPage {
        items,
        total: total as u32,
        next_offset: next_offset as u32,
        has_more: next_offset < total,
    })
}

pub fn list_hermes_sessions_page_for_home(
    home_dir: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<HermesSessionSummary>, String> {
    let db_path = hermes_state_db_path_for_home(home_dir)?;
    list_page_from_db(&db_path, offset, limit)
}

pub fn list_hermes_sessions_page(
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<HermesSessionSummary>, String> {
    let db_path = hermes_state_db_path()?;
    list_page_from_db(&db_path, offset, limit)
}

pub fn list_hermes_sessions_for_home(home_dir: &Path) -> Result<Vec<HermesSessionSummary>, String> {
    let db_path = hermes_state_db_path_for_home(home_dir)?;
    list_from_db_cached(&db_path)
}

pub fn list_hermes_sessions() -> Result<Vec<HermesSessionSummary>, String> {
    let db_path = hermes_state_db_path()?;
    list_from_db_cached(&db_path)
}

fn read_usage_breakdown(
    conn: &Connection,
    session_id: &str,
) -> Result<Vec<SessionUsageBreakdown>, String> {
    if !has_table(conn, "session_model_usage") {
        return Ok(Vec::new());
    }
    let mut statement = conn
        .prepare(
            "SELECT model, billing_provider, task, api_call_count, input_tokens, \
                    output_tokens, cache_read_tokens, cache_write_tokens, reasoning_tokens, \
                    estimated_cost_usd \
             FROM session_model_usage \
             WHERE session_id = ?1 \
             ORDER BY COALESCE(task, '') <> '', input_tokens DESC, model",
        )
        .map_err(|e| format!("Failed to read Hermes usage: {e}"))?;
    let rows = statement
        .query_map([session_id], |row| {
            let input_tokens = sanitize_count(row.get::<_, Option<f64>>(4)?.unwrap_or(0.0));
            let output_tokens = sanitize_count(row.get::<_, Option<f64>>(5)?.unwrap_or(0.0));
            let cache_read_tokens = sanitize_count(row.get::<_, Option<f64>>(6)?.unwrap_or(0.0));
            let cache_write_tokens = sanitize_count(row.get::<_, Option<f64>>(7)?.unwrap_or(0.0));
            let reasoning_tokens = sanitize_count(row.get::<_, Option<f64>>(8)?.unwrap_or(0.0));
            let cost = sanitize_count(row.get::<_, Option<f64>>(9)?.unwrap_or(0.0));
            Ok(SessionUsageBreakdown {
                label: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                detail: None,
                model: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                model_provider: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                call_count: Some(row.get::<_, Option<i64>>(3)?.unwrap_or(0).max(0) as u32),
                token_usage: TokenUsage {
                    input_tokens,
                    output_tokens,
                    cache_creation_tokens: cache_write_tokens,
                    cache_read_tokens,
                    thinking_tokens: reasoning_tokens,
                },
                cost,
            })
        })
        .map_err(|e| format!("Failed to read Hermes usage: {e}"))?;

    let mut usage = Vec::new();
    for row in rows {
        usage.push(row.map_err(|e| format!("Failed to read Hermes usage: {e}"))?);
    }
    Ok(usage)
}

fn detail_from_db_cached(db_path: &Path, session_id: &str) -> Result<HermesSessionDetail, String> {
    if !db_path.is_file() {
        return Err("Hermes state database not found".to_string());
    }
    let key = (
        db_path.to_path_buf(),
        session_id.to_string(),
        sqlite_db_fingerprint(db_path),
    );
    hermes_detail_cache().get_or_try_insert_with(key, || {
        let db = open_state_db(db_path)?;
        let summary = read_summary(&db.conn, session_id)?;
        let messages = read_messages(&db.conn, session_id)?;
        let usage_breakdown = read_usage_breakdown(&db.conn, session_id)?;
        Ok(HermesSessionDetail {
            summary,
            messages,
            usage_breakdown,
        })
    })
}

pub fn get_hermes_session_detail_for_home(
    home_dir: &Path,
    session_id: &str,
) -> Result<HermesSessionDetail, String> {
    let db_path = hermes_state_db_path_for_home(home_dir)?;
    detail_from_db_cached(&db_path, session_id)
}

pub fn get_hermes_session_detail(session_id: &str) -> Result<HermesSessionDetail, String> {
    let db_path = hermes_state_db_path()?;
    detail_from_db_cached(&db_path, session_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_db(home: &Path) -> Connection {
        let path = home.join(".hermes/state.db");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE sessions (
                id TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                model TEXT,
                billing_provider TEXT,
                cwd TEXT,
                started_at REAL NOT NULL,
                last_activity_at REAL,
                message_count INTEGER DEFAULT 0,
                tool_call_count INTEGER DEFAULT 0,
                input_tokens INTEGER DEFAULT 0,
                output_tokens INTEGER DEFAULT 0,
                cache_read_tokens INTEGER DEFAULT 0,
                cache_write_tokens INTEGER DEFAULT 0,
                reasoning_tokens INTEGER DEFAULT 0,
                estimated_cost_usd REAL,
                pinned INTEGER DEFAULT 0,
                archived INTEGER DEFAULT 0,
                hidden INTEGER DEFAULT 0,
                parent_session_id TEXT,
                profile_name TEXT,
                title TEXT,
                display_name TEXT
            );
            CREATE TABLE messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                message_uid TEXT,
                role TEXT NOT NULL,
                content TEXT,
                reasoning TEXT,
                reasoning_content TEXT,
                tool_calls TEXT,
                tool_name TEXT,
                timestamp REAL,
                active INTEGER DEFAULT 1,
                compacted INTEGER DEFAULT 0,
                display_kind TEXT
            );
            CREATE TABLE session_model_usage (
                session_id TEXT NOT NULL,
                model TEXT NOT NULL,
                billing_provider TEXT NOT NULL DEFAULT '',
                billing_base_url TEXT NOT NULL DEFAULT '',
                billing_mode TEXT NOT NULL DEFAULT '',
                task TEXT NOT NULL DEFAULT '',
                api_call_count INTEGER NOT NULL DEFAULT 0,
                input_tokens INTEGER NOT NULL DEFAULT 0,
                output_tokens INTEGER NOT NULL DEFAULT 0,
                cache_read_tokens INTEGER NOT NULL DEFAULT 0,
                cache_write_tokens INTEGER NOT NULL DEFAULT 0,
                reasoning_tokens INTEGER NOT NULL DEFAULT 0,
                estimated_cost_usd REAL NOT NULL DEFAULT 0,
                actual_cost_usd REAL NOT NULL DEFAULT 0,
                cost_status TEXT NOT NULL DEFAULT 'unknown',
                cost_source TEXT NOT NULL DEFAULT 'none',
                first_seen REAL NOT NULL DEFAULT 0,
                last_seen REAL NOT NULL DEFAULT 0
            );
            "#,
        )
        .unwrap();
        conn
    }

    fn seed(conn: &Connection) {
        conn.execute(
            "INSERT INTO sessions (id, source, model, billing_provider, cwd, started_at, \
             last_activity_at, message_count, tool_call_count, input_tokens, output_tokens, \
             cache_read_tokens, cache_write_tokens, reasoning_tokens, estimated_cost_usd, \
             pinned, archived, hidden, profile_name, title) \
             VALUES ('s1', 'cli', 'gpt-5', 'openai', '/work/demo', 100.0, 200.0, 2, 1, \
                     10, 5, 3, 1, 2, 0.25, 1, 0, 0, 'default', 'Fix the parser')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO sessions (id, source, model, cwd, started_at, title) \
             VALUES ('s2', 'desktop', 'mimo', 'C:/work/other', 300.0, NULL)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO sessions (id, source, started_at, hidden, title) \
             VALUES ('s3', 'cli', 400.0, 1, 'Hidden session')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, message_uid, role, content, timestamp) \
             VALUES ('s2', 'u1', 'user', 'Hello from the desktop', 300.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, message_uid, role, reasoning, content, \
             tool_calls, timestamp) \
             VALUES ('s1', 'a1', 'assistant', 'Thinking hard', 'Running it', \
                     '[{\"function\":{\"name\":\"terminal\",\"arguments\":\"{\\\"command\\\": \\\"ls\\\"}\"}}]', \
                     101.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, message_uid, role, content, tool_name, timestamp) \
             VALUES ('s1', 't1', 'tool', '{\"output\":\"ok\"}', 'terminal', 102.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, message_uid, role, content, display_kind, timestamp) \
             VALUES ('s1', 'h1', 'assistant', 'internal notice', 'hidden', 103.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, message_uid, role, content, active, compacted, timestamp) \
             VALUES ('s1', 'c1', 'user', 'compacted away', 1, 1, 104.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO messages (session_id, role, content, timestamp) \
             VALUES ('s1', 'session_meta', 'null', 105.0)",
            [],
        )
        .unwrap();
        // Main turn + a side task: Hermes books them separately, so the
        // session total exceeds the transcript's share.
        conn.execute(
            "INSERT INTO session_model_usage (session_id, model, billing_provider, task, \
             api_call_count, input_tokens, output_tokens, cache_read_tokens, \
             cache_write_tokens, reasoning_tokens, estimated_cost_usd) \
             VALUES ('s1', 'gpt-5', 'openai', '', 4, 1000, 500, 3000, 1000, 200, 0.04)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session_model_usage (session_id, model, billing_provider, task, \
             api_call_count, input_tokens, output_tokens, estimated_cost_usd) \
             VALUES ('s1', 'gpt-5-mini', 'openai', 'title_generation', 1, 200, 20, 0.001)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session_model_usage (session_id, model, billing_provider, task, \
             api_call_count, input_tokens, output_tokens) \
             VALUES ('s2', 'mimo', 'custom', '', 1, 50, 5)",
            [],
        )
        .unwrap();
    }

    #[test]
    fn lists_sessions_newest_first_and_skips_hidden_rows() {
        let home = TempDir::new().unwrap();
        let conn = create_db(home.path());
        seed(&conn);
        drop(conn);

        let sessions = list_hermes_sessions_for_home(home.path()).unwrap();
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].id, "s2");
        // No title stored: falls back to the first user message.
        assert_eq!(sessions[0].title, "Hello from the desktop");
        assert_eq!(sessions[0].project, "C:/work/other");

        let first = &sessions[1];
        assert_eq!(first.id, "s1");
        assert_eq!(first.title, "Fix the parser");
        assert_eq!(first.source, "cli");
        assert_eq!(first.model, "gpt-5");
        assert_eq!(first.model_provider, "openai");
        assert_eq!(first.message_count, 2);
        assert_eq!(first.tool_call_count, 1);
        assert_eq!(first.token_usage.input_tokens, 10.0);
        assert_eq!(first.token_usage.cache_creation_tokens, 1.0);
        assert_eq!(first.token_usage.reasoning_tokens, 2.0);
        assert_eq!(first.token_usage.total_tokens, 19.0);
        assert!((first.token_usage.cost - 0.25).abs() < 1e-9);
        assert!(first.pinned);
        assert!(!first.archived);
        assert_eq!(first.started_at, 100_000.0);
        assert_eq!(first.modified_at, 200_000.0);
    }

    #[test]
    fn detail_maps_reasoning_tool_calls_and_skips_internal_rows() {
        let home = TempDir::new().unwrap();
        let conn = create_db(home.path());
        seed(&conn);
        drop(conn);

        let detail = get_hermes_session_detail_for_home(home.path(), "s1").unwrap();
        assert_eq!(detail.summary.id, "s1");
        assert_eq!(detail.messages.len(), 3);
        assert_eq!(detail.messages[0].id, "a1");
        assert_eq!(detail.messages[0].content[0].content_type, "thinking");
        assert_eq!(
            detail.messages[0].content[0].thinking.as_deref(),
            Some("Thinking hard")
        );
        assert_eq!(
            detail.messages[0].content[1].text.as_deref(),
            Some("Running it")
        );
        assert_eq!(detail.messages[0].content[2].content_type, "toolCall");
        assert!(detail.messages[0].content[2]
            .text
            .as_deref()
            .is_some_and(|text| text.starts_with("terminal: ")));

        assert_eq!(detail.messages[1].role, "tool");
        assert_eq!(detail.messages[1].tool_name.as_deref(), Some("terminal"));

        // Compacted rows stay visible but are marked inactive.
        assert_eq!(detail.messages[2].id, "c1");
        assert!(!detail.messages[2].is_active);
        assert!(!detail.messages[2].timestamp.is_empty());

        // Per-task usage: the main turn first, then auxiliary tasks.
        assert_eq!(detail.usage_breakdown.len(), 2);
        assert_eq!(detail.usage_breakdown[0].label, "");
        assert_eq!(detail.usage_breakdown[0].model, "gpt-5");
        assert_eq!(detail.usage_breakdown[0].call_count, Some(4));
        assert_eq!(
            detail.usage_breakdown[0].token_usage.total_tokens(),
            5_500.0
        );
        assert_eq!(detail.usage_breakdown[1].label, "title_generation");
        assert_eq!(detail.usage_breakdown[1].model, "gpt-5-mini");
        assert_eq!(detail.usage_breakdown[1].token_usage.input_tokens, 200.0);
    }

    #[test]
    fn missing_database_lists_nothing_and_errors_on_detail() {
        let home = TempDir::new().unwrap();
        assert!(list_hermes_sessions_for_home(home.path())
            .unwrap()
            .is_empty());
        let error = get_hermes_session_detail_for_home(home.path(), "nope").unwrap_err();
        assert!(error.contains("not found"));
    }

    #[test]
    fn detail_without_usage_rows_reports_no_breakdown() {
        let home = TempDir::new().unwrap();
        let conn = create_db(home.path());
        seed(&conn);
        // A session Hermes never recorded usage for.
        conn.execute(
            "INSERT INTO sessions (id, source, started_at, title) \
             VALUES ('s5', 'tui', 600.0, 'No usage')",
            [],
        )
        .unwrap();
        drop(conn);

        let detail = get_hermes_session_detail_for_home(home.path(), "s5").unwrap();
        assert!(detail.usage_breakdown.is_empty());
        assert!(detail.messages.is_empty());
    }

    #[test]
    fn unknown_session_id_is_reported() {
        let home = TempDir::new().unwrap();
        let conn = create_db(home.path());
        seed(&conn);
        drop(conn);
        let error = get_hermes_session_detail_for_home(home.path(), "missing").unwrap_err();
        assert!(error.contains("not found"));
    }

    #[test]
    fn reads_a_database_still_open_by_a_writer() {
        let home = TempDir::new().unwrap();
        let conn = create_db(home.path());
        seed(&conn);
        // Keep the writer (and its WAL) alive while listing.
        conn.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))
            .unwrap();
        conn.execute(
            "INSERT INTO sessions (id, source, started_at, title) VALUES ('s4', 'tui', 500.0, 'Live')",
            [],
        )
        .unwrap();

        let sessions = list_hermes_sessions_for_home(home.path()).unwrap();
        assert!(sessions.iter().any(|session| session.id == "s4"));
    }
}
