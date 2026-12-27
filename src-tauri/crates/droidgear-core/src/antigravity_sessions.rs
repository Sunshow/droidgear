//! Read-only Google Antigravity session history (CLI + Desktop unified).
//!
//! Reads metadata from:
//! - `<root>/antigravity-cli/conversation_summaries.db` (source = `"cli"`)
//! - `<root>/antigravity/conversation_summaries.db`     (source = `"desktop"`)
//!
//! And message transcripts from:
//! - `<app_dir>/brain/<conversation_id>/.system_generated/logs/transcript_full.jsonl`
//!   (falling back to `transcript.jsonl` when `transcript_full.jsonl` is absent)
//!
//! Performance characteristics:
//! - `list_antigravity_sessions_for_home` pushes Desktop CLI-mirror filtering into SQL,
//!   uses a single `read_dir` scan of `brain/` instead of N per-row `stat()` syscalls,
//!   and caches the merged list keyed by `(db_len, db_mtime, wal_len, wal_mtime)`.
//! - `get_antigravity_session_detail_for_home` queries a single row by primary key
//!   (`WHERE conversation_id = ?1 LIMIT 1`), skips `SYSTEM_MESSAGE` / `EPHEMERAL_MESSAGE`
//!   lines before JSON deserialization, parses into a typed struct with a reusable line
//!   buffer, and caches parsed transcripts in a 32-entry LRU keyed by `(path, len, mtime)`.

use chrono::DateTime;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::collections::{HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, UNIX_EPOCH};

use crate::{
    antigravity, paths,
    session_cache::SessionListPage,
    sessions::{ContentBlock, TokenUsage},
};

const TOOL_ARGS_LIMIT: usize = 320;
const TOOL_ARG_VALUE_LIMIT: usize = 96;
const TOOL_OUTPUT_LIMIT: usize = 4000;
const TITLE_LIMIT: usize = 72;
const TRANSCRIPT_CACHE_CAPACITY: usize = 32;
const LIST_CACHE_CAPACITY: usize = 4;
const READER_BUFFER_BYTES: usize = 256 * 1024;

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AntigravitySessionSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    /// `"cli"` or `"desktop"`.
    pub source: String,
    /// Decoded primary workspace path from `workspace_uris` (empty if none).
    pub project: String,
    pub project_id: String,
    pub status: String,
    pub step_count: u32,
    pub model: String,
    /// Last modified timestamp in milliseconds since Unix epoch.
    pub modified_at: f64,
    /// Last user input timestamp in milliseconds since Unix epoch.
    pub last_user_input_at: f64,
    pub token_usage: TokenUsage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_conversation_id: Option<String>,
    pub nesting_depth: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_name: Option<String>,
    pub has_transcript: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AntigravitySessionMessage {
    pub id: String,
    pub step_index: u32,
    /// `"user"` | `"assistant"` | `"subagent"` | `"tool"` | `"checkpoint"` | `"error"`
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub content: Vec<ContentBlock>,
    pub timestamp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AntigravitySessionDetail {
    pub summary: AntigravitySessionSummary,
    pub messages: Vec<AntigravitySessionMessage>,
}

// ============================================================================
// File-stat fingerprints & in-memory LRU caches
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileFingerprint {
    len: u64,
    mtime_nanos: u128,
}

fn file_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let meta = fs::metadata(path).ok()?;
    let mtime_nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Some(FileFingerprint {
        len: meta.len(),
        mtime_nanos,
    })
}

fn db_fingerprint(db_path: &Path) -> (Option<FileFingerprint>, Option<FileFingerprint>) {
    let wal_path = PathBuf::from(format!("{}-wal", db_path.to_string_lossy()));
    (file_fingerprint(db_path), file_fingerprint(&wal_path))
}

#[derive(Debug, Clone)]
struct ParsedTranscript {
    messages: Vec<AntigravitySessionMessage>,
    usage: TokenUsage,
    latest_model: String,
    first_user_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TranscriptCacheKey {
    path: PathBuf,
    fingerprint: FileFingerprint,
    parent_conversation_id: Option<String>,
}

type TranscriptCache = Mutex<VecDeque<(TranscriptCacheKey, ParsedTranscript)>>;
type ListCache = Mutex<VecDeque<(ListCacheKey, Vec<AntigravitySessionSummary>)>>;

fn transcript_cache() -> &'static TranscriptCache {
    static CACHE: OnceLock<TranscriptCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(VecDeque::with_capacity(TRANSCRIPT_CACHE_CAPACITY)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ListCacheKey {
    cli_db: PathBuf,
    desktop_db: PathBuf,
    cli_fp: (Option<FileFingerprint>, Option<FileFingerprint>),
    desktop_fp: (Option<FileFingerprint>, Option<FileFingerprint>),
}

fn list_cache() -> &'static ListCache {
    static CACHE: OnceLock<ListCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(VecDeque::with_capacity(LIST_CACHE_CAPACITY)))
}

// ============================================================================
// SQLite read-only / snapshot open
// ============================================================================

struct ReadonlyDb {
    conn: Connection,
    _snapshot: Option<tempfile::TempDir>,
}

fn open_read_only(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(2000))?;
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
    Ok(conn)
}

fn open_snapshot(path: &Path) -> Result<ReadonlyDb, String> {
    let dir = tempfile::tempdir().map_err(|e| format!("Failed to create temp dir: {e}"))?;
    let target = dir.path().join("conversation_summaries.db");
    fs::copy(path, &target)
        .map_err(|e| format!("Failed to copy Antigravity summaries database: {e}"))?;
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", path.to_string_lossy()));
        if sidecar.is_file() {
            let copy = PathBuf::from(format!("{}{suffix}", target.to_string_lossy()));
            let _ = fs::copy(&sidecar, &copy);
        }
    }
    let conn = Connection::open(&target)
        .map_err(|e| format!("Failed to open Antigravity summaries snapshot: {e}"))?;
    conn.busy_timeout(Duration::from_millis(2000))
        .map_err(|e| format!("Failed to set SQLite busy timeout: {e}"))?;
    Ok(ReadonlyDb {
        conn,
        _snapshot: Some(dir),
    })
}

fn open_db(path: &Path) -> Result<ReadonlyDb, String> {
    match open_read_only(path) {
        Ok(conn) => Ok(ReadonlyDb {
            conn,
            _snapshot: None,
        }),
        Err(error) => {
            log::warn!(
                "Antigravity DB {} could not be opened read-only ({error}); reading snapshot",
                path.display()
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

fn has_column(conn: &Connection, table: &str, column: &str) -> bool {
    let sql = format!("PRAGMA table_info({table})");
    let Ok(mut stmt) = conn.prepare(&sql) else {
        return false;
    };
    let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(1)) else {
        return false;
    };
    for col in rows.flatten() {
        if col.eq_ignore_ascii_case(column) {
            return true;
        }
    }
    false
}

// ============================================================================
// Parsing helpers
// ============================================================================

fn parse_timestamp_ms(raw: &str) -> f64 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return dt.timestamp_millis() as f64;
    }
    let normalized = if trimmed.len() > 10 && trimmed.as_bytes()[10] == b' ' {
        format!("{}T{}", &trimmed[..10], &trimmed[11..])
    } else {
        trimmed.to_string()
    };
    if let Ok(dt) = DateTime::parse_from_rfc3339(&normalized) {
        return dt.timestamp_millis() as f64;
    }
    if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S%.f") {
        return naive.and_utc().timestamp_millis() as f64;
    }
    0.0
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_workspace_uris(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let first_uri = serde_json::from_str::<Vec<String>>(trimmed)
        .ok()
        .and_then(|mut v| (!v.is_empty()).then(|| v.remove(0)))
        .unwrap_or_else(|| trimmed.to_string());

    let stripped = first_uri.strip_prefix("file://").unwrap_or(&first_uri);
    let decoded = percent_decode(stripped);
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        decoded[1..].to_string()
    } else {
        decoded
    }
}

