//! OMP (Oh My Pi) session history, read directly from its JSONL format.
//!
//! OMP stores each session as a `.jsonl` file under `~/.omp/agent/sessions/<project>/`.
//! The file starts with an optional `title` slot (the current auto-generated
//! title), then a `session` header, followed by `model_change` / `model_usage` /
//! `thinking_level_change` / `message` / `custom` / `title_change` entries.
//!
//! Discovery never opens sessions through OMP itself, which could migrate or
//! rewrite files. Token usage covers the assistant messages; the saved branch is
//! the ancestry of the last entry.

use crate::{
    paths,
    session_cache::{
        file_fingerprint, file_modified_at_ms, BoundedLru, FileFingerprint, SessionListPage,
    },
    sessions::ContentBlock,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type OmpSummaryCache = BoundedLru<(PathBuf, FileFingerprint), OmpSessionSummary>;
type OmpDetailCache = BoundedLru<(PathBuf, FileFingerprint), OmpSessionDetail>;

fn omp_summary_cache() -> &'static OmpSummaryCache {
    static CACHE: OnceLock<OmpSummaryCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(512))
}

fn omp_detail_cache() -> &'static OmpDetailCache {
    static CACHE: OnceLock<OmpDetailCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(32))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OmpTokenUsage {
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
pub struct OmpSessionSummary {
    pub id: String,
    pub title: String,
    // The header's cwd, not the lossy directory encoding.
    pub project: String,
    pub model: String,
    pub model_provider: String,
    pub modified_at: f64,
    // All `message` entries in the session, including tool results.
    pub message_count: u32,
    pub token_usage: OmpTokenUsage,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OmpSessionMessage {
    pub id: String,
    pub role: String,
    pub content: Vec<ContentBlock>,
    pub timestamp: String,
    pub is_active_branch: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OmpSessionDetail {
    pub summary: OmpSessionSummary,
    // Displayable history in append order.
    pub messages: Vec<OmpSessionMessage>,
    /// Auxiliary calls straight from OMP's `model_usage` entries (judges,
    /// completion probes, auto-thinking), which never appear in the transcript
    /// yet are billed to the session. Same shape as Hermes', see
    /// [`crate::sessions::SessionUsageBreakdown`].
    pub usage_breakdown: Vec<crate::sessions::SessionUsageBreakdown>,
}

// Deserialize only the fields needed for history. Tool arguments, images and
// provider signatures can be large and must not be copied across the UI bridge.
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Entry {
    #[serde(rename = "type")]
    kind: String,
    id: String,
    parent_id: Option<String>,
    version: Option<u32>,
    timestamp: String,
    cwd: String,
    title: Option<String>,
    model: Option<String>,
    /// `model_usage` entries: what the auxiliary call was for, and which slot
    /// asked for it (`judge`, `advisor`, …).
    purpose: Option<String>,
    role: Option<String>,
    provider: Option<String>,
    message: Option<Message>,
    content: Option<Content>,
    display: bool,
    usage: Option<Usage>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Message {
    role: String,
    content: Option<Content>,
    model: Option<String>,
    provider: Option<String>,
    timestamp: Option<f64>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Blocks(Vec<OmpBlock>),
}

/// A single content block. OMP blocks carry tool metadata (`name`, `intent`,
/// `partialArgs`) in addition to the shared `text` / `thinking` fields.
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct OmpBlock {
    #[serde(rename = "type")]
    content_type: String,
    text: Option<String>,
    thinking: Option<String>,
    name: Option<String>,
    intent: Option<String>,
    partial_args: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Usage {
    input: f64,
    output: f64,
    cache_read: f64,
    cache_write: f64,
    reasoning_tokens: f64,
    total_tokens: Option<f64>,
    cost: Cost,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Cost {
    total: f64,
}

impl OmpTokenUsage {
    pub fn to_token_usage(&self) -> crate::sessions::TokenUsage {
        crate::sessions::TokenUsage {
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            cache_creation_tokens: self.cache_creation_tokens,
            cache_read_tokens: self.cache_read_tokens,
            thinking_tokens: self.reasoning_tokens,
        }
    }

    fn add(&mut self, usage: &Usage) {
        self.input_tokens += usage.input;
        self.output_tokens += usage.output;
        self.cache_read_tokens += usage.cache_read;
        self.cache_creation_tokens += usage.cache_write;
        self.reasoning_tokens += usage.reasoning_tokens;
        self.total_tokens += usage
            .total_tokens
            .unwrap_or(usage.input + usage.output + usage.cache_read + usage.cache_write);
        self.cost += usage.cost.total;
    }
}

/// Split OMP's combined `provider/model` string (e.g. `litellm/azure-gpt-5.6-sol`).
fn split_model(value: &str) -> (String, String) {
    match value.split_once('/') {
        Some((provider, model)) => (provider.to_string(), model.to_string()),
        None => (String::new(), value.to_string()),
    }
}

fn omp_sessions_dir_for_home(home: &Path) -> PathBuf {
    home.join(".omp/agent/sessions")
}

pub fn omp_sessions_dir() -> Result<PathBuf, String> {
    Ok(paths::get_omp_home()?.join("sessions"))
}

fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("Failed to read OMP sessions: {e}"))?;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        // Do not recurse through symlinks (cycles or files outside the root).
        if kind.is_dir() {
            if let Err(error) = collect_files(&path, files) {
                log::warn!("{error}");
            }
        } else if kind.is_file() && path.extension().and_then(|s| s.to_str()) == Some("jsonl") {
            files.push(path);
        }
    }
    Ok(())
}

fn timestamp_ms(value: &str) -> Option<f64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|t| t.timestamp_millis() as f64)
}

fn title_from_text(text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut title: String = normalized.chars().take(60).collect();
    if normalized.chars().count() > 60 {
        title.push('…');
    }
    title
}

fn text_block(kind: &str, text: String) -> ContentBlock {
    ContentBlock {
        content_type: kind.to_string(),
        text: Some(text),
        thinking: None,
    }
}

/// Summarize a tool call into a compact, displayable line.
fn tool_call_summary(block: &OmpBlock) -> String {
    let name = block.name.as_deref().unwrap_or("tool");
    match block
        .intent
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(intent) => format!("{name}: {intent}"),
        None => name.to_string(),
    }
}

