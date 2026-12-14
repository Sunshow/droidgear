//! Sessions management (core).
//!
//! Handles reading session files from Factory sessions directory.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::paths;
use crate::session_cache::{
    file_fingerprint, file_modified_at_ms, BoundedLru, FileFingerprint, SessionListPage,
};

type DroidSessionKey = (PathBuf, FileFingerprint, Option<FileFingerprint>);
type DroidSummaryCache = BoundedLru<DroidSessionKey, SessionSummary>;
type DroidDetailCache = BoundedLru<DroidSessionKey, SessionDetail>;

fn droid_summary_cache() -> &'static DroidSummaryCache {
    static CACHE: OnceLock<DroidSummaryCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(512))
}

fn droid_detail_cache() -> &'static DroidDetailCache {
    static CACHE: OnceLock<DroidDetailCache> = OnceLock::new();
    CACHE.get_or_init(|| BoundedLru::new(32))
}

/// Session project (directory containing sessions)
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionProject {
    /// Directory name (e.g., "-Users-sunshow-GIT-sunshow-quickcast-api")
    pub name: String,
    /// Full path to the directory
    pub path: String,
    /// Number of sessions in this project
    pub session_count: u32,
    /// Last modified timestamp in milliseconds
    pub modified_at: f64,
}

/// Token usage statistics
#[derive(Debug, Clone, Serialize, Deserialize, Type, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsage {
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub cache_creation_tokens: f64,
    pub cache_read_tokens: f64,
    pub thinking_tokens: f64,
}

fn sanitize_token_count(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

impl TokenUsage {
    /// Total input tokens across uncached input, cache creation, and cache read.
    ///
    /// In Factory Droid session settings, `inputTokens` stores only uncached
    /// input tokens, while `cacheCreationTokens` and `cacheReadTokens` are
    /// tracked separately.
    pub fn total_input_tokens(&self) -> f64 {
        sanitize_token_count(self.input_tokens)
            + sanitize_token_count(self.cache_creation_tokens)
            + sanitize_token_count(self.cache_read_tokens)
    }

    /// Total session tokens (total input + output; thinking tokens are reported
    /// separately to avoid double-counting provider totals that include them in
    /// output tokens).
    pub fn total_tokens(&self) -> f64 {
        self.total_input_tokens() + sanitize_token_count(self.output_tokens)
    }

    /// Prompt cache hit rate as a percentage (`0.0..=100.0`), or `None` when
    /// there are no input tokens.
    pub fn cache_hit_rate(&self) -> Option<f64> {
        let total_input = self.total_input_tokens();
        (total_input > 0.0)
            .then(|| (sanitize_token_count(self.cache_read_tokens) / total_input) * 100.0)
    }

    /// Cache write share of total input tokens as a percentage (`0.0..=100.0`),
    /// or `None` when there are no input tokens.
    pub fn cache_creation_rate(&self) -> Option<f64> {
        let total_input = self.total_input_tokens();
        (total_input > 0.0)
            .then(|| (sanitize_token_count(self.cache_creation_tokens) / total_input) * 100.0)
    }

    /// Uncached input share of total input tokens as a percentage (`0.0..=100.0`),
    /// or `None` when there are no input tokens.
    pub fn uncached_input_rate(&self) -> Option<f64> {
        let total_input = self.total_input_tokens();
        (total_input > 0.0).then(|| (sanitize_token_count(self.input_tokens) / total_input) * 100.0)
    }

    /// Whether any non-zero token usage was recorded.
    pub fn has_usage(&self) -> bool {
        self.total_tokens() > 0.0 || sanitize_token_count(self.thinking_tokens) > 0.0
    }
}

/// Session summary for list view
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    /// Session UUID
    pub id: String,
    /// Session title
    pub title: String,
    /// Project directory name
    pub project: String,
    /// Model used
    pub model: String,
    /// Last modified timestamp in milliseconds
    pub modified_at: f64,
    /// Token usage
    pub token_usage: TokenUsage,
    /// Inclusive token usage including child/subagent sessions, when present and
    /// different from `token_usage`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusive_token_usage: Option<TokenUsage>,
    /// Full path to the session files (without extension)
    pub path: String,
}