fn normalize_status(raw: &str) -> String {
    let trimmed = raw.trim();
    let short = trimmed
        .strip_prefix("CASCADE_RUN_STATUS_")
        .unwrap_or(trimmed);
    short.to_lowercase()
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.len() <= max_chars {
        return text.to_string();
    }
    match text.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => {
            let mut s = String::with_capacity(byte_idx + 3);
            s.push_str(&text[..byte_idx]);
            s.push('…');
            s
        }
        None => text.to_string(),
    }
}

fn clean_user_content(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find("<USER_REQUEST>") {
        let after_start = &trimmed[start + "<USER_REQUEST>".len()..];
        let search_region = match after_start.rfind("<ADDITIONAL_METADATA>") {
            Some(meta_idx) if after_start[..meta_idx].contains("</USER_REQUEST>") => {
                &after_start[..meta_idx]
            }
            _ => after_start,
        };
        if let Some(end) = search_region.rfind("</USER_REQUEST>") {
            return search_region[..end].trim().to_string();
        }
    }
    if let Some(meta_start) = trimmed.find("<ADDITIONAL_METADATA>") {
        return trimmed[..meta_start].trim().to_string();
    }
    trimmed.to_string()
}

fn transcript_logs_dir(app_dir: &Path, conversation_id: &str) -> PathBuf {
    app_dir
        .join("brain")
        .join(conversation_id)
        .join(".system_generated")
        .join("logs")
}

fn transcript_full_path(app_dir: &Path, conversation_id: &str) -> PathBuf {
    transcript_logs_dir(app_dir, conversation_id).join("transcript_full.jsonl")
}

#[cfg_attr(not(test), allow(dead_code))]
fn transcript_path(app_dir: &Path, conversation_id: &str) -> PathBuf {
    transcript_logs_dir(app_dir, conversation_id).join("transcript.jsonl")
}

fn resolve_transcript_path(app_dir: &Path, conversation_id: &str) -> Option<PathBuf> {
    let full = transcript_full_path(app_dir, conversation_id);
    if full.is_file() {
        return Some(full);
    }
    let compact = transcript_path(app_dir, conversation_id);
    if compact.is_file() {
        return Some(compact);
    }
    None
}

/// Collect conversation IDs with a readable transcript file under `<app_dir>/brain`.
fn collect_brain_ids(app_dir: &Path) -> HashSet<String> {
    let mut ids = HashSet::new();
    let Ok(entries) = fs::read_dir(app_dir.join("brain")) else {
        return ids;
    };
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            if resolve_transcript_path(app_dir, name).is_some() {
                ids.insert(name.to_string());
            }
        }
    }
    ids
}

struct RawRow {
    conversation_id: String,
    title: String,
    preview: String,
    step_count: u32,
    last_modified_time: String,
    workspace_uris: String,
    status: String,
    project_id: String,
    agent_name: String,
    parent_conversation_id: String,
    nesting_depth: u32,
    last_user_input_time: String,
    raw_source: String,
    app_data_dir: String,
}

fn map_raw_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawRow> {
    Ok(RawRow {
        conversation_id: row.get::<_, String>(0).unwrap_or_default(),
        title: row.get::<_, String>(1).unwrap_or_default(),
        preview: row.get::<_, String>(2).unwrap_or_default(),
        step_count: row.get::<_, i64>(3).unwrap_or(0).max(0) as u32,
        last_modified_time: row.get::<_, String>(4).unwrap_or_default(),
        workspace_uris: row.get::<_, String>(5).unwrap_or_default(),
        status: row.get::<_, String>(6).unwrap_or_default(),
        project_id: row.get::<_, String>(7).unwrap_or_default(),
        agent_name: row.get::<_, String>(8).unwrap_or_default(),
        parent_conversation_id: row.get::<_, String>(9).unwrap_or_default(),
        nesting_depth: row.get::<_, i64>(10).unwrap_or(0).max(0) as u32,
        last_user_input_time: row.get::<_, String>(11).unwrap_or_default(),
        raw_source: row.get::<_, String>(12).unwrap_or_default(),
        app_data_dir: row.get::<_, String>(13).unwrap_or_default(),
    })
}

fn build_summary_columns(conn: &Connection) -> String {
    let source_col = if has_column(conn, "conversation_summaries", "source") {
        "source"
    } else {
        "'' AS source"
    };
    let app_dir_col = if has_column(conn, "conversation_summaries", "app_data_dir") {
        "app_data_dir"
    } else {
        "'' AS app_data_dir"
    };
    format!(
        "conversation_id, title, preview, step_count, last_modified_time, \
         workspace_uris, status, project_id, agent_name, parent_conversation_id, \
         nesting_depth, last_user_input_time, {source_col}, {app_dir_col}"
    )
}

fn classify_row_source(
    raw_source: &str,
    app_data_dir: &str,
    db_default: &'static str,
) -> &'static str {
    let dir_trimmed = app_data_dir.trim().trim_end_matches(['/', '\\']);
    if !dir_trimmed.is_empty() {
        let leaf = dir_trimmed
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(dir_trimmed);
        if leaf.eq_ignore_ascii_case("antigravity-cli") {
            return "cli";
        }
        if leaf.eq_ignore_ascii_case("antigravity") {
            return "desktop";
        }
    }
    let src_trimmed = raw_source.trim();
    if src_trimmed.eq_ignore_ascii_case("CORTEX_TRAJECTORY_SOURCE_CLI") {
        return "cli";
    }
    let src_upper = src_trimmed.to_ascii_uppercase();
    if src_upper.contains("DESKTOP") || src_upper.contains("IDE") {
        return "desktop";
    }
    db_default
}

fn query_db_rows(db_path: &Path) -> Result<Vec<RawRow>, String> {
    if !db_path.is_file() {
        return Ok(Vec::new());
    }
    let db = open_db(db_path)?;
    if !has_table(&db.conn, "conversation_summaries") {
        return Ok(Vec::new());
    }

    let columns = build_summary_columns(&db.conn);
    let sql = format!(
        "SELECT {columns} FROM conversation_summaries \
         ORDER BY last_modified_time DESC"
    );

    let mut stmt = db
        .conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare Antigravity summary query: {e}"))?;

    let rows = stmt
        .query_map([], map_raw_row)
        .map_err(|e| format!("Failed to query Antigravity summaries: {e}"))?;

    let mut out = Vec::new();
    for row in rows.flatten() {
        if !row.conversation_id.trim().is_empty() {
            out.push(row);
        }
    }
    Ok(out)
}