fn display_blocks(content: Option<Content>, assistant: bool) -> Vec<ContentBlock> {
    match content {
        Some(Content::Text(text)) if !text.is_empty() => vec![text_block("text", text)],
        Some(Content::Blocks(blocks)) => blocks
            .into_iter()
            .filter_map(|block| match block.content_type.as_str() {
                "text" if block.text.as_ref().is_some_and(|s| !s.is_empty()) => {
                    Some(text_block("text", block.text.unwrap_or_default()))
                }
                "thinking" if block.thinking.as_ref().is_some_and(|s| !s.is_empty()) => {
                    Some(ContentBlock {
                        content_type: "thinking".to_string(),
                        text: None,
                        thinking: block.thinking,
                    })
                }
                // Assistant tool calls are shown as a summary line; tool
                // results arrive as their own `toolResult` messages.
                "toolCall" if assistant => Some(text_block("toolCall", tool_call_summary(&block))),
                "image" => Some(ContentBlock {
                    content_type: "image".to_string(),
                    text: None,
                    thinking: None,
                }),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

struct HistoryEntry {
    id: String,
    parent_id: Option<String>,
    model: Option<(String, String)>,
    message: Option<OmpSessionMessage>,
}

fn read_session(path: &Path, include_messages: bool) -> Result<OmpSessionDetail, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open OMP session: {e}"))?;
    let modified = file
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as f64)
        .unwrap_or_default();
    let mut header: Option<Entry> = None;
    let mut entries: Vec<HistoryEntry> = Vec::new();
    // The dedicated `title` slot reflects the current title; `title_change`
    // entries are the change history used only as a fallback.
    let mut current_title: Option<String> = None;
    let mut last_title_change: Option<String> = None;
    let mut first_message = String::new();
    let mut usage = OmpTokenUsage::default();
    let mut usage_breakdown: Vec<crate::sessions::SessionUsageBreakdown> = Vec::new();
    let mut message_count = 0;
    let mut activity: Option<f64> = None;

    // LF is the only record delimiter; malformed/incomplete trailing records
    // are ignored without repairing or rewriting the file.
    for (line_number, line) in BufReader::new(file).split(b'\n').enumerate() {
        let line = line.map_err(|e| format!("Failed to read OMP session: {e}"))?;
        let Ok(mut entry) = serde_json::from_slice::<Entry>(&line) else {
            continue;
        };
        match entry.kind.as_str() {
            // The `session` header identifies the file; it may be preceded by
            // a `title` slot, so it is not required to be the first record.
            "session" => {
                if header.is_none() {
                    if entry.id.is_empty() {
                        return Err("Not an OMP session file".to_string());
                    }
                    header = Some(entry);
                }
                continue;
            }
            "title" => {
                current_title = entry
                    .title
                    .take()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                continue;
            }
            "title_change" => {
                last_title_change = entry
                    .title
                    .take()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                continue;
            }
            _ => {}
        }
        let Some(session_header) = header.as_ref() else {
            // Ignore records that appear before the session header.
            continue;
        };
        if entry.id.is_empty() {
            entry.id = format!("line-{line_number}");
        }
        if session_header.version.unwrap_or(1) < 2 {
            entry.parent_id = entries.last().map(|e| e.id.clone());
        }
        let mut model = None;
        let mut role = String::new();
        let mut blocks = Vec::new();
        match entry.kind.as_str() {
            "model_change" => {
                if let Some(combined) = entry.model.take() {
                    model = Some(split_model(&combined));
                }
            }
            "message" => {
                // OMP's session picker counts every message entry, while the
                // detail view renders the conversational roles it can show.
                message_count += 1;
                if let Some(message) = entry.message {
                    match message.role.as_str() {
                        "assistant" | "toolResult" => {
                            if let Some(value) = message.usage.as_ref() {
                                usage.add(value);
                            }
                        }
                        _ => {}
                    }
                    if message.role == "assistant" {
                        if let Some(value) = message.model.clone().filter(|s| !s.is_empty()) {
                            model = Some((message.provider.clone().unwrap_or_default(), value));
                        }
                        blocks = display_blocks(message.content, true);
                        if let Some(time) =
                            message.timestamp.or_else(|| timestamp_ms(&entry.timestamp))
                        {
                            activity = Some(activity.unwrap_or(0.0).max(time));
                        }
                        role = message.role;
                    } else if message.role == "user" {
                        blocks = display_blocks(message.content, false);
                        if let Some(time) =
                            message.timestamp.or_else(|| timestamp_ms(&entry.timestamp))
                        {
                            activity = Some(activity.unwrap_or(0.0).max(time));
                        }
                        if first_message.is_empty() {
                            first_message = blocks
                                .iter()
                                .filter(|b| b.content_type == "text")
                                .filter_map(|b| b.text.as_deref())
                                .collect::<Vec<_>>()
                                .join(" ");
                        }
                        role = message.role;
                    } else if message.role == "toolResult" {
                        blocks = display_blocks(message.content, false);
                        role = message.role;
                    }
                }
            }
            "model_usage" => {
                // Auxiliary (e.g. judge) usage entries are not summed into the
                // headline; they are reported separately in the breakdown.
                if let Some(usage) = entry.usage.as_ref() {
                    let purpose = entry
                        .purpose
                        .take()
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty());
                    let role = entry
                        .role
                        .take()
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty());
                    // Prefer the purpose ("auto-thinking") and keep the slot
                    // (`judge`) as the hint; fall back to whichever exists.
                    let (label, detail) = match (purpose, role) {
                        (Some(purpose), role) => (purpose, role),
                        (None, Some(role)) => (role, None),
                        (None, None) => ("auxiliary".to_string(), None),
                    };
                    let model = entry.model.take().unwrap_or_default();
                    let provider = entry.provider.take().unwrap_or_default();
                    let (provider, model) = if model.contains('/') {
                        split_model(&model)
                    } else {
                        (provider, model)
                    };
                    let row = crate::sessions::SessionUsageBreakdown {
                        label,
                        detail,
                        model,
                        model_provider: provider,
                        call_count: Some(1),
                        token_usage: crate::sessions::TokenUsage {
                            input_tokens: usage.input,
                            output_tokens: usage.output,
                            cache_read_tokens: usage.cache_read,
                            cache_creation_tokens: usage.cache_write,
                            thinking_tokens: usage.reasoning_tokens,
                        },
                        cost: usage.cost.total,
                    };
                    // One row per (label, detail, provider, model): a session
                    // can run the same probe dozens of times.
                    match usage_breakdown.iter_mut().find(|existing| {
                        existing.label == row.label
                            && existing.detail == row.detail
                            && existing.model == row.model
                            && existing.model_provider == row.model_provider
                    }) {
                        Some(existing) => {
                            existing.token_usage.input_tokens += row.token_usage.input_tokens;
                            existing.token_usage.output_tokens += row.token_usage.output_tokens;
                            existing.token_usage.cache_read_tokens +=
                                row.token_usage.cache_read_tokens;
                            existing.token_usage.cache_creation_tokens +=
                                row.token_usage.cache_creation_tokens;
                            existing.token_usage.thinking_tokens += row.token_usage.thinking_tokens;
                            existing.cost += row.cost;
                            existing.call_count = Some(existing.call_count.unwrap_or(0) + 1);
                        }
                        None => usage_breakdown.push(row),
                    }
                }
            }
            "custom_message" if entry.display => {
                blocks = display_blocks(entry.content, false);
                role = "system".to_string();
            }
            _ => {}
        }
        let message = (include_messages && !blocks.is_empty()).then(|| OmpSessionMessage {
            id: entry.id.clone(),
            role,
            content: blocks,
            timestamp: entry.timestamp,
            is_active_branch: false,
        });
        entries.push(HistoryEntry {
            id: entry.id,
            parent_id: entry.parent_id,
            model,
            message,
        });
    }
    let header = header.ok_or_else(|| "Not an OMP session file".to_string())?;
    let by_id: HashMap<&str, usize> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id.as_str(), i))
        .collect();
    let mut active = HashSet::new();
    let mut current = entries.len().checked_sub(1);
    let mut model = None;
    while let Some(index) = current {
        if !active.insert(index) {
            break;
        }
        let entry = &entries[index];
        if model.is_none() {
            model = entry.model.clone();
        }
        current = entry
            .parent_id
            .as_deref()
            .and_then(|id| by_id.get(id).copied());
    }
    let (model_provider, model) = model.unwrap_or_else(|| (String::new(), "unknown".to_string()));
    let title = current_title
        .or(last_title_change)
        .map(|s| title_from_text(&s))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let title = title_from_text(&first_message);
            if title.is_empty() {
                "New Session".to_string()
            } else {
                title
            }
        });
    let modified_at = activity
        .filter(|time| *time > 0.0)
        .or_else(|| timestamp_ms(&header.timestamp))
        .unwrap_or(modified);
    let messages = entries
        .into_iter()
        .enumerate()
        .filter_map(|(i, entry)| {
            entry.message.map(|mut message| {
                message.is_active_branch = active.contains(&i);
                message
            })
        })
        .collect();
    Ok(OmpSessionDetail {
        summary: OmpSessionSummary {
            id: header.id,
            title,
            project: header.cwd,
            model,
            model_provider,
            modified_at,
            message_count,
            token_usage: usage,
            path: path
                .to_string_lossy()
                .replace('/', std::path::MAIN_SEPARATOR_STR),
        },
        messages,
        usage_breakdown: if include_messages {
            // Sort the biggest spend first; the conversation itself is not a
            // row here because assistant messages already carry it.
            usage_breakdown.sort_by(|a, b| {
                b.token_usage
                    .total_tokens()
                    .total_cmp(&a.token_usage.total_tokens())
                    .then_with(|| a.label.cmp(&b.label))
            });
            usage_breakdown
        } else {
            Vec::new()
        },
    })
}