/// One row of a session's usage breakdown.
///
/// Some harnesses book work the transcript never shows under its own label:
/// Hermes splits the conversation from auxiliary calls (`approval`,
/// `title_generation`, `vision`, `background_review`, `compression`), OMP does
/// the same for judge / probe calls (`role` + `purpose`). Both map onto this
/// shape so the GUI and TUI can render one shared widget.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsageBreakdown {
    /// Stable machine label (`""` = the conversation itself). The UI
    /// translates the labels it knows and otherwise shows the raw value.
    pub label: String,
    /// Optional human hint shown after the label (e.g. OMP's `role`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub model: String,
    pub model_provider: String,
    /// API calls attributed to this row, when the harness records it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_count: Option<u32>,
    pub token_usage: TokenUsage,
    /// Cost attributed to this row, when the harness records it.
    #[serde(default)]
    pub cost: f64,
}

impl SessionUsageBreakdown {
    /// Token total of the auxiliary rows only — the part of the spend the
    /// transcript cannot explain.
    pub fn auxiliary_tokens(rows: &[Self]) -> f64 {
        rows.iter()
            .filter(|row| !row.label.is_empty())
            .map(|row| row.token_usage.total_tokens())
            .sum()
    }

    /// True when the rows carry more than the transcript already shows: some
    /// auxiliary task, or several models in one session. Callers use this to
    /// keep the (collapsed) breakdown out of the UI when it adds nothing.
    pub fn is_informative(rows: &[Self]) -> bool {
        rows.iter().any(|row| !row.label.is_empty()) || rows.len() > 1
    }
}

/// Message content block
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ContentBlock {
    #[serde(rename = "type")]
    pub content_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
}

/// Session message
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionMessage {
    pub id: String,
    pub role: String,
    pub content: Vec<ContentBlock>,
    pub timestamp: String,
}

/// Session detail with messages
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetail {
    pub id: String,
    pub title: String,
    pub project: String,
    pub model: String,
    pub cwd: String,
    pub modified_at: f64,
    pub token_usage: TokenUsage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusive_token_usage: Option<TokenUsage>,
    pub messages: Vec<SessionMessage>,
}

fn parse_token_usage(value: &Value) -> TokenUsage {
    TokenUsage {
        input_tokens: value["inputTokens"].as_f64().unwrap_or(0.0),
        output_tokens: value["outputTokens"].as_f64().unwrap_or(0.0),
        cache_creation_tokens: value["cacheCreationTokens"].as_f64().unwrap_or(0.0),
        cache_read_tokens: value["cacheReadTokens"].as_f64().unwrap_or(0.0),
        thinking_tokens: value["thinkingTokens"].as_f64().unwrap_or(0.0),
    }
}

fn read_session_settings(settings_path: &Path) -> (String, TokenUsage, Option<TokenUsage>) {
    if !settings_path.exists() {
        return ("unknown".to_string(), TokenUsage::default(), None);
    }

    match fs::read_to_string(settings_path) {
        Ok(content) => {
            let json: Value = serde_json::from_str(&content).unwrap_or_default();
            let model = json["model"].as_str().unwrap_or("unknown").to_string();
            let token_usage = parse_token_usage(&json["tokenUsage"]);
            let inclusive_token_usage = json
                .get("inclusiveTokenUsage")
                .filter(|value| value.is_object())
                .map(parse_token_usage)
                .filter(|inclusive| inclusive != &token_usage);
            (model, token_usage, inclusive_token_usage)
        }
        Err(_) => ("unknown".to_string(), TokenUsage::default(), None),
    }
}

fn sessions_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    let config_paths = paths::load_config_paths_for_home(home_dir);
    let factory_dir = paths::get_factory_home_for_home(home_dir, &config_paths)?;
    Ok(factory_dir.join("sessions"))
}

fn system_home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string())
}