/// O(1) primary-key lookup for a single conversation summary.
fn query_single_row(db_path: &Path, session_id: &str) -> Result<Option<RawRow>, String> {
    if !db_path.is_file() {
        return Ok(None);
    }
    let db = open_db(db_path)?;
    if !has_table(&db.conn, "conversation_summaries") {
        return Ok(None);
    }
    let columns = build_summary_columns(&db.conn);
    let sql = format!(
        "SELECT {columns} FROM conversation_summaries \
         WHERE conversation_id = ?1 LIMIT 1"
    );
    match db
        .conn
        .query_row(&sql, rusqlite::params![session_id], map_raw_row)
    {
        Ok(row) => Ok(Some(row)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(format!("Failed to query Antigravity session summary: {e}")),
    }
}

fn row_to_summary(row: RawRow, source: &str, has_transcript: bool) -> AntigravitySessionSummary {
    let title_trimmed = row.title.trim();
    let preview_trimmed = row.preview.trim();
    let title = if !title_trimmed.is_empty() {
        title_trimmed.to_string()
    } else if !preview_trimmed.is_empty() {
        truncate_chars(&clean_user_content(preview_trimmed), TITLE_LIMIT)
    } else {
        row.conversation_id.chars().take(8).collect()
    };

    AntigravitySessionSummary {
        id: row.conversation_id,
        title,
        preview: preview_trimmed.to_string(),
        source: source.to_string(),
        project: decode_workspace_uris(&row.workspace_uris),
        project_id: row.project_id,
        status: normalize_status(&row.status),
        step_count: row.step_count,
        model: String::new(),
        modified_at: parse_timestamp_ms(&row.last_modified_time),
        last_user_input_at: parse_timestamp_ms(&row.last_user_input_time),
        token_usage: TokenUsage::default(),
        parent_conversation_id: (!row.parent_conversation_id.trim().is_empty())
            .then_some(row.parent_conversation_id),
        nesting_depth: row.nesting_depth,
        agent_name: (!row.agent_name.trim().is_empty()).then_some(row.agent_name),
        has_transcript,
    }
}

// ============================================================================
// Fast typed JSONL transcript parser
// ============================================================================

#[derive(Deserialize)]
struct RawToolCall {
    #[serde(default)]
    name: String,
    #[serde(default)]
    args: Option<Value>,
}

#[derive(Deserialize)]
struct RawMediaItem {
    #[serde(default)]
    mime_type: String,
    #[serde(default)]
    uri: String,
}

#[derive(Deserialize)]
struct RawTranscriptStep {
    #[serde(default)]
    step_index: Option<u64>,
    #[serde(rename = "type", default)]
    step_type: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    input_tokens: Option<f64>,
    #[serde(default)]
    cache_read_tokens: Option<f64>,
    #[serde(default)]
    output_tokens: Option<f64>,
    #[serde(default)]
    thinking_tokens: Option<f64>,
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    thinking: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<RawToolCall>>,
    #[serde(default)]
    media: Option<Vec<RawMediaItem>>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    exit_code: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingToolKind {
    Regular,
    AskQuestion,
}

struct AgentSystemMessage {
    sender: String,
    content: String,
}

fn is_skippable_system_line(line: &str) -> bool {
    let prefix_len = line.len().min(192);
    let prefix = &line.as_bytes()[..prefix_len];
    let has_needle = |needle: &[u8]| prefix.windows(needle.len()).any(|w| w == needle);
    if has_needle(b"\"type\":\"EPHEMERAL_MESSAGE\"")
        || has_needle(b"\"type\": \"EPHEMERAL_MESSAGE\"")
    {
        return true;
    }
    if has_needle(b"\"type\":\"SYSTEM_MESSAGE\"") || has_needle(b"\"type\": \"SYSTEM_MESSAGE\"") {
        // Keep `[Message] ... sender=<agent>` lines so parent/subagent task briefs
        // and reports are parsed; fast-skip pure system notices and other system blobs.
        return !line.contains("[Message]") || line.contains("sender=system ");
    }
    false
}

fn parse_agent_system_message(raw: &str) -> Option<AgentSystemMessage> {
    let msg_idx = raw.find("[Message] ")?;
    let after = &raw[msg_idx + "[Message] ".len()..];
    let body = after.trim_end();
    let body = body
        .strip_suffix("</SYSTEM_MESSAGE>")
        .unwrap_or(body)
        .trim_end();

    let s_pos = body.find("sender=")?;
    let p_pos = body[s_pos..].find(" priority=").map(|i| s_pos + i)?;
    let c_pos = body[p_pos..].find(" content=").map(|i| p_pos + i)?;
    if body[..c_pos].contains('\n') {
        return None;
    }

    let sender = body[s_pos + "sender=".len()..p_pos].trim();
    // Exclude runtime system notices (`sender=system`) and background shell task
    // completion notifications (`sender=<conversation_id>/task-<n>`).
    if sender.is_empty() || sender == "system" || sender.contains('/') {
        return None;
    }

    let content = body[c_pos + " content=".len()..].trim();
    if content.is_empty() {
        return None;
    }

    Some(AgentSystemMessage {
        sender: sender.to_string(),
        content: content.to_string(),
    })
}

fn short_agent_label(sender: &str) -> String {
    if sender.len() == 36 && sender.chars().filter(|&c| c == '-').count() == 4 {
        sender.chars().take(8).collect()
    } else {
        truncate_chars(sender, 24)
    }
}

fn format_media_label(item: &RawMediaItem) -> String {
    let mime = item.mime_type.trim();
    let uri = item.uri.trim();
    let file_name = if uri.is_empty() || uri.starts_with("data:") {
        None
    } else {
        let decoded = percent_decode(uri);
        decoded
            .rsplit(['/', '\\'])
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    };
    match (file_name, !mime.is_empty()) {
        (Some(name), true) => format!("[Attachment: {name} ({mime})]"),
        (Some(name), false) => format!("[Attachment: {name}]"),
        (None, true) => format!("[Attachment: {mime}]"),
        (None, false) => "[Attachment]".to_string(),
    }
}

fn format_ask_question_markdown(args: Option<&Value>) -> Option<String> {
    let questions = args?.get("questions")?.as_array()?;
    if questions.is_empty() {
        return None;
    }
    let total = questions.len();
    let mut sections = Vec::with_capacity(total);
    for (idx, item) in questions.iter().enumerate() {
        let q_text = item
            .get("question")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default();
        if q_text.is_empty() {
            continue;
        }
        let multi = item
            .get("is_multi_select")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let multi_tag = if multi { " *(multi-select)*" } else { "" };
        let mut block = if total > 1 {
            format!("**Q{}: {q_text}**{multi_tag}", idx + 1)
        } else {
            format!("**Question: {q_text}**{multi_tag}")
        };
        if let Some(options) = item.get("options").and_then(Value::as_array) {
            for opt in options {
                if let Some(opt_str) = opt.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    block.push_str("\n- ");
                    block.push_str(opt_str);
                }
            }
        }
        sections.push(block);
    }
    (!sections.is_empty()).then(|| sections.join("\n\n"))
}

fn clean_ask_question_answer(raw: &str) -> String {
    let mut lines = raw.lines().peekable();
    while let Some(line) = lines.peek() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("Created At:")
            || trimmed.starts_with("Completed At:")
            || trimmed.starts_with("Duration:")
        {
            lines.next();
        } else {
            break;
        }
    }
    lines.collect::<Vec<_>>().join("\n").trim().to_string()
}

