//! MiniMax Code session history, read directly from the on-disk session store.
//!
//! Sessions live in <dataDir>/v2/sessions/<YYYY>/<MM>/<DD>/<dir>/ with:
//!
//! * manifest.json - sessionId, createdAtMs, updatedAtMs, layout, source
//! * messages.jsonl - one JSON object per line: { message_id, turn_id, message }
//!
//! message.role is user / assistant / toolResult, and message.content is a
//! string or a list of blocks whose type is text / thinking / toolCall. Usage
//! is recorded per assistant message (input, output, cacheRead, cacheWrite,
//! totalTokens, cost).
//!
//! Everything here is read-only: DroidGear parses the files itself and never
//! opens the store through MiniMax Code's SDK or CLI (which could migrate or
//! rewrite files). There is deliberately no delete or rename surface.

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use specta::Type;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::minimax;
use crate::paths;
use crate::session_cache::{file_fingerprint, BoundedLru, FileFingerprint, SessionListPage};
use crate::sessions::TokenUsage;
use crate::storage;

type MinimaxSessionKey = (PathBuf, Option<FileFingerprint>, Option<FileFingerprint>);
type MinimaxSummaryCache = BoundedLru<MinimaxSessionKey, MinimaxSessionSummary>;
type MinimaxDetailCache = BoundedLru<MinimaxSessionKey, MinimaxSessionDetail>;

fn minimax_summary_cache() -> &'static MinimaxSummaryCache {
    static CACHE: OnceLock<MinimaxSummaryCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(512))
}

fn minimax_detail_cache() -> &'static MinimaxDetailCache {
    static CACHE: OnceLock<MinimaxDetailCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(32))
}

fn minimax_session_cache_key(dir: &Path) -> MinimaxSessionKey {
    (
        dir.to_path_buf(),
        file_fingerprint(&dir.join("manifest.json")),
        file_fingerprint(&dir.join("messages.jsonl")),
    )
}

const MAX_WALK_DEPTH: usize = 6;
const MAX_BLOCK_TEXT_CHARS: usize = 20_000;
const MAX_ARGUMENT_PREVIEW_CHARS: usize = 1_000;
const MAX_TITLE_CHARS: usize = 120;

/// One session in the list view.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxSessionSummary {
    pub id: String,
    pub title: String,
    pub model: String,
    /// Creation time in milliseconds since the epoch.
    pub created_at: f64,
    /// Last update time in milliseconds since the epoch.
    pub modified_at: f64,
    pub message_count: u32,
    pub token_usage: TokenUsage,
    /// Total cost reported by the provider, when the session recorded one.
    pub cost: f64,
    /// Absolute session directory.
    pub path: String,
}

/// One content block of a message.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxSessionBlock {
    #[serde(rename = "type")]
    pub content_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Compact preview of the tool arguments; never the full payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments_preview: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
    /// Whether text or arguments were shortened for display.
    pub truncated: bool,
}

/// One message of a session.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxSessionMessage {
    pub id: String,
    pub role: String,
    pub content: Vec<MinimaxSessionBlock>,
    pub timestamp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