pub fn list_session_projects_for_home(home_dir: &Path) -> Result<Vec<SessionProject>, String> {
    let sessions_dir = sessions_dir_for_home(home_dir)?;

    if !sessions_dir.exists() {
        return Ok(Vec::new());
    }

    let mut projects: Vec<SessionProject> = Vec::new();

    let entries = fs::read_dir(&sessions_dir)
        .map_err(|e| format!("Failed to read sessions directory: {e}"))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();

        // Count .jsonl files (sessions)
        let session_count = fs::read_dir(&path)
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .is_some_and(|s| s == "jsonl")
                    })
                    .count() as u32
            })
            .unwrap_or(0);

        if session_count == 0 {
            continue;
        }

        let modified_at = fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as f64)
            .unwrap_or(0.0);

        projects.push(SessionProject {
            name,
            path: path.to_string_lossy().to_string(),
            session_count,
            modified_at,
        });
    }

    projects.sort_by(|a, b| {
        b.modified_at
            .partial_cmp(&a.modified_at)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    Ok(projects)
}

pub fn list_session_projects() -> Result<Vec<SessionProject>, String> {
    list_session_projects_for_home(&system_home_dir()?)
}

pub fn list_sessions_page_for_home(
    home_dir: &Path,
    project: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<SessionSummary>, String> {
    let sessions_dir = sessions_dir_for_home(home_dir)?;

    if !sessions_dir.exists() {
        return Ok(SessionListPage {
            items: Vec::new(),
            total: 0,
            next_offset: 0,
            has_more: false,
        });
    }

    let project_dirs: Vec<PathBuf> = if let Some(proj) = project {
        vec![sessions_dir.join(proj)]
    } else {
        fs::read_dir(&sessions_dir)
            .map_err(|e| format!("Failed to read sessions directory: {e}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect()
    };

    // Collect candidate JSONL paths + cheap mtime first so page 1 only opens
    // the newest `limit` session files instead of parsing the entire directory.
    let mut candidates: Vec<(PathBuf, PathBuf, String, f64)> = Vec::new();
    for project_dir in project_dirs {
        if !project_dir.exists() || !project_dir.is_dir() {
            continue;
        }
        let project_name = project_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let Ok(entries) = fs::read_dir(&project_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("jsonl") {
                continue;
            }
            let modified_at = file_modified_at_ms(&path);
            candidates.push((project_dir.clone(), path, project_name.clone(), modified_at));
        }
    }

    candidates.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));

    let total = candidates.len();
    let end = offset.saturating_add(limit).min(total);
    let mut items = Vec::with_capacity(end.saturating_sub(offset));

    if offset < total {
        for (project_dir, path, project_name, modified_at) in &candidates[offset..end] {
            let session_id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let settings_path = project_dir.join(format!("{session_id}.settings.json"));
            let build = || -> Result<SessionSummary, String> {
                let (model, token_usage, inclusive_token_usage) =
                    read_session_settings(&settings_path);

                // Read first line of jsonl for session title
                let title = match fs::File::open(path) {
                    Ok(file) => {
                        let reader = BufReader::new(file);
                        if let Some(Ok(line)) = reader.lines().next() {
                            let json: Value = serde_json::from_str(&line).unwrap_or_default();
                            json["sessionTitle"]
                                .as_str()
                                .or_else(|| json["title"].as_str())
                                .unwrap_or("Untitled")
                                .to_string()
                        } else {
                            "Untitled".to_string()
                        }
                    }
                    Err(_) => "Untitled".to_string(),
                };

                Ok(SessionSummary {
                    id: session_id.clone(),
                    title,
                    project: project_name.clone(),
                    model,
                    modified_at: *modified_at,
                    token_usage,
                    inclusive_token_usage,
                    path: path.with_extension("").to_string_lossy().to_string(),
                })
            };

            let summary = match file_fingerprint(path) {
                Some(fp) => droid_summary_cache()
                    .get_or_try_insert_with(
                        (path.clone(), fp, file_fingerprint(&settings_path)),
                        build,
                    )
                    .unwrap_or_else(|_| build().expect("infallible summary")),
                None => build().expect("infallible summary"),
            };
            items.push(summary);
        }
    }

    Ok(SessionListPage {
        items,
        total: total as u32,
        next_offset: end as u32,
        has_more: end < total,
    })
}

pub fn list_sessions_page(
    project: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<SessionListPage<SessionSummary>, String> {
    list_sessions_page_for_home(&system_home_dir()?, project, offset, limit)
}

pub fn list_sessions_for_home(
    home_dir: &Path,
    project: Option<&str>,
) -> Result<Vec<SessionSummary>, String> {
    Ok(list_sessions_page_for_home(home_dir, project, 0, usize::MAX)?.items)
}

pub fn list_sessions(project: Option<&str>) -> Result<Vec<SessionSummary>, String> {
    list_sessions_for_home(&system_home_dir()?, project)
}

pub fn get_session_detail_for_home(
    home_dir: &Path,
    session_path: &str,
) -> Result<SessionDetail, String> {
    let jsonl_path = PathBuf::from(format!("{session_path}.jsonl"));
    let settings_path = PathBuf::from(format!("{session_path}.settings.json"));

    if !jsonl_path.exists() {
        return Err("Session file not found".to_string());
    }

    match file_fingerprint(&jsonl_path) {
        Some(fp) => droid_detail_cache().get_or_try_insert_with(
            (jsonl_path.clone(), fp, file_fingerprint(&settings_path)),
            || read_session_detail_uncached(home_dir, &jsonl_path, &settings_path),
        ),
        None => read_session_detail_uncached(home_dir, &jsonl_path, &settings_path),
    }
}

fn read_session_detail_uncached(
    _home_dir: &Path,
    jsonl_path: &Path,
    settings_path: &Path,
) -> Result<SessionDetail, String> {
    let project = jsonl_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let (model, token_usage, inclusive_token_usage) = read_session_settings(settings_path);

    let modified_at = fs::metadata(jsonl_path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);

    let file =
        fs::File::open(jsonl_path).map_err(|e| format!("Failed to open session file: {e}"))?;
    let reader = BufReader::new(file);

    let mut id = String::new();
    let mut title = String::from("Untitled");
    let mut cwd = String::new();
    let mut messages: Vec<SessionMessage> = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };

        let json: Value = match serde_json::from_str(&line) {
            Ok(j) => j,
            Err(_) => continue,
        };

        let msg_type = json["type"].as_str().unwrap_or("");

        match msg_type {
            "session_start" => {
                id = json["id"].as_str().unwrap_or("").to_string();
                title = json["sessionTitle"]
                    .as_str()
                    .or_else(|| json["title"].as_str())
                    .unwrap_or("Untitled")
                    .to_string();
                cwd = json["cwd"].as_str().unwrap_or("").to_string();
            }
            "message" => {
                let msg_id = json["id"].as_str().unwrap_or("").to_string();
                let timestamp = json["timestamp"].as_str().unwrap_or("").to_string();
                let role = json["message"]["role"].as_str().unwrap_or("").to_string();

                let content_arr = json["message"]["content"].as_array();
                let mut content_blocks: Vec<ContentBlock> = Vec::new();

                if let Some(arr) = content_arr {
                    for item in arr {
                        let content_type = item["type"].as_str().unwrap_or("text").to_string();
                        let text = item["text"].as_str().map(|s| s.to_string());
                        let thinking = item["thinking"].as_str().map(|s| s.to_string());

                        // Skip tool_use and tool_result for cleaner display
                        if content_type == "tool_use" || content_type == "tool_result" {
                            continue;
                        }

                        content_blocks.push(ContentBlock {
                            content_type,
                            text,
                            thinking,
                        });
                    }
                }

                if !content_blocks.is_empty() {
                    messages.push(SessionMessage {
                        id: msg_id,
                        role,
                        content: content_blocks,
                        timestamp,
                    });
                }
            }
            _ => {}
        }
    }

    Ok(SessionDetail {
        id,
        title,
        project,
        model,
        cwd,
        modified_at,
        token_usage,
        inclusive_token_usage,
        messages,
    })
}

pub fn get_session_detail(session_path: &str) -> Result<SessionDetail, String> {
    let _home_dir = system_home_dir()?;
    get_session_detail_for_home(&_home_dir, session_path)
}

pub fn delete_session_for_home(home_dir: &Path, session_path: &str) -> Result<(), String> {
    let sessions_dir = sessions_dir_for_home(home_dir)?;
    // Safety guard: only delete files inside the Droid sessions directory.
    let jsonl_path = crate::storage::canonicalize_within(
        &sessions_dir,
        Path::new(&format!("{session_path}.jsonl")),
    )
    .map_err(|_| "Session file not found".to_string())?;
    if !jsonl_path.is_file() {
        return Err("Session file not found".to_string());
    }
    let settings_path = jsonl_path.with_extension("settings.json");

    fs::remove_file(&jsonl_path).map_err(|e| format!("Failed to delete session: {e}"))?;
    if settings_path.exists() {
        let _ = fs::remove_file(&settings_path);
    }

    Ok(())
}

pub fn delete_session(session_path: &str) -> Result<(), String> {
    delete_session_for_home(&system_home_dir()?, session_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_session(home: &Path, id: &str) -> PathBuf {
        let dir = home.join(".factory/sessions/-work-repo");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{id}.jsonl")), "{}\n").unwrap();
        fs::write(dir.join(format!("{id}.settings.json")), "{}").unwrap();
        dir.join(id)
    }

    #[test]
    fn delete_removes_session_and_settings_files() {
        let temp = TempDir::new().unwrap();
        let base = write_session(temp.path(), "abc");

        delete_session_for_home(temp.path(), &base.to_string_lossy()).unwrap();

        assert!(!base.with_extension("jsonl").exists());
        assert!(!base.with_extension("settings.json").exists());
    }

    #[test]
    fn delete_rejects_paths_outside_sessions_dir() {
        let temp = TempDir::new().unwrap();
        write_session(temp.path(), "abc");
        let outside = temp.path().join("notes.jsonl");
        fs::write(&outside, "x").unwrap();

        let direct = temp.path().join("notes");
        let traversal = temp.path().join(".factory/sessions/../../notes");
        for path in [direct, traversal] {
            let err = delete_session_for_home(temp.path(), &path.to_string_lossy()).unwrap_err();
            assert!(err.contains("not found"));
        }
        assert!(outside.exists());
    }

    #[test]
    fn token_usage_calculates_totals_and_cache_rates() {
        let usage = TokenUsage {
            input_tokens: 100.0,
            output_tokens: 50.0,
            cache_creation_tokens: 200.0,
            cache_read_tokens: 700.0,
            thinking_tokens: 25.0,
        };

        assert_eq!(usage.total_input_tokens(), 1000.0);
        assert_eq!(usage.total_tokens(), 1050.0);
        assert!((usage.cache_hit_rate().unwrap() - 70.0).abs() < 1e-6);
        assert!((usage.cache_creation_rate().unwrap() - 20.0).abs() < 1e-6);
        assert!((usage.uncached_input_rate().unwrap() - 10.0).abs() < 1e-6);
        assert!(usage.has_usage());

        let empty = TokenUsage::default();
        assert_eq!(empty.total_input_tokens(), 0.0);
        assert_eq!(empty.total_tokens(), 0.0);
        assert_eq!(empty.cache_hit_rate(), None);
        assert_eq!(empty.cache_creation_rate(), None);
        assert_eq!(empty.uncached_input_rate(), None);
        assert!(!empty.has_usage());
    }

    #[test]
    fn list_and_detail_parse_inclusive_token_usage_only_when_different() {
        let temp = TempDir::new().unwrap();
        let dir = temp.path().join(".factory/sessions/-work-repo");
        fs::create_dir_all(&dir).unwrap();

        let same_base = dir.join("same");
        fs::write(
            dir.join("same.jsonl"),
            r#"{"type":"session_start","id":"same","sessionTitle":"Same","cwd":"/work/repo"}"#,
        )
        .unwrap();
        fs::write(
            dir.join("same.settings.json"),
            r#"{
                "model": "claude-opus",
                "tokenUsage": { "inputTokens": 100, "outputTokens": 20, "cacheCreationTokens": 50, "cacheReadTokens": 850, "thinkingTokens": 10 },
                "inclusiveTokenUsage": { "inputTokens": 100, "outputTokens": 20, "cacheCreationTokens": 50, "cacheReadTokens": 850, "thinkingTokens": 10 }
            }"#,
        )
        .unwrap();

        let diff_base = dir.join("diff");
        fs::write(
            dir.join("diff.jsonl"),
            r#"{"type":"session_start","id":"diff","sessionTitle":"With Subagents","cwd":"/work/repo"}"#,
        )
        .unwrap();
        fs::write(
            dir.join("diff.settings.json"),
            r#"{
                "model": "claude-opus",
                "tokenUsage": { "inputTokens": 100, "outputTokens": 20, "cacheCreationTokens": 50, "cacheReadTokens": 850, "thinkingTokens": 10 },
                "inclusiveTokenUsage": { "inputTokens": 200, "outputTokens": 40, "cacheCreationTokens": 50, "cacheReadTokens": 1750, "thinkingTokens": 30 }
            }"#,
        )
        .unwrap();

        let sessions = list_sessions_for_home(temp.path(), None).unwrap();
        let same_summary = sessions.iter().find(|s| s.id == "same").unwrap();
        assert!(same_summary.inclusive_token_usage.is_none());

        let diff_summary = sessions.iter().find(|s| s.id == "diff").unwrap();
        let inc = diff_summary.inclusive_token_usage.as_ref().unwrap();
        assert_eq!(inc.cache_read_tokens, 1750.0);

        let same_detail =
            get_session_detail_for_home(temp.path(), &same_base.to_string_lossy()).unwrap();
        assert!(same_detail.inclusive_token_usage.is_none());

        let diff_detail =
            get_session_detail_for_home(temp.path(), &diff_base.to_string_lossy()).unwrap();
        assert_eq!(
            diff_detail
                .inclusive_token_usage
                .as_ref()
                .unwrap()
                .total_tokens(),
            2040.0
        );
    }
}