fn format_artifact_markdown(tc: &RawToolCall) -> Option<String> {
    let tool_name = tc.name.trim();
    if tool_name != "write_file" && tool_name != "edit_file" {
        return None;
    }
    let args = tc.args.as_ref()?.as_object()?;
    let meta = args.get("ArtifactMetadata")?.as_object()?;
    if meta.get("UserFacing").and_then(Value::as_bool) == Some(false) {
        return None;
    }
    let file_name = args
        .get("Path")
        .and_then(Value::as_str)
        .and_then(|p| p.rsplit(['/', '\\']).next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("artifact.md");
    let summary = meta
        .get("Summary")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();

    if tool_name == "write_file" {
        let content = args
            .get("Content")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default();
        if content.is_empty() && summary.is_empty() {
            return None;
        }
        let mut md = format!("**Artifact: `{file_name}`**");
        if !summary.is_empty() {
            let quoted = summary
                .lines()
                .map(|l| format!("> {l}"))
                .collect::<Vec<_>>()
                .join("\n");
            md.push_str("\n\n");
            md.push_str(&quoted);
        }
        if !content.is_empty() {
            md.push_str(&format!(
                "\n\n<details>\n<summary>Artifact Content: {file_name}</summary>\n\n{content}\n\n</details>"
            ));
        }
        Some(md)
    } else if !summary.is_empty() {
        let quoted = summary
            .lines()
            .map(|l| format!("> {l}"))
            .collect::<Vec<_>>()
            .join("\n");
        Some(format!("**Artifact Updated: `{file_name}`**\n\n{quoted}"))
    } else {
        None
    }
}

fn format_tool_call(tc: &RawToolCall) -> Option<String> {
    let name = tc.name.trim();
    if name.is_empty() {
        return None;
    }
    let args_str = match &tc.args {
        Some(Value::Object(map)) if !map.is_empty() => {
            let parts: Vec<String> = map
                .iter()
                .take(4)
                .map(|(k, v)| {
                    let val = match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    format!("{k}={}", truncate_chars(&val, TOOL_ARG_VALUE_LIMIT))
                })
                .collect();
            truncate_chars(&parts.join(", "), TOOL_ARGS_LIMIT)
        }
        Some(other) if !other.is_null() => truncate_chars(&other.to_string(), TOOL_ARGS_LIMIT),
        _ => String::new(),
    };
    if args_str.is_empty() {
        Some(name.to_string())
    } else {
        Some(format!("{name}({args_str})"))
    }
}

fn parse_transcript_file(
    path: &Path,
    parent_conversation_id: Option<&str>,
) -> Result<ParsedTranscript, String> {
    let parent_owned = parent_conversation_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let fp = file_fingerprint(path);
    if let Some(ref fingerprint) = fp {
        let key = TranscriptCacheKey {
            path: path.to_path_buf(),
            fingerprint: fingerprint.clone(),
            parent_conversation_id: parent_owned.clone(),
        };
        if let Ok(mut guard) = transcript_cache().lock() {
            if let Some(pos) = guard.iter().position(|(k, _)| k == &key) {
                if let Some((k, cached)) = guard.remove(pos) {
                    let cloned = cached.clone();
                    guard.push_back((k, cached));
                    return Ok(cloned);
                }
            }
        }
    }

    let file = File::open(path).map_err(|e| {
        format!(
            "Failed to open Antigravity transcript {}: {e}",
            path.display()
        )
    })?;
    let mut reader = BufReader::with_capacity(READER_BUFFER_BYTES, file);

    let mut messages = Vec::new();
    let mut usage = TokenUsage::default();
    let mut latest_model = String::new();
    let mut first_user_title: Option<String> = None;
    let mut pending_tools: VecDeque<PendingToolKind> = VecDeque::new();

    let mut line = String::with_capacity(4096);
    let mut line_idx: u64 = 0;

    loop {
        line.clear();
        let bytes_read = reader
            .read_line(&mut line)
            .map_err(|e| format!("Failed to read Antigravity transcript: {e}"))?;
        if bytes_read == 0 {
            break;
        }
        let current_idx = line_idx;
        line_idx += 1;

        let trimmed = line.trim();
        if trimmed.is_empty() || is_skippable_system_line(trimmed) {
            continue;
        }
        let Ok(step) = serde_json::from_str::<RawTranscriptStep>(trimmed) else {
            continue;
        };

        let step_index = step.step_index.unwrap_or(current_idx) as u32;
        let timestamp = step.created_at;

        if let Some(v) = step.input_tokens {
            if v.is_finite() && v > 0.0 {
                usage.input_tokens += v;
            }
        }
        if let Some(v) = step.cache_read_tokens {
            if v.is_finite() && v > 0.0 {
                usage.cache_read_tokens += v;
            }
        }
        if let Some(v) = step.output_tokens {
            if v.is_finite() && v > 0.0 {
                usage.output_tokens += v;
            }
        }
        if let Some(v) = step.thinking_tokens {
            if v.is_finite() && v > 0.0 {
                usage.thinking_tokens += v;
            }
        }

        match step.step_type.as_str() {
            "EPHEMERAL_MESSAGE" => continue,
            "SYSTEM_MESSAGE" => {
                let raw = step.content.as_deref().unwrap_or_default();
                let Some(agent_msg) = parse_agent_system_message(raw) else {
                    continue;
                };
                let is_from_parent = step_index == 0
                    || parent_owned
                        .as_deref()
                        .is_some_and(|pid| pid == agent_msg.sender);
                let short_sender = short_agent_label(&agent_msg.sender);
                if is_from_parent {
                    if first_user_title.is_none() {
                        let single_line = agent_msg
                            .content
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ");
                        first_user_title = Some(truncate_chars(&single_line, TITLE_LIMIT));
                    }
                    messages.push(AntigravitySessionMessage {
                        id: format!("step-{step_index}"),
                        step_index,
                        role: "user".to_string(),
                        model: Some(format!("parent:{short_sender}")),
                        content: vec![ContentBlock {
                            content_type: "text".to_string(),
                            text: Some(agent_msg.content),
                            thinking: None,
                        }],
                        timestamp,
                        exit_code: None,
                    });
                } else {
                    messages.push(AntigravitySessionMessage {
                        id: format!("step-{step_index}"),
                        step_index,
                        role: "subagent".to_string(),
                        model: Some(short_sender),
                        content: vec![ContentBlock {
                            content_type: "text".to_string(),
                            text: Some(agent_msg.content),
                            thinking: None,
                        }],
                        timestamp,
                        exit_code: None,
                    });
                }
            }
            "USER_INPUT" => {
                pending_tools.clear();
                let raw = step.content.as_deref().unwrap_or_default();
                let cleaned = clean_user_content(raw);
                let mut blocks = Vec::new();
                if !cleaned.is_empty() {
                    if first_user_title.is_none() {
                        let single_line = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
                        first_user_title = Some(truncate_chars(&single_line, TITLE_LIMIT));
                    }
                    blocks.push(ContentBlock {
                        content_type: "text".to_string(),
                        text: Some(cleaned),
                        thinking: None,
                    });
                }
                if let Some(media_items) = step.media.as_ref() {
                    for item in media_items {
                        blocks.push(ContentBlock {
                            content_type: "image".to_string(),
                            text: Some(format_media_label(item)),
                            thinking: None,
                        });
                    }
                }
                if blocks.is_empty() {
                    continue;
                }
                messages.push(AntigravitySessionMessage {
                    id: format!("step-{step_index}"),
                    step_index,
                    role: "user".to_string(),
                    model: None,
                    content: blocks,
                    timestamp,
                    exit_code: None,
                });
            }
            "PLANNER_RESPONSE" => {
                pending_tools.clear();
                let model = step
                    .model
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);
                if let Some(ref m) = model {
                    latest_model = m.clone();
                }

                let mut blocks = Vec::new();
                if let Some(thinking) = step
                    .thinking
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    blocks.push(ContentBlock {
                        content_type: "thinking".to_string(),
                        text: None,
                        thinking: Some(thinking.to_string()),
                    });
                }
                if let Some(text) = step
                    .content
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    blocks.push(ContentBlock {
                        content_type: "text".to_string(),
                        text: Some(text.to_string()),
                        thinking: None,
                    });
                }
                if let Some(tool_calls) = step.tool_calls.as_ref() {
                    for tc in tool_calls {
                        let tc_name = tc.name.trim();
                        if tc_name == "ask_question" {
                            pending_tools.push_back(PendingToolKind::AskQuestion);
                            if let Some(q_md) = format_ask_question_markdown(tc.args.as_ref()) {
                                blocks.push(ContentBlock {
                                    content_type: "text".to_string(),
                                    text: Some(q_md),
                                    thinking: None,
                                });
                                continue;
                            }
                        } else {
                            pending_tools.push_back(PendingToolKind::Regular);
                            if let Some(artifact_md) = format_artifact_markdown(tc) {
                                blocks.push(ContentBlock {
                                    content_type: "text".to_string(),
                                    text: Some(artifact_md),
                                    thinking: None,
                                });
                            }
                        }
                        if let Some(summary) = format_tool_call(tc) {
                            blocks.push(ContentBlock {
                                content_type: "tool_use".to_string(),
                                text: Some(summary),
                                thinking: None,
                            });
                        }
                    }
                }
                if let Some(err) = step
                    .error
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    blocks.push(ContentBlock {
                        content_type: "text".to_string(),
                        text: Some(format!("Error: {err}")),
                        thinking: None,
                    });
                }
                if !blocks.is_empty() {
                    messages.push(AntigravitySessionMessage {
                        id: format!("step-{step_index}"),
                        step_index,
                        role: "assistant".to_string(),
                        model,
                        content: blocks,
                        timestamp,
                        exit_code: None,
                    });
                }
            }
            "GENERIC" => {
                let is_ask_reply = matches!(
                    pending_tools.pop_front(),
                    Some(PendingToolKind::AskQuestion)
                );
                let raw_text = step.content.as_deref().map(str::trim).unwrap_or_default();
                let err_text = step.error.as_deref().map(str::trim).unwrap_or_default();
                let exit_code = step.exit_code.and_then(|v| i32::try_from(v).ok());

                if is_ask_reply {
                    let answer = clean_ask_question_answer(raw_text);
                    let reply_text = if !answer.is_empty() {
                        answer
                    } else if !err_text.is_empty() {
                        format!("Error: {err_text}")
                    } else {
                        String::new()
                    };
                    if !reply_text.is_empty() {
                        messages.push(AntigravitySessionMessage {
                            id: format!("step-{step_index}"),
                            step_index,
                            role: "user".to_string(),
                            model: None,
                            content: vec![ContentBlock {
                                content_type: "text".to_string(),
                                text: Some(reply_text),
                                thinking: None,
                            }],
                            timestamp,
                            exit_code,
                        });
                    }
                    continue;
                }

                let combined = if !err_text.is_empty() && !raw_text.is_empty() {
                    format!(
                        "{}\nError: {}",
                        truncate_chars(raw_text, TOOL_OUTPUT_LIMIT),
                        truncate_chars(err_text, 400)
                    )
                } else if !err_text.is_empty() {
                    format!("Error: {}", truncate_chars(err_text, TOOL_OUTPUT_LIMIT))
                } else {
                    truncate_chars(raw_text, TOOL_OUTPUT_LIMIT)
                };
                if combined.is_empty() {
                    continue;
                }
                messages.push(AntigravitySessionMessage {
                    id: format!("step-{step_index}"),
                    step_index,
                    role: "tool".to_string(),
                    model: None,
                    content: vec![ContentBlock {
                        content_type: "tool_result".to_string(),
                        text: Some(combined),
                        thinking: None,
                    }],
                    timestamp,
                    exit_code,
                });
            }
            "CHECKPOINT" => {
                let text = step
                    .content
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Conversation compacted");
                messages.push(AntigravitySessionMessage {
                    id: format!("step-{step_index}"),
                    step_index,
                    role: "checkpoint".to_string(),
                    model: None,
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some(text.to_string()),
                        thinking: None,
                    }],
                    timestamp,
                    exit_code: None,
                });
            }
            "ERROR_MESSAGE" => {
                let text = step
                    .error
                    .as_deref()
                    .or(step.content.as_deref())
                    .map(str::trim)
                    .unwrap_or_default();
                if text.is_empty() {
                    continue;
                }
                messages.push(AntigravitySessionMessage {
                    id: format!("step-{step_index}"),
                    step_index,
                    role: "error".to_string(),
                    model: None,
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some(text.to_string()),
                        thinking: None,
                    }],
                    timestamp,
                    exit_code: None,
                });
            }
            _ => continue,
        }
    }

    let parsed = ParsedTranscript {
        messages,
        usage,
        latest_model,
        first_user_title,
    };

    if let Some(fingerprint) = fp {
        let key = TranscriptCacheKey {
            path: path.to_path_buf(),
            fingerprint,
            parent_conversation_id: parent_owned,
        };
        if let Ok(mut guard) = transcript_cache().lock() {
            if let Some(pos) = guard.iter().position(|(k, _)| {
                k.path == key.path && k.parent_conversation_id == key.parent_conversation_id
            }) {
                guard.remove(pos);
            }
            if guard.len() >= TRANSCRIPT_CACHE_CAPACITY {
                guard.pop_front();
            }
            guard.push_back((key, parsed.clone()));
        }
    }

    Ok(parsed)
}