fn list_page_in_dir(
    dir: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<OmpSessionSummary>, String> {
    if !dir.exists() {
        return Ok(SessionListPage {
            items: Vec::new(),
            total: 0,
            next_offset: 0,
            has_more: false,
        });
    }
    let mut files = Vec::new();
    collect_files(dir, &mut files)?;
    let mut ranked: Vec<(PathBuf, f64)> = files
        .into_iter()
        .map(|path| {
            let mtime = file_modified_at_ms(&path);
            (path, mtime)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let total = ranked.len();
    let end = offset.saturating_add(limit).min(total);
    let mut items = Vec::with_capacity(end.saturating_sub(offset));
    if offset < total {
        for (path, _) in &ranked[offset..end] {
            let res = match file_fingerprint(path) {
                Some(fp) => omp_summary_cache().get_or_try_insert_with((path.clone(), fp), || {
                    read_session(path, false).map(|d| d.summary)
                }),
                None => read_session(path, false).map(|d| d.summary),
            };
            match res {
                Ok(summary) => items.push(summary),
                Err(error) => log::warn!("Skipping OMP session {}: {error}", path.display()),
            }
        }
    }
    items.sort_by(|a, b| {
        b.modified_at
            .total_cmp(&a.modified_at)
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(SessionListPage {
        items,
        total: total as u32,
        next_offset: end as u32,
        has_more: end < total,
    })
}

pub fn list_omp_sessions_page_for_home(
    home: &Path,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<OmpSessionSummary>, String> {
    list_page_in_dir(&omp_sessions_dir_for_home(home), offset, limit)
}

pub fn list_omp_sessions_page(
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<OmpSessionSummary>, String> {
    list_page_in_dir(&omp_sessions_dir()?, offset, limit)
}

pub fn list_omp_sessions_for_home(home: &Path) -> Result<Vec<OmpSessionSummary>, String> {
    Ok(list_page_in_dir(&omp_sessions_dir_for_home(home), 0, usize::MAX)?.items)
}

pub fn list_omp_sessions() -> Result<Vec<OmpSessionSummary>, String> {
    Ok(list_page_in_dir(&omp_sessions_dir()?, 0, usize::MAX)?.items)
}

fn validate_session_path(root: &Path, session_path: &str) -> Result<PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("OMP sessions directory unavailable: {e}"))?;
    let path = Path::new(session_path)
        .canonicalize()
        .map_err(|e| format!("OMP session unavailable: {e}"))?;
    if !path.starts_with(root)
        || !path.is_file()
        || path.extension().and_then(|s| s.to_str()) != Some("jsonl")
    {
        return Err("Session must be a JSONL file inside the OMP sessions directory".to_string());
    }
    Ok(path)
}

pub fn get_omp_session_detail_for_home(
    home: &Path,
    session_path: &str,
) -> Result<OmpSessionDetail, String> {
    let path = validate_session_path(&omp_sessions_dir_for_home(home), session_path)?;
    match file_fingerprint(&path) {
        Some(fp) => omp_detail_cache()
            .get_or_try_insert_with((path.clone(), fp), || read_session(&path, true)),
        None => read_session(&path, true),
    }
}

pub fn get_omp_session_detail(session_path: &str) -> Result<OmpSessionDetail, String> {
    let path = validate_session_path(&omp_sessions_dir()?, session_path)?;
    match file_fingerprint(&path) {
        Some(fp) => omp_detail_cache()
            .get_or_try_insert_with((path.clone(), fp), || read_session(&path, true)),
        None => read_session(&path, true),
    }
}

pub fn delete_omp_session_for_home(home: &Path, session_path: &str) -> Result<(), String> {
    let path = validate_session_path(&omp_sessions_dir_for_home(home), session_path)?;
    // Validate the header as well, so unrelated JSONL files cannot be removed.
    read_session(&path, false)?;
    fs::remove_file(&path).map_err(|e| format!("Failed to delete OMP session: {e}"))
}

pub fn delete_omp_session(session_path: &str) -> Result<(), String> {
    let path = validate_session_path(&omp_sessions_dir()?, session_path)?;
    read_session(&path, false)?;
    fs::remove_file(&path).map_err(|e| format!("Failed to delete OMP session: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::slashes;
    use tempfile::TempDir;

    fn write_session(home: &Path) -> PathBuf {
        let path = home.join(".omp/agent/sessions/project/session.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"type":"title","v":1,"title":"Rename the parser","source":"auto","updatedAt":"2026-01-01T00:00:09.000Z","pad":"   "}
{"type":"session","version":3,"id":"session-1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"/work/demo"}
{"type":"model_change","id":"model-1","parentId":null,"timestamp":"2026-01-01T00:00:00.100Z","model":"openai/gpt-5"}
{"type":"message","id":"user-1","parentId":"model-1","timestamp":"2026-01-01T00:00:01.000Z","message":{"role":"user","content":[{"type":"text","text":"Investigate the parser"}],"timestamp":1767225601000}}
{"type":"message","id":"assistant-1","parentId":"user-1","timestamp":"2026-01-01T00:00:02.000Z","message":{"role":"assistant","provider":"openai","model":"gpt-5","content":[{"type":"thinking","thinking":"Read the file"},{"type":"toolCall","name":"bash","intent":"Checking the parser"},{"type":"text","text":"Done"}],"usage":{"input":10,"output":5,"cacheRead":2,"cacheWrite":1,"totalTokens":18,"cost":{"total":0.03}},"timestamp":1767225602000}}
{"type":"message","id":"result-1","parentId":"assistant-1","timestamp":"2026-01-01T00:00:03.000Z","message":{"role":"toolResult","content":[{"type":"text","text":"ok"}]}}
{"type":"title_change","id":"name-1","parentId":"result-1","timestamp":"2026-01-01T00:00:04.000Z","title":"Old title","source":"auto"}
{"type":"message","id":"branch-1","parentId":"user-1","timestamp":"2026-01-01T00:00:05.000Z","message":{"role":"assistant","provider":"openai","model":"gpt-5","content":"Alternate answer","usage":{"input":1,"output":1,"totalTokens":2}}}
{"type":"model_usage","id":"mu-1","parentId":"branch-1","timestamp":"2026-01-01T00:00:06.000Z","purpose":"auto-thinking","role":"judge","provider":"openai","model":"gpt-5-mini","usage":{"input":200,"output":20,"cacheRead":0,"cacheWrite":0,"totalTokens":220,"reasoningTokens":10,"cost":{"total":0.001}}}
{"type":"model_usage","id":"mu-2","parentId":"mu-1","timestamp":"2026-01-01T00:00:07.000Z","purpose":"task-completion-probe","provider":"openai","model":"gpt-5-mini","usage":{"input":30,"output":10,"cacheRead":100,"cacheWrite":5,"totalTokens":145,"cost":{"total":0.002}}}
{"type":"model_usage","id":"mu-3","parentId":"mu-2","timestamp":"2026-01-01T00:00:08.000Z","purpose":"task-completion-probe","provider":"openai","model":"gpt-5-mini","usage":{"input":10,"output":2,"totalTokens":12,"cost":{"total":0.0005}}}
"#,
        )
        .unwrap();
        path
    }

    #[test]
    fn lists_omp_sessions_with_title_slot_and_accumulated_usage() {
        let home = TempDir::new().unwrap();
        let path = write_session(home.path());
        let sessions = list_omp_sessions_for_home(home.path()).unwrap();
        assert_eq!(sessions.len(), 1);
        let session = &sessions[0];
        assert_eq!(session.id, "session-1");
        // The dedicated `title` slot wins over the `title_change` history.
        assert_eq!(session.title, "Rename the parser");
        assert_eq!(session.project, "/work/demo");
        assert_eq!(session.model, "gpt-5");
        assert_eq!(session.model_provider, "openai");
        // Counts every `message` entry: user, assistant, toolResult, branch.
        assert_eq!(session.message_count, 4);
        assert_eq!(session.token_usage.input_tokens, 11.0);
        assert_eq!(session.token_usage.output_tokens, 6.0);
        assert_eq!(session.token_usage.total_tokens, 20.0);
        assert_eq!(session.token_usage.cost, 0.03);
        assert_eq!(slashes(&session.path), slashes(&path.to_string_lossy()));
    }

    #[test]
    fn detail_marks_only_the_last_entry_ancestry_as_active() {
        let home = TempDir::new().unwrap();
        let path = write_session(home.path());
        let detail = get_omp_session_detail_for_home(home.path(), &path.to_string_lossy()).unwrap();
        assert!(detail.messages.iter().any(|m| m.id == "user-1"));
        // The assistant message on the main line is superseded by `branch-1`.
        assert!(detail
            .messages
            .iter()
            .find(|m| m.id == "assistant-1")
            .is_some_and(|m| !m.is_active_branch));
        assert!(detail
            .messages
            .iter()
            .find(|m| m.id == "branch-1")
            .is_some_and(|m| m.is_active_branch));
        // Assistant tool calls are surfaced as a summary line.
        let assistant = detail
            .messages
            .iter()
            .find(|m| m.id == "assistant-1")
            .unwrap();
        assert!(assistant
            .content
            .iter()
            .any(|b| b.content_type == "toolCall"
                && b.text.as_deref() == Some("bash: Checking the parser")));
    }

    #[test]
    fn detail_reports_auxiliary_usage_breakdown() {
        let home = TempDir::new().unwrap();
        let path = write_session(home.path());
        let detail = get_omp_session_detail_for_home(home.path(), &path.to_string_lossy()).unwrap();

        // Two probes collapse into one row; the judge call stays separate.
        // Rows are ordered by spend, so the judge (220) leads the probes (157).
        assert_eq!(detail.usage_breakdown.len(), 2);
        let judge = &detail.usage_breakdown[0];
        assert_eq!(judge.label, "auto-thinking");
        assert_eq!(judge.detail.as_deref(), Some("judge"));
        assert_eq!(judge.call_count, Some(1));
        assert_eq!(judge.token_usage.total_tokens(), 220.0);

        let probe = &detail.usage_breakdown[1];
        assert_eq!(probe.label, "task-completion-probe");
        assert_eq!(probe.call_count, Some(2));
        assert_eq!(probe.model, "gpt-5-mini");
        assert_eq!(probe.model_provider, "openai");
        assert_eq!(probe.token_usage.input_tokens, 40.0);
        assert_eq!(probe.token_usage.total_tokens(), 157.0);
        assert!((probe.cost - 0.0025).abs() < 1e-9);
        // Auxiliary usage is not double-counted into the headline total.
        assert_eq!(detail.summary.token_usage.total_tokens, 20.0);
    }

    #[test]
    fn list_omits_the_usage_breakdown() {
        let home = TempDir::new().unwrap();
        let path = write_session(home.path());
        let detail = get_omp_session_detail_for_home(home.path(), &path.to_string_lossy()).unwrap();
        assert!(!detail.usage_breakdown.is_empty());
        // The list path parses the same file without the transcript payload.
        let sessions = list_omp_sessions_for_home(home.path()).unwrap();
        assert_eq!(sessions.len(), 1);
    }

    #[test]
    fn delete_rejects_files_outside_omp_sessions() {
        let home = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join(".omp/agent/sessions")).unwrap();
        let outside = home.path().join("outside.jsonl");
        fs::write(&outside, "{}").unwrap();
        let error =
            delete_omp_session_for_home(home.path(), &outside.to_string_lossy()).unwrap_err();
        assert!(error.contains("inside the OMP sessions directory"));
        assert!(outside.exists());
    }
}