/// A session with its messages.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxSessionDetail {
    pub summary: MinimaxSessionSummary,
    pub messages: Vec<MinimaxSessionMessage>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawManifest {
    #[serde(rename = "sessionId")]
    session_id: String,
    #[serde(rename = "createdAtMs")]
    created_at_ms: f64,
    #[serde(rename = "updatedAtMs")]
    updated_at_ms: f64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawLine {
    message_id: String,
    message: Option<RawMessage>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawMessage {
    role: String,
    content: Option<RawContent>,
    model: Option<String>,
    timestamp: Option<JsonValue>,
    #[serde(rename = "toolCallId")]
    tool_call_id: Option<String>,
    #[serde(rename = "toolName")]
    tool_name: Option<String>,
    #[serde(rename = "isError")]
    is_error: Option<bool>,
    usage: Option<RawUsage>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawContent {
    Text(String),
    Blocks(Vec<RawBlock>),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawBlock {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
    thinking: Option<String>,
    id: Option<String>,
    name: Option<String>,
    arguments: Option<JsonValue>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawUsage {
    input: f64,
    output: f64,
    #[serde(rename = "cacheRead")]
    cache_read: f64,
    #[serde(rename = "cacheWrite")]
    cache_write: f64,
    cost: Option<RawCost>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawCost {
    total: f64,
}

struct ParsedBlock {
    kind: String,
    text: Option<String>,
    thinking: Option<String>,
    tool_name: Option<String>,
    tool_call_id: Option<String>,
    arguments: Option<String>,
}

struct ParsedMessage {
    id: String,
    role: String,
    blocks: Vec<ParsedBlock>,
    timestamp: String,
    model: Option<String>,
    tool_name: Option<String>,
    tool_call_id: Option<String>,
    is_error: Option<bool>,
    usage: Option<RawUsage>,
}

/// Session store root for a given home: <dataDir>/v2/sessions.
pub fn minimax_sessions_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(minimax::get_minimax_home_for_home(home_dir)?
        .join("v2")
        .join("sessions"))
}

/// Session store root for the current user.
pub fn minimax_sessions_dir() -> Result<PathBuf, String> {
    minimax_sessions_dir_for_home(&paths::get_home_dir()?)
}

fn collect_session_dirs(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_WALK_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if path.join("manifest.json").is_file() {
            out.push(path);
            continue;
        }
        collect_session_dirs(&path, depth + 1, out);
    }
}

fn read_manifest(session_dir: &Path) -> Result<RawManifest, String> {
    let path = session_dir.join("manifest.json");
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("读取 {} 失败：{error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("解析 {} 失败：{error}", path.display()))
}

fn format_millis(ms: f64) -> String {
    chrono::DateTime::from_timestamp_millis(ms as i64)
        .map(|value| value.to_rfc3339())
        .unwrap_or_default()
}

fn timestamp_to_string(value: Option<&JsonValue>) -> String {
    match value {
        Some(JsonValue::String(text)) => text.clone(),
        Some(JsonValue::Number(number)) => number.as_f64().map(format_millis).unwrap_or_default(),
        _ => String::new(),
    }
}

fn arguments_to_string(value: &JsonValue) -> String {
    match value {
        JsonValue::String(text) => text.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> (String, bool) {
    if text.chars().count() <= max_chars {
        return (text.to_string(), false);
    }
    let shortened: String = text.chars().take(max_chars).collect();
    (shortened, true)
}

fn parse_blocks(content: Option<RawContent>) -> Vec<ParsedBlock> {
    let raw_blocks = match content {
        Some(RawContent::Text(text)) => vec![RawBlock {
            kind: "text".to_string(),
            text: Some(text),
            ..RawBlock::default()
        }],
        Some(RawContent::Blocks(blocks)) => blocks,
        None => Vec::new(),
    };
    raw_blocks
        .into_iter()
        .map(|block| ParsedBlock {
            kind: block.kind,
            text: block.text,
            thinking: block.thinking,
            tool_name: block.name,
            tool_call_id: block.id,
            arguments: block.arguments.as_ref().map(arguments_to_string),
        })
        .collect()
}

fn parse_messages(messages_path: &Path) -> Result<Vec<ParsedMessage>, String> {
    if !messages_path.is_file() {
        return Ok(Vec::new());
    }
    let file = File::open(messages_path)
        .map_err(|error| format!("读取 {} 失败：{error}", messages_path.display()))?;
    let reader = BufReader::new(file);
    let mut messages = Vec::new();
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| {
            format!(
                "读取 {} 第 {} 行失败：{error}",
                messages_path.display(),
                index + 1
            )
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let raw: RawLine = serde_json::from_str(&line).map_err(|error| {
            format!(
                "解析 {} 第 {} 行失败：{error}",
                messages_path.display(),
                index + 1
            )
        })?;
        let Some(message) = raw.message else {
            continue;
        };
        messages.push(ParsedMessage {
            id: raw.message_id,
            role: message.role,
            blocks: parse_blocks(message.content),
            timestamp: timestamp_to_string(message.timestamp.as_ref()),
            model: message.model,
            tool_name: message.tool_name,
            tool_call_id: message.tool_call_id,
            is_error: message.is_error,
            usage: message.usage,
        });
    }
    Ok(messages)
}

fn file_modified_millis(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as f64)
        .unwrap_or_default()
}

fn title_from_messages(messages: &[ParsedMessage]) -> Option<String> {
    for message in messages {
        if message.role != "user" {
            continue;
        }
        for block in &message.blocks {
            if let Some(text) = &block.text {
                let flattened = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if !flattened.is_empty() {
                    let (title, _) = truncate_chars(&flattened, MAX_TITLE_CHARS);
                    return Some(title);
                }
            }
        }
    }
    None
}

fn summarize(session_dir: &Path) -> Result<MinimaxSessionSummary, String> {
    let manifest = read_manifest(session_dir)?;
    let messages_path = session_dir.join("messages.jsonl");
    let messages = parse_messages(&messages_path)?;

    let mut token_usage = TokenUsage::default();
    let mut cost = 0.0;
    let mut model: Option<String> = None;
    for message in &messages {
        if message.role == "assistant" {
            if let Some(value) = &message.model {
                if !value.trim().is_empty() {
                    model = Some(value.clone());
                }
            }
        }
        if let Some(usage) = &message.usage {
            token_usage.input_tokens += usage.input;
            token_usage.output_tokens += usage.output;
            token_usage.cache_read_tokens += usage.cache_read;
            token_usage.cache_creation_tokens += usage.cache_write;
            cost += usage
                .cost
                .as_ref()
                .map(|value| value.total)
                .unwrap_or_default();
        }
    }

    let id = if manifest.session_id.trim().is_empty() {
        session_dir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default()
    } else {
        manifest.session_id.clone()
    };
    let modified_at = if manifest.updated_at_ms > 0.0 {
        manifest.updated_at_ms
    } else {
        file_modified_millis(&messages_path)
    };

    Ok(MinimaxSessionSummary {
        title: title_from_messages(&messages).unwrap_or_else(|| id.clone()),
        id,
        model: model.unwrap_or_else(|| "unknown".to_string()),
        created_at: manifest.created_at_ms,
        modified_at,
        message_count: messages.len() as u32,
        token_usage,
        cost,
        path: session_dir.to_string_lossy().to_string(),
    })
}

/// List a paginated slice of MiniMax sessions, newest first.
pub fn list_minimax_sessions_page_for_home(
    home_dir: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<MinimaxSessionSummary>, String> {
    let root = minimax_sessions_dir_for_home(home_dir)?;
    if !root.is_dir() {
        return Ok(SessionListPage {
            items: Vec::new(),
            total: 0,
            next_offset: 0,
            has_more: false,
        });
    }
    let mut dirs = Vec::new();
    collect_session_dirs(&root, 0, &mut dirs);
    let mut ranked: Vec<(PathBuf, f64)> = dirs
        .into_iter()
        .map(|dir| {
            let msg_mtime = file_modified_millis(&dir.join("messages.jsonl"));
            let manifest_mtime = file_modified_millis(&dir.join("manifest.json"));
            (dir, msg_mtime.max(manifest_mtime))
        })
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let total = ranked.len();
    let end = offset.saturating_add(limit).min(total);
    let mut items = Vec::with_capacity(end.saturating_sub(offset));
    if offset < total {
        for (dir, _) in &ranked[offset..end] {
            let key = minimax_session_cache_key(dir);
            match minimax_summary_cache().get_or_try_insert_with(key, || summarize(dir)) {
                Ok(summary) => items.push(summary),
                Err(error) => {
                    log::warn!("minimax sessions: skipping {}: {error}", dir.display());
                }
            }
        }
    }
    items.sort_by(|left, right| {
        right
            .modified_at
            .partial_cmp(&left.modified_at)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(SessionListPage {
        items,
        total: total as u32,
        next_offset: end as u32,
        has_more: end < total,
    })
}

pub fn list_minimax_sessions_page(
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<MinimaxSessionSummary>, String> {
    list_minimax_sessions_page_for_home(&paths::get_home_dir()?, offset, limit)
}

/// List sessions, newest first. Unreadable session directories are skipped so
/// one broken session cannot hide the rest.
pub fn list_minimax_sessions_for_home(
    home_dir: &Path,
) -> Result<Vec<MinimaxSessionSummary>, String> {
    Ok(list_minimax_sessions_page_for_home(home_dir, 0, usize::MAX)?.items)
}

/// List sessions for the current user.
pub fn list_minimax_sessions() -> Result<Vec<MinimaxSessionSummary>, String> {
    list_minimax_sessions_for_home(&paths::get_home_dir()?)
}

fn to_detail_message(message: &ParsedMessage) -> MinimaxSessionMessage {
    let content = message
        .blocks
        .iter()
        .map(|block| {
            let (text, text_truncated) = match &block.text {
                Some(text) => {
                    let (value, truncated) = truncate_chars(text, MAX_BLOCK_TEXT_CHARS);
                    (Some(value), truncated)
                }
                None => (None, false),
            };
            let (thinking, thinking_truncated) = match &block.thinking {
                Some(thinking) => {
                    let (value, truncated) = truncate_chars(thinking, MAX_BLOCK_TEXT_CHARS);
                    (Some(value), truncated)
                }
                None => (None, false),
            };
            let (arguments_preview, arguments_truncated) = match &block.arguments {
                Some(arguments) => {
                    let (value, truncated) = truncate_chars(arguments, MAX_ARGUMENT_PREVIEW_CHARS);
                    (Some(value), truncated)
                }
                None => (None, false),
            };
            MinimaxSessionBlock {
                content_type: block.kind.clone(),
                text,
                thinking,
                tool_name: block.tool_name.clone(),
                tool_call_id: block.tool_call_id.clone(),
                arguments_preview,
                is_error: message.is_error,
                truncated: text_truncated || thinking_truncated || arguments_truncated,
            }
        })
        .collect();

    MinimaxSessionMessage {
        id: message.id.clone(),
        role: message.role.clone(),
        content,
        timestamp: message.timestamp.clone(),
        tool_name: message.tool_name.clone(),
        tool_call_id: message.tool_call_id.clone(),
        is_error: message.is_error,
    }
}

/// Read one session with its messages. The path must resolve inside the
/// session store root.
pub fn get_minimax_session_detail_for_home(
    home_dir: &Path,
    session_dir: &str,
) -> Result<MinimaxSessionDetail, String> {
    let root = minimax_sessions_dir_for_home(home_dir)?;
    if !root.is_dir() {
        return Err("MiniMax 会话目录不存在".to_string());
    }
    let resolved = storage::canonicalize_within(&root, Path::new(session_dir))?;
    let key = minimax_session_cache_key(&resolved);
    minimax_detail_cache().get_or_try_insert_with(key, || {
        let summary = summarize(&resolved)?;
        let messages = parse_messages(&resolved.join("messages.jsonl"))?;
        Ok(MinimaxSessionDetail {
            summary,
            messages: messages.iter().map(to_detail_message).collect(),
        })
    })
}

/// Read one session for the current user.
pub fn get_minimax_session_detail(session_dir: &str) -> Result<MinimaxSessionDetail, String> {
    get_minimax_session_detail_for_home(&paths::get_home_dir()?, session_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_session(root: &Path, dir_name: &str, lines: &[&str]) -> PathBuf {
        let dir = root.join("2026").join("12").join("05").join(dir_name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            r#"{"schemaVersion":1,"sessionId":"mvs_test","createdAtMs":1000,"updatedAtMs":2000,"source":"local-runtime","layout":"v2-final-dated-session"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("messages.jsonl"), lines.join("\n")).unwrap();
        dir
    }

    fn sessions_root(home: &Path) -> PathBuf {
        home.join(".minimax").join("v2").join("sessions")
    }

    #[test]
    fn lists_sessions_with_title_model_and_usage() {
        let temp = TempDir::new().unwrap();
        let root = sessions_root(temp.path());
        write_session(
            &root,
            "10-00-00-000-session_a",
            &[
                r#"{"message_id":"m1","turn_id":"t1","message":{"role":"user","content":[{"type":"text","text":"hello\nworld"}],"timestamp":"2026-12-05T10:00:00Z"}}"#,
                r#"{"message_id":"m2","turn_id":"t1","message":{"role":"assistant","model":"MiniMax-M4","content":[{"type":"thinking","thinking":"pondering"},{"type":"text","text":"hi"}],"usage":{"input":100,"output":20,"cacheRead":5,"cacheWrite":3,"totalTokens":128,"cost":{"total":0.25}}}}"#,
            ],
        );

        let sessions = list_minimax_sessions_for_home(temp.path()).unwrap();
        assert_eq!(sessions.len(), 1);
        let summary = &sessions[0];
        assert_eq!(summary.id, "mvs_test");
        assert_eq!(summary.title, "hello world");
        assert_eq!(summary.model, "MiniMax-M4");
        assert_eq!(summary.message_count, 2);
        assert_eq!(summary.created_at, 1000.0);
        assert_eq!(summary.modified_at, 2000.0);
        assert_eq!(summary.token_usage.input_tokens, 100.0);
        assert_eq!(summary.token_usage.output_tokens, 20.0);
        assert_eq!(summary.token_usage.cache_read_tokens, 5.0);
        assert_eq!(summary.token_usage.cache_creation_tokens, 3.0);
        assert_eq!(summary.cost, 0.25);
    }

    #[test]
    fn detail_maps_tool_calls_and_results() {
        let temp = TempDir::new().unwrap();
        let root = sessions_root(temp.path());
        let dir = write_session(
            &root,
            "10-00-00-000-session_b",
            &[
                r#"{"message_id":"m1","turn_id":"t1","message":{"role":"assistant","content":[{"type":"toolCall","id":"call-1","name":"bash","arguments":{"command":"ls"}}]}}"#,
                r#"{"message_id":"m2","turn_id":"t1","message":{"role":"toolResult","toolCallId":"call-1","toolName":"bash","isError":false,"content":[{"type":"text","text":"file.txt"}]}}"#,
            ],
        );

        let detail =
            get_minimax_session_detail_for_home(temp.path(), &dir.to_string_lossy()).unwrap();
        assert_eq!(detail.messages.len(), 2);
        let call = &detail.messages[0].content[0];
        assert_eq!(call.content_type, "toolCall");
        assert_eq!(call.tool_name.as_deref(), Some("bash"));
        assert_eq!(call.tool_call_id.as_deref(), Some("call-1"));
        assert_eq!(
            call.arguments_preview.as_deref(),
            Some("{\"command\":\"ls\"}")
        );
        let result = &detail.messages[1];
        assert_eq!(result.role, "toolResult");
        assert_eq!(result.tool_name.as_deref(), Some("bash"));
        assert_eq!(result.content[0].text.as_deref(), Some("file.txt"));
    }

    #[test]
    fn long_text_and_arguments_are_truncated() {
        let temp = TempDir::new().unwrap();
        let root = sessions_root(temp.path());
        let long_text = "x".repeat(MAX_BLOCK_TEXT_CHARS + 50);
        let long_args = "y".repeat(MAX_ARGUMENT_PREVIEW_CHARS + 50);
        let line = format!(
            r#"{{"message_id":"m1","turn_id":"t1","message":{{"role":"assistant","content":[{{"type":"text","text":"{long_text}"}},{{"type":"toolCall","id":"c","name":"bash","arguments":"{long_args}"}}]}}}}"#
        );
        let dir = write_session(&root, "10-00-00-000-session_c", &[line.as_str()]);

        let detail =
            get_minimax_session_detail_for_home(temp.path(), &dir.to_string_lossy()).unwrap();
        let text_block = &detail.messages[0].content[0];
        assert!(text_block.truncated);
        assert_eq!(
            text_block.text.as_deref().map(|text| text.chars().count()),
            Some(MAX_BLOCK_TEXT_CHARS)
        );
        let call_block = &detail.messages[0].content[1];
        assert!(call_block.truncated);
        assert_eq!(
            call_block
                .arguments_preview
                .as_deref()
                .map(|text| text.chars().count()),
            Some(MAX_ARGUMENT_PREVIEW_CHARS)
        );
    }

    #[test]
    fn detail_rejects_paths_outside_the_session_root() {
        let temp = TempDir::new().unwrap();
        let root = sessions_root(temp.path());
        write_session(&root, "10-00-00-000-session_d", &[]);
        let outside = temp.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();

        let error = get_minimax_session_detail_for_home(temp.path(), &outside.to_string_lossy())
            .unwrap_err();
        assert!(error.contains("expected directory") || error.contains("File not found"));
    }

    #[test]
    fn missing_store_lists_nothing() {
        let temp = TempDir::new().unwrap();
        assert!(list_minimax_sessions_for_home(temp.path())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn string_content_and_numeric_timestamps_are_supported() {
        let temp = TempDir::new().unwrap();
        let root = sessions_root(temp.path());
        let dir = write_session(
            &root,
            "10-00-00-000-session_e",
            &[
                r#"{"message_id":"m1","turn_id":"t1","message":{"role":"user","content":"plain text","timestamp":1796487928884}}"#,
            ],
        );

        let detail =
            get_minimax_session_detail_for_home(temp.path(), &dir.to_string_lossy()).unwrap();
        assert_eq!(
            detail.messages[0].content[0].text.as_deref(),
            Some("plain text")
        );
        assert!(detail.messages[0].timestamp.starts_with("20"));
        assert_eq!(detail.summary.title, "plain text");
    }
}