// ============================================================================
// Public API
// ============================================================================

pub fn list_antigravity_sessions_for_home(
    home_dir: &Path,
) -> Result<Vec<AntigravitySessionSummary>, String> {
    let cli_dir = antigravity::antigravity_cli_dir_for_home(home_dir);
    let desktop_dir = antigravity::antigravity_desktop_dir_for_home(home_dir);
    let cli_db = cli_dir.join("conversation_summaries.db");
    let desktop_db = desktop_dir.join("conversation_summaries.db");

    let cache_key = ListCacheKey {
        cli_db: cli_db.clone(),
        desktop_db: desktop_db.clone(),
        cli_fp: db_fingerprint(&cli_db),
        desktop_fp: db_fingerprint(&desktop_db),
    };

    if let Ok(mut guard) = list_cache().lock() {
        if let Some(pos) = guard.iter().position(|(k, _)| k == &cache_key) {
            if let Some((k, cached)) = guard.remove(pos) {
                let cloned = cached.clone();
                guard.push_back((k, cached));
                return Ok(cloned);
            }
        }
    }

    let cli_brains = collect_brain_ids(&cli_dir);
    let desktop_brains = collect_brain_ids(&desktop_dir);
    let cli_rows = query_db_rows(&cli_db)?;
    let desktop_rows = query_db_rows(&desktop_db)?;

    let mut sessions = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut deferred_from_cli = Vec::new();
    let mut deferred_from_desktop = Vec::new();

    for row in cli_rows {
        let resolved = classify_row_source(&row.raw_source, &row.app_data_dir, "cli");
        if resolved == "cli" {
            let has_tx = cli_brains.contains(&row.conversation_id)
                || desktop_brains.contains(&row.conversation_id);
            seen_ids.insert(row.conversation_id.clone());
            sessions.push(row_to_summary(row, "cli", has_tx));
        } else {
            deferred_from_cli.push(row);
        }
    }

    for row in desktop_rows {
        let resolved = classify_row_source(&row.raw_source, &row.app_data_dir, "desktop");
        if resolved == "desktop" {
            if seen_ids.contains(&row.conversation_id) {
                continue;
            }
            let has_tx = desktop_brains.contains(&row.conversation_id)
                || cli_brains.contains(&row.conversation_id);
            seen_ids.insert(row.conversation_id.clone());
            sessions.push(row_to_summary(row, "desktop", has_tx));
        } else {
            deferred_from_desktop.push(row);
        }
    }

    for row in deferred_from_cli {
        if seen_ids.insert(row.conversation_id.clone()) {
            let has_tx = desktop_brains.contains(&row.conversation_id)
                || cli_brains.contains(&row.conversation_id);
            sessions.push(row_to_summary(row, "desktop", has_tx));
        }
    }
    for row in deferred_from_desktop {
        if seen_ids.insert(row.conversation_id.clone()) {
            let has_tx = cli_brains.contains(&row.conversation_id)
                || desktop_brains.contains(&row.conversation_id);
            sessions.push(row_to_summary(row, "cli", has_tx));
        }
    }

    sessions.sort_by(|a, b| {
        b.modified_at
            .partial_cmp(&a.modified_at)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    if let Ok(mut guard) = list_cache().lock() {
        if let Some(pos) = guard
            .iter()
            .position(|(k, _)| k.cli_db == cache_key.cli_db && k.desktop_db == cache_key.desktop_db)
        {
            guard.remove(pos);
        }
        if guard.len() >= LIST_CACHE_CAPACITY {
            guard.pop_front();
        }
        guard.push_back((cache_key, sessions.clone()));
    }

    Ok(sessions)
}

pub fn list_antigravity_sessions() -> Result<Vec<AntigravitySessionSummary>, String> {
    list_antigravity_sessions_for_home(&paths::get_home_dir()?)
}

pub fn list_antigravity_sessions_page_for_home(
    home_dir: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<AntigravitySessionSummary>, String> {
    let all = list_antigravity_sessions_for_home(home_dir)?;
    let total = all.len();
    let end = offset.saturating_add(limit).min(total);
    let items = if offset < total {
        all[offset..end].to_vec()
    } else {
        Vec::new()
    };
    Ok(SessionListPage {
        items,
        total: total as u32,
        next_offset: end as u32,
        has_more: end < total,
    })
}

pub fn list_antigravity_sessions_page(
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<AntigravitySessionSummary>, String> {
    list_antigravity_sessions_page_for_home(&paths::get_home_dir()?, offset, limit)
}

pub fn get_antigravity_session_detail_for_home(
    home_dir: &Path,
    session_id: &str,
    source: &str,
) -> Result<AntigravitySessionDetail, String> {
    crate::storage::validate_child_name(session_id)?;

    let cli_dir = antigravity::antigravity_cli_dir_for_home(home_dir);
    let desktop_dir = antigravity::antigravity_desktop_dir_for_home(home_dir);

    let (primary_dir, fallback_dir, resolved_source, fallback_source) = if source == "desktop" {
        (&desktop_dir, &cli_dir, "desktop", "cli")
    } else {
        (&cli_dir, &desktop_dir, "cli", "desktop")
    };

    // O(1) primary-key lookup in the target DB (falling back to the other DB if missing),
    // honoring `app_data_dir` / `source` so mirrored rows resolve to their true origin.
    let primary_db = primary_dir.join("conversation_summaries.db");
    let fallback_db = fallback_dir.join("conversation_summaries.db");
    let mut summary = if let Some(row) = query_single_row(&primary_db, session_id)? {
        let true_src = classify_row_source(&row.raw_source, &row.app_data_dir, resolved_source);
        // Prefer the native DB row when `primary_db` only held a mirrored copy.
        if true_src != resolved_source {
            if let Some(native_row) = query_single_row(&fallback_db, session_id)? {
                row_to_summary(native_row, true_src, false)
            } else {
                row_to_summary(row, true_src, false)
            }
        } else {
            row_to_summary(row, true_src, false)
        }
    } else if let Some(row) = query_single_row(&fallback_db, session_id)? {
        let true_src = classify_row_source(&row.raw_source, &row.app_data_dir, fallback_source);
        row_to_summary(row, true_src, false)
    } else {
        AntigravitySessionSummary {
            id: session_id.to_string(),
            title: session_id.chars().take(8).collect(),
            preview: String::new(),
            source: resolved_source.to_string(),
            project: String::new(),
            project_id: String::new(),
            status: String::new(),
            step_count: 0,
            model: String::new(),
            modified_at: 0.0,
            last_user_input_at: 0.0,
            token_usage: TokenUsage::default(),
            parent_conversation_id: None,
            nesting_depth: 0,
            agent_name: None,
            has_transcript: false,
        }
    };

    let (tx_primary_dir, tx_fallback_dir) = if summary.source == "desktop" {
        (&desktop_dir, &cli_dir)
    } else {
        (&cli_dir, &desktop_dir)
    };
    let tx_path = resolve_transcript_path(tx_primary_dir, session_id)
        .or_else(|| resolve_transcript_path(tx_fallback_dir, session_id));
    summary.has_transcript = tx_path.is_some();

    let messages = if let Some(path) = tx_path {
        let parsed = parse_transcript_file(&path, summary.parent_conversation_id.as_deref())?;
        summary.has_transcript = true;
        summary.token_usage = parsed.usage;
        if !parsed.latest_model.is_empty() {
            summary.model = parsed.latest_model;
        }
        let short_id: String = session_id.chars().take(8).collect();
        if (summary.title.is_empty() || summary.title == short_id)
            && parsed.first_user_title.is_some()
        {
            if let Some(t) = parsed.first_user_title {
                summary.title = t;
            }
        }
        parsed.messages
    } else {
        Vec::new()
    };

    Ok(AntigravitySessionDetail { summary, messages })
}

pub fn get_antigravity_session_detail(
    session_id: &str,
    source: &str,
) -> Result<AntigravitySessionDetail, String> {
    get_antigravity_session_detail_for_home(&paths::get_home_dir()?, session_id, source)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_db(db_path: &Path) -> Connection {
        fs::create_dir_all(db_path.parent().unwrap()).unwrap();
        let conn = Connection::open(db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE conversation_summaries (
                conversation_id text PRIMARY KEY,
                title text NOT NULL DEFAULT '',
                preview text NOT NULL DEFAULT '',
                step_count integer NOT NULL DEFAULT 0,
                last_modified_time datetime NOT NULL,
                workspace_uris text NOT NULL,
                status text NOT NULL DEFAULT '',
                source text NOT NULL DEFAULT '',
                project_id text NOT NULL DEFAULT '',
                agent_name text NOT NULL DEFAULT '',
                parent_conversation_id text NOT NULL DEFAULT '',
                nesting_depth integer NOT NULL DEFAULT 0,
                last_user_input_time datetime NOT NULL
            );",
        )
        .unwrap();
        conn
    }

    #[test]
    fn merges_and_deduplicates_cli_and_desktop_sessions() {
        let temp = TempDir::new().unwrap();
        let cli_dir = antigravity::antigravity_cli_dir_for_home(temp.path());
        let desktop_dir = antigravity::antigravity_desktop_dir_for_home(temp.path());

        let cli_conn = create_test_db(&cli_dir.join("conversation_summaries.db"));
        cli_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                rusqlite::params![
                    "cli-1",
                    "Fix Build",
                    "",
                    12,
                    "2026-12-14 07:37:47.102234+00:00",
                    r#"["file:///Users/dev/My%20Project"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "",
                    "default-cli-project",
                    "",
                    "",
                    0,
                    "2026-12-14 07:37:00+00:00",
                ],
            )
            .unwrap();

        let desk_conn = create_test_db(&desktop_dir.join("conversation_summaries.db"));
        desk_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                rusqlite::params![
                    "cli-1",
                    "",
                    "",
                    12,
                    "2026-12-14 07:37:47+00:00",
                    r#"["file:///Users/dev/My%20Project"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "CORTEX_TRAJECTORY_SOURCE_CLI",
                    "default-cli-project",
                    "",
                    "",
                    0,
                    "2026-12-14 07:37:00+00:00",
                ],
            )
            .unwrap();
        desk_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                rusqlite::params![
                    "desk-1",
                    "Write PRD",
                    "",
                    6,
                    "2026-12-13 10:00:00+00:00",
                    r#"["file:///Users/dev/docs"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "",
                    "proj-1",
                    "",
                    "",
                    0,
                    "2026-12-13 10:00:00+00:00",
                ],
            )
            .unwrap();

        let tx = transcript_path(&cli_dir, "cli-1");
        fs::create_dir_all(tx.parent().unwrap()).unwrap();
        fs::write(
            &tx,
            concat!(
                r#"{"step_index":0,"type":"SYSTEM_MESSAGE","content":"hidden"}"#, "\n",
                r#"{"step_index":1,"type":"USER_INPUT","created_at":"2026-12-14T07:36:55Z","content":"<USER_REQUEST>\nHello world\n</USER_REQUEST>\n<ADDITIONAL_METADATA>meta</ADDITIONAL_METADATA>"}"#, "\n",
                r#"{"step_index":2,"type":"PLANNER_RESPONSE","created_at":"2026-12-14T07:36:56Z","model":"gemini-4-neon-high","input_tokens":1000,"cache_read_tokens":500,"output_tokens":200,"thinking":"Let me think","content":"Done!","tool_calls":[{"name":"read_file","args":{"Path":"README.md"}}]}"#, "\n",
                r#"{"step_index":3,"type":"GENERIC","created_at":"2026-12-14T07:36:57Z","exit_code":0,"content":"file content"}"#, "\n",
            ),
        )
        .unwrap();

        let list = list_antigravity_sessions_for_home(temp.path()).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "cli-1");
        assert_eq!(list[0].source, "cli");
        assert_eq!(list[0].project, "/Users/dev/My Project");
        assert_eq!(list[0].status, "idle");
        assert!(list[0].has_transcript);
        assert_eq!(list[1].id, "desk-1");
        assert_eq!(list[1].source, "desktop");

        let detail = get_antigravity_session_detail_for_home(temp.path(), "cli-1", "cli").unwrap();
        assert_eq!(detail.summary.model, "gemini-4-neon-high");
        assert_eq!(detail.summary.token_usage.input_tokens, 1000.0);
        assert_eq!(detail.summary.token_usage.cache_read_tokens, 500.0);
        assert_eq!(detail.summary.token_usage.output_tokens, 200.0);
        assert_eq!(detail.messages.len(), 3);
        assert_eq!(detail.messages[0].role, "user");
        assert_eq!(
            detail.messages[0].content[0].text.as_deref(),
            Some("Hello world")
        );
        assert_eq!(detail.messages[1].role, "assistant");
        assert_eq!(detail.messages[1].content.len(), 3);
        assert_eq!(detail.messages[2].role, "tool");
        assert_eq!(detail.messages[2].exit_code, Some(0));

        // Second call hits the transcript cache and returns identical data.
        let cached = get_antigravity_session_detail_for_home(temp.path(), "cli-1", "cli").unwrap();
        assert_eq!(cached.messages.len(), 3);
        assert_eq!(cached.summary.model, "gemini-4-neon-high");
    }

    #[test]
    fn decodes_windows_file_uris() {
        assert_eq!(
            decode_workspace_uris(r#"["file:///C:/Users/dev/my%20app"]"#),
            "C:/Users/dev/my app"
        );
    }

    #[test]
    fn fast_skips_system_and_ephemeral_messages() {
        assert!(is_skippable_system_line(
            r#"{"step_index":0,"source":"SYSTEM","type":"SYSTEM_MESSAGE","content":"huge"}"#
        ));
        assert!(is_skippable_system_line(
            r#"{"step_index":1,"source":"SYSTEM","type":"EPHEMERAL_MESSAGE","content":"tmp"}"#
        ));
        assert!(!is_skippable_system_line(
            r#"{"step_index":2,"source":"MODEL","type":"PLANNER_RESPONSE","content":"hi"}"#
        ));
        assert!(!is_skippable_system_line(
            r#"{"step_index":0,"source":"SYSTEM","type":"SYSTEM_MESSAGE","content":"<SYSTEM_MESSAGE>\n[Message] timestamp=2026-12-04T06:58:36Z sender=97a90273-b4ef-414f-9d57-3b6028e7ba96 priority=MESSAGE_PRIORITY_HIGH content=Run task\n</SYSTEM_MESSAGE>"}"#
        ));
    }

    #[test]
    fn prefers_transcript_full_and_restores_ask_question_subagents_and_artifacts() {
        let temp = TempDir::new().unwrap();
        let cli_dir = antigravity::antigravity_cli_dir_for_home(temp.path());
        let desktop_dir = antigravity::antigravity_desktop_dir_for_home(temp.path());

        // Create CLI DB with `app_data_dir` column mirroring a Desktop session (`app_data_dir = "antigravity"`).
        let cli_db_path = cli_dir.join("conversation_summaries.db");
        fs::create_dir_all(cli_db_path.parent().unwrap()).unwrap();
        let cli_conn = Connection::open(&cli_db_path).unwrap();
        cli_conn
            .execute_batch(
                "CREATE TABLE conversation_summaries (
                    conversation_id text PRIMARY KEY,
                    title text NOT NULL DEFAULT '',
                    preview text NOT NULL DEFAULT '',
                    step_count integer NOT NULL DEFAULT 0,
                    last_modified_time datetime NOT NULL,
                    workspace_uris text NOT NULL,
                    status text NOT NULL DEFAULT '',
                    source text NOT NULL DEFAULT '',
                    project_id text NOT NULL DEFAULT '',
                    agent_name text NOT NULL DEFAULT '',
                    parent_conversation_id text NOT NULL DEFAULT '',
                    nesting_depth integer NOT NULL DEFAULT 0,
                    last_user_input_time datetime NOT NULL,
                    app_data_dir text NOT NULL DEFAULT ''
                );",
            )
            .unwrap();
        cli_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                rusqlite::params![
                    "97a90273-b4ef-414f-9d57-3b6028e7ba96",
                    "Mirrored Desktop Session",
                    "",
                    8,
                    "2026-12-20 10:00:00+00:00",
                    r#"["file:///Users/dev/project"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "",
                    "proj-desk",
                    "",
                    "",
                    0,
                    "2026-12-20 09:50:00+00:00",
                    "antigravity",
                ],
            )
            .unwrap();

        let desk_conn = create_test_db(&desktop_dir.join("conversation_summaries.db"));
        desk_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                rusqlite::params![
                    "97a90273-b4ef-414f-9d57-3b6028e7ba96",
                    "Native Desktop Session",
                    "",
                    8,
                    "2026-12-20 10:05:00+00:00",
                    r#"["file:///Users/dev/project"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "",
                    "proj-desk",
                    "",
                    "",
                    0,
                    "2026-12-20 09:50:00+00:00",
                ],
            )
            .unwrap();
        desk_conn
            .execute(
                "INSERT INTO conversation_summaries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                rusqlite::params![
                    "subagent-1111-2222-3333-444444444444",
                    "",
                    "",
                    2,
                    "2026-12-20 10:02:00+00:00",
                    r#"["file:///Users/dev/project"]"#,
                    "CASCADE_RUN_STATUS_IDLE",
                    "",
                    "proj-desk",
                    "research",
                    "97a90273-b4ef-414f-9d57-3b6028e7ba96",
                    1,
                    "2026-12-20 10:01:00+00:00",
                ],
            )
            .unwrap();

        let parent_id = "97a90273-b4ef-414f-9d57-3b6028e7ba96";
        let compact_tx = transcript_path(&desktop_dir, parent_id);
        let full_tx = transcript_full_path(&desktop_dir, parent_id);
        fs::create_dir_all(compact_tx.parent().unwrap()).unwrap();

        // Compact transcript has middle-truncated content; full transcript has the complete body.
        fs::write(
            &compact_tx,
            r#"{"step_index":0,"type":"USER_INPUT","created_at":"2026-12-20T09:50:00Z","content":"<USER_REQUEST>\nHead\n<truncated 5000 bytes>\nTail\n</USER_REQUEST>\n<ADDITIONAL_METADATA>meta</ADDITIONAL_METADATA>"}"#,
        )
        .unwrap();

        let long_checkpoint = "Compacted summary: ".to_string() + &"detail ".repeat(200);
        let full_lines = [
            serde_json::json!({
                "step_index": 0,
                "type": "USER_INPUT",
                "created_at": "2026-12-20T09:50:00Z",
                "content": "<USER_REQUEST>\nInspect literal </USER_REQUEST> tag handling and full body\n</USER_REQUEST>\n<ADDITIONAL_METADATA>meta</ADDITIONAL_METADATA>",
                "media": [{"mime_type": "image/png", "uri": "file:///Users/dev/arch%20diagram.png"}]
            })
            .to_string(),
            serde_json::json!({
                "step_index": 1,
                "type": "PLANNER_RESPONSE",
                "created_at": "2026-12-20T09:51:00Z",
                "model": "gemini-carbon-high",
                "tool_calls": [{
                    "name": "ask_question",
                    "args": {
                        "questions": [{
                            "question": "Which storage mode?",
                            "options": ["(Recommended) Dual table", "Single table"],
                            "is_multi_select": false
                        }]
                    }
                }]
            })
            .to_string(),
            serde_json::json!({
                "step_index": 2,
                "type": "GENERIC",
                "created_at": "2026-12-20T09:52:00Z",
                "content": "Created At: 2026-12-20T09:51:00Z\nCompleted At: 2026-12-20T09:52:00Z\nDuration: 1m\nA1: (Recommended) Dual table"
            })
            .to_string(),
            serde_json::json!({
                "step_index": 3,
                "type": "SYSTEM_MESSAGE",
                "created_at": "2026-12-20T09:53:00Z",
                "content": "The following is a <SYSTEM_MESSAGE> not actually sent by the user.\n\n<SYSTEM_MESSAGE>\n[Message] timestamp=2026-12-20T09:53:00Z sender=subagent-1111-2222-3333-444444444444 priority=MESSAGE_PRIORITY_HIGH content=Subagent research report with full details.\n</SYSTEM_MESSAGE>"
            })
            .to_string(),
            serde_json::json!({
                "step_index": 4,
                "type": "SYSTEM_MESSAGE",
                "created_at": "2026-12-20T09:53:30Z",
                "content": "<SYSTEM_MESSAGE>\n[Message] timestamp=2026-12-20T09:53:30Z sender=97a90273-b4ef-414f-9d57-3b6028e7ba96/task-9 priority=MESSAGE_PRIORITY_HIGH content=Task finished\n</SYSTEM_MESSAGE>"
            })
            .to_string(),
            serde_json::json!({
                "step_index": 5,
                "type": "PLANNER_RESPONSE",
                "created_at": "2026-12-20T09:54:00Z",
                "model": "gemini-carbon-high",
                "tool_calls": [{
                    "name": "write_file",
                    "args": {
                        "Path": "/Users/dev/.gemini/antigravity/brain/97a90273/design_plan.md",
                        "Content": "# Full Design Plan\nAll sections intact.",
                        "Overwrite": true,
                        "ArtifactMetadata": {
                            "Summary": "Complete design plan summary.",
                            "UserFacing": true,
                            "RequestFeedback": true
                        }
                    }
                }]
            })
            .to_string(),
            serde_json::json!({
                "step_index": 6,
                "type": "CHECKPOINT",
                "created_at": "2026-12-20T09:55:00Z",
                "content": long_checkpoint
            })
            .to_string(),
        ];
        fs::write(&full_tx, full_lines.join("\n")).unwrap();

        // Subagent transcript starts with a SYSTEM_MESSAGE task prompt from parent.
        let sub_id = "subagent-1111-2222-3333-444444444444";
        let sub_full_tx = transcript_full_path(&desktop_dir, sub_id);
        fs::create_dir_all(sub_full_tx.parent().unwrap()).unwrap();
        fs::write(
            &sub_full_tx,
            serde_json::json!({
                "step_index": 0,
                "type": "SYSTEM_MESSAGE",
                "created_at": "2026-12-20T10:01:00Z",
                "content": "<SYSTEM_MESSAGE>\n[Message] timestamp=2026-12-20T10:01:00Z sender=97a90273-b4ef-414f-9d57-3b6028e7ba96 priority=MESSAGE_PRIORITY_HIGH content=Investigate storage schema thoroughly.\n</SYSTEM_MESSAGE>"
            })
            .to_string(),
        )
        .unwrap();

        // 1. Verify mirrored Desktop row in CLI DB resolves to `desktop` with native row & `has_transcript = true`.
        let list = list_antigravity_sessions_for_home(temp.path()).unwrap();
        assert_eq!(list.len(), 2);
        let parent_summary = list.iter().find(|s| s.id == parent_id).unwrap();
        assert_eq!(parent_summary.source, "desktop");
        assert_eq!(parent_summary.title, "Native Desktop Session");
        assert!(parent_summary.has_transcript);

        // 2. Verify full transcript parsing on parent session (even if queried with `"cli"` fallback).
        let detail =
            get_antigravity_session_detail_for_home(temp.path(), parent_id, "cli").unwrap();
        assert_eq!(detail.summary.source, "desktop");
        // Expected messages: 0=USER_INPUT, 1=ask_question, 2=user answer, 3=subagent report, 5=artifact write, 6=checkpoint (step 4 task notification skipped)
        assert_eq!(detail.messages.len(), 6);
        assert_eq!(
            detail.messages[0].content[0].text.as_deref(),
            Some("Inspect literal </USER_REQUEST> tag handling and full body")
        );
        assert_eq!(detail.messages[0].content[1].content_type, "image");
        assert_eq!(
            detail.messages[0].content[1].text.as_deref(),
            Some("[Attachment: arch diagram.png (image/png)]")
        );

        assert_eq!(detail.messages[1].role, "assistant");
        let ask_md = detail.messages[1].content[0].text.as_deref().unwrap();
        assert!(ask_md.contains("**Question: Which storage mode?**"));
        assert!(ask_md.contains("- (Recommended) Dual table"));

        assert_eq!(detail.messages[2].role, "user");
        assert_eq!(
            detail.messages[2].content[0].text.as_deref(),
            Some("A1: (Recommended) Dual table")
        );

        assert_eq!(detail.messages[3].role, "subagent");
        assert_eq!(detail.messages[3].model.as_deref(), Some("subagent"));
        assert_eq!(
            detail.messages[3].content[0].text.as_deref(),
            Some("Subagent research report with full details.")
        );

        let artifact_md = detail.messages[4].content[0].text.as_deref().unwrap();
        assert!(artifact_md.contains("**Artifact: `design_plan.md`**"));
        assert!(artifact_md.contains("# Full Design Plan"));

        assert_eq!(detail.messages[5].role, "checkpoint");
        assert_eq!(
            detail.messages[5].content[0].text.as_deref(),
            Some(long_checkpoint.trim())
        );

        // 3. Verify subagent initial SYSTEM_MESSAGE prompt becomes role="user" and populates title.
        let sub_detail =
            get_antigravity_session_detail_for_home(temp.path(), sub_id, "desktop").unwrap();
        assert_eq!(
            sub_detail.summary.title,
            "Investigate storage schema thoroughly."
        );
        assert_eq!(sub_detail.messages.len(), 1);
        assert_eq!(sub_detail.messages[0].role, "user");
        assert_eq!(
            sub_detail.messages[0].model.as_deref(),
            Some("parent:97a90273")
        );
    }
}
