//! Playground chat models, conversations and protocol clients.
//!
//! Supports four upstream protocols:
//!
//! - `chat`: OpenAI ChatCompletions (`/v1/chat/completions`).
//! - `responses`: OpenAI Responses (`/v1/responses`).
//! - `anthropic`: Anthropic Messages (`/v1/messages`).
//! - `google`: Gemini native (`/v1beta/models/{model}:streamGenerateContent`
//!   with SSE).
//!
//! Every protocol streams its response as Server-Sent Events. The core layer
//! normalizes text, reasoning and token usage and reports them through a
//! callback; the Tauri wrapper forwards those deltas to the frontend as
//! events. A oneshot receiver lets the wrapper cancel an in-flight request.
//! Models, conversations and custom-endpoint secrets live next to the video
//! and image files under `~/.droidgear/playground/`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use specta::Type;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::oneshot;

use crate::channel_import::has_version_path;
use crate::playground::{self, authorized, format_api_error, snippet, ResolvedSource};

const CHAT_MODELS_FILE: &str = "chat_models.json";
const CHAT_CONVERSATIONS_FILE: &str = "chat_conversations.json";
const CHAT_SECRETS_FILE: &str = "chat_secrets.json";
const CHAT_TIMEOUT: Duration = Duration::from_secs(300);

// ============================================================================
// Types
// ============================================================================

/// Chat wire protocol used by a playground model.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ChatProtocol {
    /// OpenAI ChatCompletions (`/v1/chat/completions`).
    #[default]
    Chat,
    /// OpenAI Responses (`/v1/responses`).
    Responses,
    /// Anthropic Messages (`/v1/messages`).
    Anthropic,
    /// Gemini native `:streamGenerateContent` SSE.
    Google,
}

/// Where a chat model gets its endpoint and credentials.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChatSource {
    /// Reuse an existing channel. `token_id` is the token selected when the
    /// model was imported; `None` lets the resolver pick the first active one.
    Channel {
        #[serde(rename = "channelId")]
        channel_id: String,
        #[serde(rename = "tokenId")]
        token_id: Option<f64>,
    },
    /// A standalone endpoint with its own API key.
    Custom {
        #[serde(rename = "baseUrl")]
        base_url: String,
        #[serde(rename = "apiKey")]
        api_key: String,
    },
}

/// A chat model configured for the playground.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChatModel {
    pub id: String,
    pub name: String,
    pub model_id: String,
    pub source: ChatSource,
    pub protocol: ChatProtocol,
}

/// Role of a conversation message or a request message.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChatMessageRole {
    User,
    Assistant,
}

/// Lifecycle of one assistant answer. `streaming` only survives in a saved
/// file when the app closed mid-response; loading marks it failed.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChatMessageStatus {
    Streaming,
    Completed,
    Failed,
}

/// Token usage reported by the upstream.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// One persisted message in a playground conversation.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub role: ChatMessageRole,
    pub content: String,
    pub reasoning: Option<String>,
    pub status: ChatMessageStatus,
    pub error: Option<String>,
    pub model_id: Option<String>,
    pub model_name: Option<String>,
    pub created_at: i64,
    pub completed_at: Option<i64>,
    pub usage: Option<ChatUsage>,
    pub finish_reason: Option<String>,
}

/// A persisted playground chat conversation.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChatConversation {
    pub id: String,
    pub title: String,
    pub model_id: String,
    pub model_name: String,
    pub system_prompt: String,
    pub extra_json: String,
    pub messages: Vec<ChatMessage>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// One message sent to the upstream.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatRequestMessage {
    pub role: ChatMessageRole,
    pub content: String,
}

/// Normalized result of one chat request.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatCompletionResult {
    pub content: String,
    pub reasoning: Option<String>,
    pub usage: Option<ChatUsage>,
    pub finish_reason: Option<String>,
    /// True when the request was stopped locally before the upstream finished.
    pub stopped: bool,
}

/// Incremental update emitted while a response streams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatDelta {
    Text(String),
    Reasoning(String),
    Usage(ChatUsage),
}

type ChatDeltaSink<'a> = &'a mut (dyn FnMut(ChatDelta) + Send);

// ============================================================================
// Paths and persistence
// ============================================================================

pub fn chat_models_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(CHAT_MODELS_FILE)
}

pub fn chat_conversations_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(CHAT_CONVERSATIONS_FILE)
}

pub fn chat_secrets_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(CHAT_SECRETS_FILE)
}

/// Loads playground chat models, merging custom-endpoint API keys back in.
pub fn load_chat_models() -> Result<Vec<ChatModel>, String> {
    load_chat_models_for_home(&crate::paths::get_home_dir()?)
}

pub fn load_chat_models_for_home(home: &Path) -> Result<Vec<ChatModel>, String> {
    let path = chat_models_path_for_home(home);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read chat models file: {e}"))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut models: Vec<ChatModel> = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse chat models file: {e}"))?;
    let secrets = load_secrets_for_home(home);
    for model in &mut models {
        if let ChatSource::Custom { api_key, .. } = &mut model.source {
            if let Some(secret) = secrets.get(&model.id) {
                *api_key = secret.clone();
            }
        }
    }
    Ok(models)
}

/// Saves playground chat models. Custom-endpoint API keys are stripped from
/// the model file and written to an owner-only secrets file instead.
pub fn save_chat_models(models: &[ChatModel]) -> Result<(), String> {
    save_chat_models_for_home(&crate::paths::get_home_dir()?, models)
}

pub fn save_chat_models_for_home(home: &Path, models: &[ChatModel]) -> Result<(), String> {
    let mut sanitized = models.to_vec();
    let mut secrets = HashMap::new();
    for model in &mut sanitized {
        if let ChatSource::Custom { api_key, .. } = &mut model.source {
            let trimmed = api_key.trim();
            if !trimmed.is_empty() {
                secrets.insert(model.id.clone(), trimmed.to_string());
            }
            api_key.clear();
        }
    }

    let dir = playground::playground_dir(home);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create playground directory: {e}"))?;

    playground::write_secrets(&chat_secrets_path_for_home(home), &secrets, "chat")?;
    playground::write_json(&chat_models_path_for_home(home), &sanitized, "chat models")
}

/// Loads persisted playground chat conversations.
pub fn load_chat_conversations() -> Result<Vec<ChatConversation>, String> {
    load_chat_conversations_for_home(&crate::paths::get_home_dir()?)
}

pub fn load_chat_conversations_for_home(home: &Path) -> Result<Vec<ChatConversation>, String> {
    let path = chat_conversations_path_for_home(home);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)
        .map_err(|error| format!("Failed to read chat conversations file: {error}"))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut conversations: Vec<ChatConversation> = serde_json::from_str(&content)
        .map_err(|error| format!("Failed to parse chat conversations file: {error}"))?;
    conversations.retain(|conversation| validate_conversation_id(&conversation.id).is_ok());
    Ok(conversations)
}

/// Persists playground chat conversations. Conversations never hold API keys,
/// so they are written as-is.
pub fn save_chat_conversations(conversations: &[ChatConversation]) -> Result<(), String> {
    save_chat_conversations_for_home(&crate::paths::get_home_dir()?, conversations)
}

pub fn save_chat_conversations_for_home(
    home: &Path,
    conversations: &[ChatConversation],
) -> Result<(), String> {
    let dir = playground::playground_dir(home);
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create playground directory: {error}"))?;
    playground::write_json(
        &chat_conversations_path_for_home(home),
        conversations,
        "chat conversations",
    )
}

fn load_secrets_for_home(home: &Path) -> HashMap<String, String> {
    playground::read_secrets(&chat_secrets_path_for_home(home), "Chat")
}

fn validate_conversation_id(conversation_id: &str) -> Result<(), String> {
    if conversation_id.is_empty() {
        return Err("Conversation ID is empty.".to_string());
    }
    if conversation_id.len() > 120
        || !conversation_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("Conversation ID contains unsupported characters.".to_string());
    }
    Ok(())
}

// ============================================================================
// Source, URLs and request bodies
// ============================================================================

async fn resolve_source(model: &ChatModel) -> Result<ResolvedSource, String> {
    match &model.source {
        ChatSource::Custom { base_url, api_key } => {
            playground::resolve_custom_source(base_url, api_key)
        }
        ChatSource::Channel {
            channel_id,
            token_id,
        } => playground::resolve_channel_source(channel_id, *token_id).await,
    }
}

fn trimmed(base: &str) -> &str {
    base.trim().trim_end_matches('/')
}

/// Base URL ending at `/v1` for OpenAI-style endpoints. Accepts a root, a
/// `/v1` base, or an endpoint URL copied from the docs.
fn openai_api_base(base: &str) -> String {
    let base = trimmed(base);
    for suffix in [
        "/v1/chat/completions",
        "/chat/completions",
        "/v1/responses",
        "/responses",
    ] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            return openai_api_base(stripped);
        }
    }
    // `/v1` is the usual OpenAI base. `/openai` is Google's OpenAI-compatible
    // base (`/v1beta/openai`), which already carries its version. Any other
    // versioned base (e.g. Volcano Ark `/api/v3`) is kept as-is.
    if base.ends_with("/v1") || base.ends_with("/openai") || has_version_path(base) {
        base.to_string()
    } else {
        format!("{base}/v1")
    }
}

/// Base URL ending at `/v1` for the Anthropic Messages endpoint.
fn anthropic_api_base(base: &str) -> String {
    let base = trimmed(base);
    let base = base
        .strip_suffix("/v1/messages")
        .or_else(|| base.strip_suffix("/messages"))
        .unwrap_or(base)
        .trim_end_matches('/');
    if base.ends_with("/v1") || has_version_path(base) {
        base.to_string()
    } else {
        format!("{base}/v1")
    }
}

/// Base URL ending at the Google API version (`/v1beta` by default).
fn google_api_base(base: &str) -> String {
    let base = trimmed(base);
    let base = if let Some(index) = base.find("/models/") {
        &base[..index]
    } else {
        base.strip_suffix("/models").unwrap_or(base)
    };
    if base.ends_with("/v1beta") || base.ends_with("/v1") || has_version_path(base) {
        base.to_string()
    } else {
        format!("{base}/v1beta")
    }
}

fn google_model_segment(model: &str) -> Result<String, String> {
    let model = model.trim().trim_start_matches("models/");
    if model.is_empty() {
        return Err("This model has no model ID. Edit it in Manage models.".to_string());
    }
    if model.contains(['?', '#', ' ']) {
        return Err(
            "The model ID contains characters that cannot be used in a Google URL.".to_string(),
        );
    }
    if model.contains(':') {
        return Err(
            "Use the bare model ID for Google models (without :streamGenerateContent).".to_string(),
        );
    }
    Ok(model.to_string())
}

fn google_stream_url(base: &str, model: &str) -> Result<String, String> {
    Ok(format!(
        "{}/models/{}:streamGenerateContent?alt=sse",
        google_api_base(base),
        google_model_segment(model)?
    ))
}

/// Gemini expects `x-goog-api-key`; New API style gateways usually accept the
/// bearer token too. Send both, skipping empty values.
fn google_authorized(request: reqwest::RequestBuilder, api_key: &str) -> reqwest::RequestBuilder {
    let request = authorized(request, api_key);
    if api_key.trim().is_empty() {
        request
    } else {
        request.header("x-goog-api-key", api_key.trim())
    }
}

fn role_label(role: ChatMessageRole) -> &'static str {
    match role {
        ChatMessageRole::User => "user",
        ChatMessageRole::Assistant => "assistant",
    }
}

fn google_role_label(role: ChatMessageRole) -> &'static str {
    match role {
        ChatMessageRole::User => "user",
        ChatMessageRole::Assistant => "model",
    }
}

/// Drops empty messages and merges consecutive messages with the same role.
/// Anthropic and Gemini require alternating turns; ChatCompletions and
/// Responses accept the merged turns too.
fn normalize_messages(
    messages: &[ChatRequestMessage],
) -> Result<Vec<(ChatMessageRole, String)>, String> {
    let mut turns: Vec<(ChatMessageRole, String)> = Vec::new();
    for message in messages {
        if message.content.trim().is_empty() {
            continue;
        }
        match turns.last_mut() {
            Some((last_role, content)) if *last_role == message.role => {
                content.push_str("\n\n");
                content.push_str(&message.content);
            }
            _ => turns.push((message.role, message.content.clone())),
        }
    }
    if turns.is_empty() {
        return Err("At least one non-empty message is required.".to_string());
    }
    Ok(turns)
}

fn parse_extra(extra_json: &str) -> Result<Map<String, Value>, String> {
    let extra_json = extra_json.trim();
    if extra_json.is_empty() {
        return Ok(Map::new());
    }
    let value: Value = serde_json::from_str(extra_json)
        .map_err(|error| format!("Advanced parameters must be valid JSON: {error}"))?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err("Advanced parameters must be a JSON object.".to_string()),
    }
}

fn merge_extra(base: &mut Value, extra: &Map<String, Value>, protected: &[&str]) {
    let Some(object) = base.as_object_mut() else {
        return;
    };
    for (key, value) in extra {
        if protected.contains(&key.as_str()) {
            continue;
        }
        object.insert(key.clone(), value.clone());
    }
}

fn build_chat_body(
    model_id: &str,
    turns: &[(ChatMessageRole, String)],
    system_prompt: &str,
    extra: &Map<String, Value>,
) -> Value {
    let mut messages = Vec::new();
    if !system_prompt.is_empty() {
        messages.push(json!({ "role": "system", "content": system_prompt }));
    }
    for (role, content) in turns {
        messages.push(json!({
            "role": role_label(*role),
            "content": content,
        }));
    }

    let mut body = json!({
        "model": model_id,
        "messages": messages,
        "stream": true,
        "stream_options": { "include_usage": true },
    });
    merge_extra(&mut body, extra, &["model", "messages", "stream"]);
    body["model"] = json!(model_id);
    body["messages"] = json!(messages);
    body["stream"] = json!(true);
    body
}

fn build_responses_body(
    model_id: &str,
    turns: &[(ChatMessageRole, String)],
    system_prompt: &str,
    extra: &Map<String, Value>,
) -> Value {
    let input: Vec<Value> = turns
        .iter()
        .map(|(role, content)| {
            json!({
                "role": role_label(*role),
                "content": content,
            })
        })
        .collect();

    let mut body = json!({
        "model": model_id,
        "input": input,
        "stream": true,
    });
    merge_extra(&mut body, extra, &["model", "input", "stream"]);
    body["model"] = json!(model_id);
    body["input"] = json!(input);
    body["stream"] = json!(true);
    if !system_prompt.is_empty() {
        body["instructions"] = json!(system_prompt);
    }
    body
}

fn build_anthropic_body(
    model_id: &str,
    turns: &[(ChatMessageRole, String)],
    system_prompt: &str,
    extra: &Map<String, Value>,
) -> Value {
    let messages: Vec<Value> = turns
        .iter()
        .map(|(role, content)| {
            json!({
                "role": role_label(*role),
                "content": content,
            })
        })
        .collect();

    let mut body = json!({
        "model": model_id,
        "max_tokens": 4096,
        "messages": messages,
        "stream": true,
    });
    merge_extra(&mut body, extra, &["model", "messages", "stream"]);
    body["model"] = json!(model_id);
    body["messages"] = json!(messages);
    body["stream"] = json!(true);
    if !system_prompt.is_empty() {
        body["system"] = json!(system_prompt);
    }
    body
}

fn build_google_body(
    turns: &[(ChatMessageRole, String)],
    system_prompt: &str,
    extra: &Map<String, Value>,
) -> Value {
    let contents: Vec<Value> = turns
        .iter()
        .map(|(role, content)| {
            json!({
                "role": google_role_label(*role),
                "parts": [{ "text": content }],
            })
        })
        .collect();

    let mut body = Value::Object(extra.clone());
    if let Some(object) = body.as_object_mut() {
        object.remove("contents");
        object.insert("contents".to_string(), json!(contents));
        if !system_prompt.is_empty() {
            object.remove("systemInstruction");
            object.insert(
                "systemInstruction".to_string(),
                json!({ "parts": [{ "text": system_prompt }] }),
            );
        }
    }
    body
}

// ============================================================================
// Streaming parser helpers
// ============================================================================

#[derive(Debug, Default)]
struct SseParser {
    buffer: Vec<u8>,
    data_lines: Vec<String>,
}

impl SseParser {
    fn feed(&mut self, chunk: &[u8]) -> Vec<String> {
        self.buffer.extend_from_slice(chunk);
        let mut events = Vec::new();
        while let Some(position) = self.buffer.iter().position(|byte| *byte == b'\n') {
            let mut line: Vec<u8> = self.buffer.drain(..=position).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let line = String::from_utf8_lossy(&line);
            if line.is_empty() {
                if !self.data_lines.is_empty() {
                    events.push(self.data_lines.join("\n"));
                    self.data_lines.clear();
                }
            } else if let Some(rest) = line.strip_prefix("data:") {
                self.data_lines
                    .push(rest.strip_prefix(' ').unwrap_or(rest).to_string());
            }
        }
        events
    }

    fn finish(&mut self) -> Option<String> {
        if !self.buffer.is_empty() {
            let mut rest = std::mem::take(&mut self.buffer);
            if rest.ends_with(b"\r") {
                rest.pop();
            }
            let line = String::from_utf8_lossy(&rest);
            if let Some(data) = line.strip_prefix("data:") {
                self.data_lines
                    .push(data.strip_prefix(' ').unwrap_or(data).to_string());
            }
        }
        if self.data_lines.is_empty() {
            None
        } else {
            Some(std::mem::take(&mut self.data_lines).join("\n"))
        }
    }
}

enum ReadChunk {
    Chunk(Vec<u8>),
    End,
    Cancelled,
}

async fn read_chunk(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
) -> Result<ReadChunk, String> {
    match cancel {
        Some(receiver) => {
            tokio::select! {
                biased;
                _ = receiver => Ok(ReadChunk::Cancelled),
                chunk = response.chunk() => match chunk {
                    Ok(Some(bytes)) => Ok(ReadChunk::Chunk(bytes.to_vec())),
                    Ok(None) => Ok(ReadChunk::End),
                    Err(error) => Err(format!("Failed to read the response stream: {error}")),
                },
            }
        }
        None => match response.chunk().await {
            Ok(Some(bytes)) => Ok(ReadChunk::Chunk(bytes.to_vec())),
            Ok(None) => Ok(ReadChunk::End),
            Err(error) => Err(format!("Failed to read the response stream: {error}")),
        },
    }
}

async fn send_request(
    request: reqwest::RequestBuilder,
    cancel: &mut Option<oneshot::Receiver<()>>,
) -> Result<Option<reqwest::Response>, String> {
    match cancel {
        Some(receiver) => {
            tokio::select! {
                biased;
                _ = receiver => Ok(None),
                response = request.send() => response
                    .map(Some)
                    .map_err(|error| format!("Request failed: {error}")),
            }
        }
        None => request
            .send()
            .await
            .map(Some)
            .map_err(|error| format!("Request failed: {error}")),
    }
}

async fn read_body(
    response: reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
) -> Result<Option<String>, String> {
    match cancel {
        Some(receiver) => {
            tokio::select! {
                biased;
                _ = receiver => Ok(None),
                text = response.text() => text
                    .map(Some)
                    .map_err(|error| format!("Failed to read response body: {error}")),
            }
        }
        None => response
            .text()
            .await
            .map(Some)
            .map_err(|error| format!("Failed to read response body: {error}")),
    }
}

/// Reads SSE events until the stream ends, the handler returns `true`, or the
/// request is cancelled. Returns `true` when cancelled.
async fn consume_sse(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
    mut on_data: impl FnMut(&str) -> Result<bool, String>,
) -> Result<bool, String> {
    let mut parser = SseParser::default();
    loop {
        match read_chunk(response, cancel).await? {
            ReadChunk::Chunk(bytes) => {
                for data in parser.feed(&bytes) {
                    if on_data(&data)? {
                        return Ok(false);
                    }
                }
            }
            ReadChunk::End => {
                if let Some(data) = parser.finish() {
                    on_data(&data)?;
                }
                return Ok(false);
            }
            ReadChunk::Cancelled => return Ok(true),
        }
    }
}

fn parse_stream_json(data: &str) -> Result<Value, String> {
    serde_json::from_str(data)
        .map_err(|error| format!("Failed to parse stream event: {error} ({})", snippet(data)))
}

// ============================================================================
// Response parsing
// ============================================================================

#[derive(Debug, Default)]
struct StreamState {
    content: String,
    reasoning: String,
    usage: Option<ChatUsage>,
    finish_reason: Option<String>,
}

impl StreamState {
    fn result(self, stopped: bool) -> ChatCompletionResult {
        let reasoning = if self.reasoning.trim().is_empty() {
            None
        } else {
            Some(self.reasoning)
        };
        ChatCompletionResult {
            content: self.content,
            reasoning,
            usage: self.usage,
            finish_reason: self.finish_reason,
            stopped,
        }
    }
}

fn no_emit(_delta: ChatDelta) {}

fn push_content(state: &mut StreamState, text: &str, on_delta: ChatDeltaSink<'_>) {
    if text.is_empty() {
        return;
    }
    state.content.push_str(text);
    on_delta(ChatDelta::Text(text.to_string()));
}

fn push_reasoning(state: &mut StreamState, text: &str, on_delta: ChatDeltaSink<'_>) {
    if text.is_empty() {
        return;
    }
    state.reasoning.push_str(text);
    on_delta(ChatDelta::Reasoning(text.to_string()));
}

fn update_usage(state: &mut StreamState, usage: ChatUsage, on_delta: ChatDeltaSink<'_>) {
    state.usage = Some(usage.clone());
    on_delta(ChatDelta::Usage(usage));
}

fn value_as_u32(value: Option<&Value>) -> Option<u32> {
    let value = value?;
    let number = value
        .as_u64()
        .or_else(|| value.as_f64().and_then(|v| (v >= 0.0).then_some(v as u64)))?;
    Some(number.min(u64::from(u32::MAX)) as u32)
}

fn u32_field(object: &Map<String, Value>, keys: &[&str]) -> Option<u32> {
    keys.iter().find_map(|key| value_as_u32(object.get(*key)))
}

fn parse_usage(value: Option<&Value>) -> Option<ChatUsage> {
    let object = value?.as_object()?;
    let prompt = u32_field(object, &["prompt_tokens", "input_tokens"]);
    let completion = u32_field(object, &["completion_tokens", "output_tokens"]);
    let total = u32_field(object, &["total_tokens"]);
    if prompt.is_none() && completion.is_none() && total.is_none() {
        return None;
    }
    let prompt = prompt.unwrap_or(0);
    let completion = completion.unwrap_or(0);
    let total = total.unwrap_or(prompt.saturating_add(completion));
    Some(ChatUsage {
        prompt_tokens: prompt,
        completion_tokens: completion,
        total_tokens: total,
    })
}

fn extract_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => (!text.is_empty()).then(|| text.clone()),
        Value::Object(object) => object
            .get("text")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string),
        Value::Array(items) => {
            let joined = items
                .iter()
                .filter_map(|item| match item {
                    Value::String(text) => Some(text.clone()),
                    Value::Object(object) => object
                        .get("text")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .concat();
            (!joined.is_empty()).then_some(joined)
        }
        _ => None,
    }
}

fn reasoning_from(value: &Value) -> Option<String> {
    ["reasoning_content", "reasoning", "thinking"]
        .iter()
        .find_map(|key| extract_text(value.get(*key)))
}

fn apply_chat_chunk(
    value: &Value,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<(), String> {
    if let Some(error) = value.get("error").and_then(playground::value_message) {
        return Err(error);
    }
    if let Some(choice) = value
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
    {
        if let Some(reason) = choice
            .get("finish_reason")
            .and_then(Value::as_str)
            .filter(|reason| !reason.is_empty())
        {
            state.finish_reason = Some(reason.to_string());
        }
        if let Some(delta) = choice.get("delta").or_else(|| choice.get("message")) {
            if let Some(text) = extract_text(delta.get("content")) {
                push_content(state, &text, on_delta);
            }
            if let Some(reasoning) = reasoning_from(delta) {
                push_reasoning(state, &reasoning, on_delta);
            }
        }
    }
    if let Some(usage) = parse_usage(value.get("usage")) {
        update_usage(state, usage, on_delta);
    }
    Ok(())
}

async fn stream_chat_sse(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    let mut on_data = |data: &str| -> Result<bool, String> {
        if data.trim().is_empty() {
            return Ok(false);
        }
        if data.trim() == "[DONE]" {
            return Ok(true);
        }
        let value = parse_stream_json(data)?;
        apply_chat_chunk(&value, state, on_delta)?;
        Ok(false)
    };
    consume_sse(response, cancel, &mut on_data).await
}

fn merge_anthropic_usage(state: &mut StreamState, value: &Value, on_delta: ChatDeltaSink<'_>) {
    let Some(object) = value.as_object() else {
        return;
    };
    let prompt = u32_field(object, &["input_tokens"]);
    let completion = u32_field(object, &["output_tokens"]);
    if prompt.is_none() && completion.is_none() {
        return;
    }
    let mut usage = state.usage.clone().unwrap_or_default();
    if let Some(prompt) = prompt {
        usage.prompt_tokens = prompt;
    }
    if let Some(completion) = completion {
        usage.completion_tokens = completion;
    }
    usage.total_tokens = usage.prompt_tokens.saturating_add(usage.completion_tokens);
    update_usage(state, usage, on_delta);
}

fn anthropic_error(value: &Value) -> Option<String> {
    value
        .get("error")
        .and_then(playground::value_message)
        .or_else(|| {
            value
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn apply_anthropic_event(
    value: &Value,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    let event_type = value.get("type").and_then(Value::as_str).unwrap_or("");
    match event_type {
        "message_start" => {
            if let Some(usage) = value.pointer("/message/usage") {
                merge_anthropic_usage(state, usage, on_delta);
            }
        }
        "content_block_start" => {
            if let Some(block) = value.get("content_block") {
                match block.get("type").and_then(Value::as_str).unwrap_or("") {
                    "text" => {
                        if let Some(text) = block.get("text").and_then(Value::as_str) {
                            push_content(state, text, on_delta);
                        }
                    }
                    "thinking" => {
                        if let Some(text) = block.get("thinking").and_then(Value::as_str) {
                            push_reasoning(state, text, on_delta);
                        }
                    }
                    _ => {}
                }
            }
        }
        "content_block_delta" => {
            if let Some(delta) = value.get("delta") {
                match delta.get("type").and_then(Value::as_str).unwrap_or("") {
                    "text_delta" => {
                        if let Some(text) = delta.get("text").and_then(Value::as_str) {
                            push_content(state, text, on_delta);
                        }
                    }
                    "thinking_delta" => {
                        if let Some(text) = delta.get("thinking").and_then(Value::as_str) {
                            push_reasoning(state, text, on_delta);
                        }
                    }
                    _ => {}
                }
            }
        }
        "message_delta" => {
            if let Some(reason) = value
                .pointer("/delta/stop_reason")
                .and_then(Value::as_str)
                .filter(|reason| !reason.is_empty())
            {
                state.finish_reason = Some(reason.to_string());
            }
            if let Some(usage) = value.get("usage") {
                merge_anthropic_usage(state, usage, on_delta);
            }
        }
        "message_stop" => return Ok(true),
        "error" => {
            return Err(anthropic_error(value).unwrap_or_else(|| {
                format!(
                    "The upstream returned an error: {}",
                    snippet(&value.to_string())
                )
            }));
        }
        _ => {}
    }
    Ok(false)
}

async fn stream_anthropic_sse(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    let mut on_data = |data: &str| -> Result<bool, String> {
        if data.trim().is_empty() {
            return Ok(false);
        }
        let value = parse_stream_json(data)?;
        apply_anthropic_event(&value, state, on_delta)
    };
    consume_sse(response, cancel, &mut on_data).await
}

fn parse_anthropic_response(value: &Value) -> Result<StreamState, String> {
    if value.get("type").and_then(Value::as_str) == Some("error") {
        return Err(anthropic_error(value).unwrap_or_else(|| {
            format!(
                "The upstream returned an error: {}",
                snippet(&value.to_string())
            )
        }));
    }
    let mut state = StreamState::default();
    if let Some(content) = value.get("content").and_then(Value::as_array) {
        for block in content {
            match block.get("type").and_then(Value::as_str).unwrap_or("") {
                "text" => {
                    if let Some(text) = block.get("text").and_then(Value::as_str) {
                        push_content(&mut state, text, &mut no_emit);
                    }
                }
                "thinking" => {
                    if let Some(text) = block.get("thinking").and_then(Value::as_str) {
                        push_reasoning(&mut state, text, &mut no_emit);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(usage) = value.get("usage") {
        merge_anthropic_usage(&mut state, usage, &mut no_emit);
    }
    if let Some(reason) = value
        .get("stop_reason")
        .and_then(Value::as_str)
        .filter(|reason| !reason.is_empty())
    {
        state.finish_reason = Some(reason.to_string());
    }
    Ok(state)
}

fn is_blocking_finish_reason(reason: &str) -> bool {
    matches!(
        reason,
        "SAFETY"
            | "RECITATION"
            | "BLOCKLIST"
            | "PROHIBITED_CONTENT"
            | "SPII"
            | "IMAGE_SAFETY"
            | "IMAGE_PROHIBITED_CONTENT"
            | "IMAGE_RECITATION"
    )
}

fn parse_google_usage(value: Option<&Value>) -> Option<ChatUsage> {
    let object = value?.as_object()?;
    let prompt = u32_field(object, &["promptTokenCount"]);
    let candidates = u32_field(object, &["candidatesTokenCount"]);
    let thoughts = u32_field(object, &["thoughtsTokenCount"]).unwrap_or(0);
    let total = u32_field(object, &["totalTokenCount"]);
    if prompt.is_none() && candidates.is_none() && total.is_none() {
        return None;
    }
    let prompt = prompt.unwrap_or(0);
    let completion = candidates.unwrap_or(0).saturating_add(thoughts);
    let total = total.unwrap_or(prompt.saturating_add(completion));
    Some(ChatUsage {
        prompt_tokens: prompt,
        completion_tokens: completion,
        total_tokens: total,
    })
}

fn apply_google_response(
    value: &Value,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<(), String> {
    if let Some(error) = value.get("error").and_then(playground::value_message) {
        return Err(error);
    }
    if let Some(reason) = value
        .pointer("/promptFeedback/blockReason")
        .and_then(Value::as_str)
    {
        return Err(format!("The prompt was blocked: {reason}"));
    }
    if let Some(usage) = parse_google_usage(value.get("usageMetadata")) {
        update_usage(state, usage, on_delta);
    }
    if let Some(candidate) = value
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|candidates| candidates.first())
    {
        if let Some(parts) = candidate
            .pointer("/content/parts")
            .and_then(Value::as_array)
        {
            for part in parts {
                let text = part.get("text").and_then(Value::as_str).unwrap_or("");
                if text.is_empty() {
                    continue;
                }
                if part.get("thought").and_then(Value::as_bool) == Some(true) {
                    push_reasoning(state, text, on_delta);
                } else {
                    push_content(state, text, on_delta);
                }
            }
        }
        if let Some(reason) = candidate
            .get("finishReason")
            .and_then(Value::as_str)
            .filter(|reason| !reason.is_empty())
        {
            if is_blocking_finish_reason(reason) {
                return Err(format!("The model stopped with finish reason {reason}."));
            }
            state.finish_reason = Some(reason.to_string());
        }
    }
    Ok(())
}

fn apply_google_payload(
    value: &Value,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<(), String> {
    match value {
        Value::Array(items) => {
            for item in items {
                apply_google_response(item, state, on_delta)?;
            }
            Ok(())
        }
        other => apply_google_response(other, state, on_delta),
    }
}

async fn stream_google_sse(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    let mut on_data = |data: &str| -> Result<bool, String> {
        if data.trim().is_empty() {
            return Ok(false);
        }
        let value = parse_stream_json(data)?;
        apply_google_payload(&value, state, on_delta)?;
        Ok(false)
    };
    consume_sse(response, cancel, &mut on_data).await
}

fn parse_responses_response(value: &Value) -> Result<StreamState, String> {
    if let Some(error) = value.get("error").and_then(playground::value_message) {
        return Err(error);
    }
    let mut state = StreamState::default();
    if let Some(output) = value.get("output").and_then(Value::as_array) {
        for item in output {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "message" => {
                    if let Some(content) = item.get("content").and_then(Value::as_array) {
                        for part in content {
                            if let Some(text) = part.get("text").and_then(Value::as_str) {
                                state.content.push_str(text);
                            }
                        }
                    }
                }
                "reasoning" => {
                    for key in ["summary", "content"] {
                        if let Some(parts) = item.get(key).and_then(Value::as_array) {
                            for part in parts {
                                if let Some(text) = part.get("text").and_then(Value::as_str) {
                                    state.reasoning.push_str(text);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if state.content.is_empty() {
        if let Some(text) = value.get("output_text").and_then(Value::as_str) {
            state.content.push_str(text);
        }
    }
    if let Some(usage) = parse_usage(value.get("usage")) {
        state.usage = Some(usage);
    }
    if let Some(reason) = value
        .pointer("/incomplete_details/reason")
        .and_then(Value::as_str)
        .filter(|reason| !reason.is_empty())
    {
        state.finish_reason = Some(reason.to_string());
    } else if value.get("status").and_then(Value::as_str) == Some("completed") {
        state.finish_reason = Some("stop".to_string());
    }
    Ok(state)
}

fn apply_responses_event(
    value: &Value,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    if let Some(error) = value.get("error").and_then(playground::value_message) {
        return Err(error);
    }
    let event_type = value.get("type").and_then(Value::as_str).unwrap_or("");
    match event_type {
        "response.output_text.delta" => {
            if let Some(delta) = value.get("delta").and_then(Value::as_str) {
                push_content(state, delta, on_delta);
            }
        }
        "response.reasoning_summary_text.delta" | "response.reasoning_text.delta" => {
            if let Some(delta) = value.get("delta").and_then(Value::as_str) {
                push_reasoning(state, delta, on_delta);
            }
        }
        "response.output_text.done" => {
            if state.content.is_empty() {
                if let Some(text) = value.get("text").and_then(Value::as_str) {
                    push_content(state, text, on_delta);
                }
            }
        }
        "response.reasoning_summary_text.done" | "response.reasoning_text.done" => {
            if state.reasoning.is_empty() {
                if let Some(text) = value.get("text").and_then(Value::as_str) {
                    push_reasoning(state, text, on_delta);
                }
            }
        }
        "response.completed" | "response.incomplete" => {
            if let Some(response) = value.get("response") {
                let fallback = parse_responses_response(response)?;
                if state.usage.is_none() {
                    if let Some(usage) = fallback.usage {
                        update_usage(state, usage, on_delta);
                    }
                }
                if state.content.is_empty() && !fallback.content.is_empty() {
                    push_content(state, &fallback.content, on_delta);
                }
                if state.reasoning.is_empty() && !fallback.reasoning.is_empty() {
                    push_reasoning(state, &fallback.reasoning, on_delta);
                }
                if fallback.finish_reason.is_some() {
                    state.finish_reason = fallback.finish_reason;
                }
            }
            return Ok(true);
        }
        "response.failed" => {
            let message = value
                .pointer("/response/error")
                .and_then(playground::value_message)
                .or_else(|| value.get("error").and_then(playground::value_message))
                .unwrap_or_else(|| "The response failed.".to_string());
            return Err(message);
        }
        _ => {}
    }
    Ok(false)
}

async fn stream_responses_sse(
    response: &mut reqwest::Response,
    cancel: &mut Option<oneshot::Receiver<()>>,
    state: &mut StreamState,
    on_delta: ChatDeltaSink<'_>,
) -> Result<bool, String> {
    let mut on_data = |data: &str| -> Result<bool, String> {
        if data.trim().is_empty() {
            return Ok(false);
        }
        let value = parse_stream_json(data)?;
        apply_responses_event(&value, state, on_delta)
    };
    consume_sse(response, cancel, &mut on_data).await
}

fn parse_non_stream_response(protocol: ChatProtocol, value: &Value) -> Result<StreamState, String> {
    match protocol {
        ChatProtocol::Chat => {
            let mut state = StreamState::default();
            apply_chat_chunk(value, &mut state, &mut no_emit)?;
            Ok(state)
        }
        ChatProtocol::Responses => parse_responses_response(value),
        ChatProtocol::Anthropic => parse_anthropic_response(value),
        ChatProtocol::Google => {
            let mut state = StreamState::default();
            apply_google_payload(value, &mut state, &mut no_emit)?;
            Ok(state)
        }
    }
}

// ============================================================================
// Public protocol operation
// ============================================================================

/// Sends one chat request and streams its answer. Deltas are reported through
/// `on_delta`; `cancel` stops the request and returns the partial answer with
/// `stopped` set.
pub async fn stream_chat_completion<F>(
    model: &ChatModel,
    messages: &[ChatRequestMessage],
    system_prompt: &str,
    extra_json: &str,
    mut on_delta: F,
    mut cancel: Option<oneshot::Receiver<()>>,
) -> Result<ChatCompletionResult, String>
where
    F: FnMut(ChatDelta) + Send,
{
    let model_id = model.model_id.trim();
    if model_id.is_empty() {
        return Err("This model has no model ID. Edit it in Manage models.".to_string());
    }
    let turns = normalize_messages(messages)?;
    let extra = parse_extra(extra_json)?;
    let system_prompt = system_prompt.trim();
    let source = resolve_source(model).await?;
    let client = playground::build_client(CHAT_TIMEOUT)?;

    let (url, body) = match model.protocol {
        ChatProtocol::Chat => (
            format!("{}/chat/completions", openai_api_base(&source.base_url)),
            build_chat_body(model_id, &turns, system_prompt, &extra),
        ),
        ChatProtocol::Responses => (
            format!("{}/responses", openai_api_base(&source.base_url)),
            build_responses_body(model_id, &turns, system_prompt, &extra),
        ),
        ChatProtocol::Anthropic => (
            format!("{}/messages", anthropic_api_base(&source.base_url)),
            build_anthropic_body(model_id, &turns, system_prompt, &extra),
        ),
        ChatProtocol::Google => (
            google_stream_url(&source.base_url, model_id)?,
            build_google_body(&turns, system_prompt, &extra),
        ),
    };

    let mut request = client.post(&url).json(&body).timeout(CHAT_TIMEOUT);
    request = match model.protocol {
        ChatProtocol::Chat | ChatProtocol::Responses => authorized(request, &source.api_key),
        ChatProtocol::Anthropic => {
            let request = request.header("anthropic-version", "2023-06-01");
            let request = authorized(request, &source.api_key);
            if source.api_key.trim().is_empty() {
                request
            } else {
                request.header("x-api-key", source.api_key.trim())
            }
        }
        ChatProtocol::Google => google_authorized(request, &source.api_key),
    };

    let Some(mut response) = send_request(request, &mut cancel).await? else {
        return Ok(StreamState::default().result(true));
    };
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format_api_error(status, &body));
    }

    let is_sse = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().contains("text/event-stream"))
        .unwrap_or(false);

    let result = if is_sse {
        let mut state = StreamState::default();
        let cancelled = match model.protocol {
            ChatProtocol::Chat => {
                stream_chat_sse(&mut response, &mut cancel, &mut state, &mut on_delta).await?
            }
            ChatProtocol::Responses => {
                stream_responses_sse(&mut response, &mut cancel, &mut state, &mut on_delta).await?
            }
            ChatProtocol::Anthropic => {
                stream_anthropic_sse(&mut response, &mut cancel, &mut state, &mut on_delta).await?
            }
            ChatProtocol::Google => {
                stream_google_sse(&mut response, &mut cancel, &mut state, &mut on_delta).await?
            }
        };
        state.result(cancelled)
    } else {
        let Some(text) = read_body(response, &mut cancel).await? else {
            return Ok(StreamState::default().result(true));
        };
        let value: Value = serde_json::from_str(&text).map_err(|error| {
            format!(
                "Failed to parse response as JSON: {error} (body: {})",
                snippet(&text)
            )
        })?;
        parse_non_stream_response(model.protocol, &value)?.result(false)
    };

    if !result.stopped
        && result.content.trim().is_empty()
        && result
            .reasoning
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
    {
        return Err("The upstream returned an empty response.".to_string());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    fn custom_model(protocol: ChatProtocol, base_url: &str) -> ChatModel {
        ChatModel {
            id: "cm_1".to_string(),
            name: "Test chat".to_string(),
            model_id: "test-model".to_string(),
            source: ChatSource::Custom {
                base_url: base_url.to_string(),
                api_key: "sk-test".to_string(),
            },
            protocol,
        }
    }

    fn request_message(role: ChatMessageRole, content: &str) -> ChatRequestMessage {
        ChatRequestMessage {
            role,
            content: content.to_string(),
        }
    }

    fn turns() -> Vec<(ChatMessageRole, String)> {
        vec![
            (ChatMessageRole::User, "hello".to_string()),
            (ChatMessageRole::Assistant, "hi".to_string()),
            (ChatMessageRole::User, "how are you?".to_string()),
        ]
    }

    #[test]
    fn urls_normalize_roots_versions_and_endpoints() {
        assert_eq!(
            openai_api_base("https://gateway.example"),
            "https://gateway.example/v1"
        );
        assert_eq!(
            openai_api_base("https://gateway.example/v1/"),
            "https://gateway.example/v1"
        );
        assert_eq!(
            openai_api_base("https://gateway.example/v1/chat/completions"),
            "https://gateway.example/v1"
        );
        assert_eq!(
            openai_api_base("https://gateway.example/v1/responses"),
            "https://gateway.example/v1"
        );
        assert_eq!(
            openai_api_base("https://generativelanguage.googleapis.com/v1beta/openai"),
            "https://generativelanguage.googleapis.com/v1beta/openai"
        );
        assert_eq!(
            openai_api_base("https://ark.cn-beijing.volces.com/api/v3"),
            "https://ark.cn-beijing.volces.com/api/v3"
        );
        assert_eq!(
            anthropic_api_base("https://api.anthropic.com"),
            "https://api.anthropic.com/v1"
        );
        assert_eq!(
            anthropic_api_base("https://gateway.example/v1/messages"),
            "https://gateway.example/v1"
        );
        assert_eq!(
            anthropic_api_base("https://gateway.example/anthropic"),
            "https://gateway.example/anthropic/v1"
        );
    }

    #[test]
    fn google_urls_use_the_sse_action_and_reject_bad_model_ids() {
        assert_eq!(
            google_stream_url("https://generativelanguage.googleapis.com", "gemini-2.5-pro")
                .unwrap(),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse"
        );
        assert_eq!(
            google_stream_url(
                "https://gw.example/v1beta/models",
                "models/gemini-2.5-flash"
            )
            .unwrap(),
            "https://gw.example/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
        );
        assert!(google_stream_url("https://gw.example", "").is_err());
        assert!(google_stream_url("https://gw.example", "gemini x").is_err());
        assert!(google_stream_url("https://gw.example", "gemini:generateContent").is_err());
    }

    #[test]
    fn normalize_messages_merges_adjacent_roles_and_drops_empty_input() {
        let messages = vec![
            request_message(ChatMessageRole::User, "first"),
            request_message(ChatMessageRole::User, "second"),
            request_message(ChatMessageRole::Assistant, "   "),
            request_message(ChatMessageRole::Assistant, "answer"),
        ];
        assert_eq!(
            normalize_messages(&messages).unwrap(),
            vec![
                (ChatMessageRole::User, "first\n\nsecond".to_string()),
                (ChatMessageRole::Assistant, "answer".to_string()),
            ]
        );
        assert!(normalize_messages(&[request_message(ChatMessageRole::User, " ")]).is_err());
    }

    #[test]
    fn chat_body_carries_system_messages_and_merges_extra() {
        let mut extra = Map::new();
        extra.insert("temperature".to_string(), json!(0.2));
        extra.insert("model".to_string(), json!("ignored"));
        extra.insert("messages".to_string(), json!([]));
        extra.insert("stream".to_string(), json!(false));
        let body = build_chat_body("test-model", &turns(), "be brief", &extra);
        assert_eq!(body["model"], "test-model");
        assert_eq!(body["temperature"], 0.2);
        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], json!(true));
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][0]["content"], "be brief");
        assert_eq!(body["messages"][1]["role"], "user");
        assert_eq!(body["messages"][2]["role"], "assistant");
        assert_eq!(body["messages"][3]["content"], "how are you?");
    }

    #[test]
    fn responses_and_anthropic_bodies_map_system_and_history() {
        let mut extra = Map::new();
        extra.insert("temperature".to_string(), json!(0.1));
        let responses = build_responses_body("gpt-5", &turns(), "be brief", &extra);
        assert_eq!(responses["model"], "gpt-5");
        assert_eq!(responses["instructions"], "be brief");
        assert_eq!(responses["stream"], true);
        assert_eq!(responses["input"][0]["role"], "user");
        assert_eq!(responses["input"][1]["role"], "assistant");
        assert_eq!(responses["temperature"], 0.1);

        let mut anthropic_extra = Map::new();
        anthropic_extra.insert("max_tokens".to_string(), json!(1024));
        anthropic_extra.insert("temperature".to_string(), json!(0.3));
        let anthropic = build_anthropic_body("claude-test", &turns(), "be brief", &anthropic_extra);
        assert_eq!(anthropic["model"], "claude-test");
        assert_eq!(anthropic["system"], "be brief");
        assert_eq!(anthropic["max_tokens"], 1024);
        assert_eq!(anthropic["stream"], true);
        assert_eq!(anthropic["messages"][0]["role"], "user");
        assert_eq!(anthropic["messages"][1]["role"], "assistant");
        assert_eq!(anthropic["temperature"], 0.3);
    }

    #[test]
    fn google_body_maps_roles_and_system_instruction() {
        let mut extra = Map::new();
        extra.insert(
            "generationConfig".to_string(),
            json!({ "temperature": 0.4 }),
        );
        extra.insert("contents".to_string(), json!([]));
        let body = build_google_body(&turns(), "be brief", &extra);
        assert_eq!(body["contents"][0]["role"], "user");
        assert_eq!(body["contents"][1]["role"], "model");
        assert_eq!(body["contents"][2]["parts"][0]["text"], "how are you?");
        assert_eq!(body["systemInstruction"]["parts"][0]["text"], "be brief");
        assert_eq!(body["generationConfig"]["temperature"], 0.4);
    }

    #[test]
    fn sse_parser_buffers_partial_lines_and_multiline_data() {
        let mut parser = SseParser::default();
        assert!(parser.feed(b"data: {\"a\"").is_empty());
        assert_eq!(parser.feed(b": 1}\n\n"), vec!["{\"a\": 1}".to_string()]);
        assert_eq!(
            parser.feed(b"data: {\"a\":\ndata: 2}\n\n"),
            vec!["{\"a\":\n2}".to_string()]
        );
        let mut tail = SseParser::default();
        assert_eq!(
            tail.feed(b"event: ping\ndata: [DONE]"),
            Vec::<String>::new()
        );
        assert_eq!(tail.finish(), Some("[DONE]".to_string()));
    }

    #[test]
    fn chat_chunks_read_content_reasoning_finish_and_usage() {
        let mut state = StreamState::default();
        let mut deltas = Vec::new();
        apply_chat_chunk(
            &json!({
                "choices": [{
                    "delta": {
                        "content": "Hello",
                        "reasoning_content": "thinking"
                    }
                }]
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        apply_chat_chunk(
            &json!({
                "choices": [{
                    "delta": { "content": " world" },
                    "finish_reason": "stop"
                }],
                "usage": {
                    "prompt_tokens": 4,
                    "completion_tokens": 2,
                    "total_tokens": 6
                }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        assert_eq!(
            deltas,
            vec![
                ChatDelta::Text("Hello".to_string()),
                ChatDelta::Reasoning("thinking".to_string()),
                ChatDelta::Text(" world".to_string()),
                ChatDelta::Usage(ChatUsage {
                    prompt_tokens: 4,
                    completion_tokens: 2,
                    total_tokens: 6,
                }),
            ]
        );
        let result = state.result(false);
        assert_eq!(result.content, "Hello world");
        assert_eq!(result.reasoning.as_deref(), Some("thinking"));
        assert_eq!(result.finish_reason.as_deref(), Some("stop"));

        let mut state = StreamState::default();
        assert!(apply_chat_chunk(
            &json!({ "error": { "message": "bad key", "code": "401" } }),
            &mut state,
            &mut |_| {},
        )
        .is_err());
    }

    #[test]
    fn chat_response_parses_content_parts_and_reasoning() {
        let state = parse_non_stream_response(
            ChatProtocol::Chat,
            &json!({
                "choices": [{
                    "message": {
                        "content": [
                            { "type": "text", "text": "he" },
                            { "type": "text", "text": "llo" }
                        ],
                        "reasoning": "why"
                    },
                    "finish_reason": "length"
                }],
                "usage": { "prompt_tokens": 1, "completion_tokens": 2, "total_tokens": 3 }
            }),
        )
        .unwrap();
        assert_eq!(state.content, "hello");
        assert_eq!(state.reasoning, "why");
        assert_eq!(state.finish_reason.as_deref(), Some("length"));
    }

    #[test]
    fn anthropic_events_and_responses_parse_text_reasoning_and_usage() {
        let mut state = StreamState::default();
        let mut deltas = Vec::new();
        apply_anthropic_event(
            &json!({
                "type": "message_start",
                "message": {
                    "usage": { "input_tokens": 10, "output_tokens": 1 }
                }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        apply_anthropic_event(
            &json!({
                "type": "content_block_delta",
                "delta": { "type": "thinking_delta", "thinking": "hmm" }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        apply_anthropic_event(
            &json!({
                "type": "content_block_delta",
                "delta": { "type": "text_delta", "text": "hi" }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        apply_anthropic_event(
            &json!({
                "type": "message_delta",
                "delta": { "stop_reason": "end_turn" },
                "usage": { "output_tokens": 4 }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        assert!(
            apply_anthropic_event(&json!({ "type": "message_stop" }), &mut state, &mut |_| {},)
                .unwrap()
        );
        let result = state.result(false);
        assert_eq!(result.content, "hi");
        assert_eq!(result.reasoning.as_deref(), Some("hmm"));
        assert_eq!(
            result.usage,
            Some(ChatUsage {
                prompt_tokens: 10,
                completion_tokens: 4,
                total_tokens: 14,
            })
        );
        assert_eq!(result.finish_reason.as_deref(), Some("end_turn"));

        let mut state = StreamState::default();
        apply_responses_event(
            &json!({
                "type": "response.output_text.delta",
                "delta": "Hi"
            }),
            &mut state,
            &mut |_| {},
        )
        .unwrap();
        apply_responses_event(
            &json!({
                "type": "response.reasoning_summary_text.delta",
                "delta": "plan"
            }),
            &mut state,
            &mut |_| {},
        )
        .unwrap();
        assert!(apply_responses_event(
            &json!({
                "type": "response.completed",
                "response": {
                    "output": [],
                    "usage": {
                        "input_tokens": 2,
                        "output_tokens": 3,
                        "total_tokens": 5
                    }
                }
            }),
            &mut state,
            &mut |_| {},
        )
        .unwrap());
        let result = state.result(false);
        assert_eq!(result.content, "Hi");
        assert_eq!(result.reasoning.as_deref(), Some("plan"));
        assert_eq!(result.usage.unwrap().total_tokens, 5);
    }

    #[test]
    fn google_response_reads_thoughts_usage_and_blocks_safety_stops() {
        let mut state = StreamState::default();
        let mut deltas = Vec::new();
        apply_google_response(
            &json!({
                "candidates": [{
                    "content": {
                        "parts": [
                            { "text": "reason", "thought": true },
                            { "text": "answer" }
                        ]
                    },
                    "finishReason": "STOP"
                }],
                "usageMetadata": {
                    "promptTokenCount": 3,
                    "candidatesTokenCount": 2,
                    "thoughtsTokenCount": 1,
                    "totalTokenCount": 6
                }
            }),
            &mut state,
            &mut |delta| deltas.push(delta),
        )
        .unwrap();
        let result = state.result(false);
        assert_eq!(result.content, "answer");
        assert_eq!(result.reasoning.as_deref(), Some("reason"));
        assert_eq!(
            result.usage,
            Some(ChatUsage {
                prompt_tokens: 3,
                completion_tokens: 3,
                total_tokens: 6,
            })
        );
        assert!(deltas.contains(&ChatDelta::Reasoning("reason".to_string())));
        assert!(deltas.contains(&ChatDelta::Text("answer".to_string())));

        assert!(apply_google_response(
            &json!({ "promptFeedback": { "blockReason": "SAFETY" } }),
            &mut StreamState::default(),
            &mut |_| {},
        )
        .is_err());
        assert!(apply_google_response(
            &json!({
                "candidates": [{ "finishReason": "SAFETY" }]
            }),
            &mut StreamState::default(),
            &mut |_| {},
        )
        .is_err());
    }

    #[test]
    fn extra_parameters_must_be_an_object() {
        assert!(parse_extra("[]").is_err());
        assert!(parse_extra("not json").is_err());
        assert!(parse_extra("{\"temperature\": 0.5}").is_ok());
        assert!(parse_extra("  ").unwrap().is_empty());
    }

    #[test]
    fn persistence_round_trips_models_and_hides_api_keys() {
        let home = tempfile::tempdir().unwrap();
        let model = ChatModel {
            id: "cm_custom".to_string(),
            name: "Custom".to_string(),
            model_id: "gpt-5".to_string(),
            source: ChatSource::Custom {
                base_url: "https://gw.example".to_string(),
                api_key: "sk-secret".to_string(),
            },
            protocol: ChatProtocol::Responses,
        };
        save_chat_models_for_home(home.path(), &[model]).unwrap();

        let raw = fs::read_to_string(chat_models_path_for_home(home.path())).unwrap();
        assert!(!raw.contains("sk-secret"));
        let loaded = load_chat_models_for_home(home.path()).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].protocol, ChatProtocol::Responses);
        match &loaded[0].source {
            ChatSource::Custom { base_url, api_key } => {
                assert_eq!(base_url, "https://gw.example");
                assert_eq!(api_key, "sk-secret");
            }
            other => panic!("unexpected source: {other:?}"),
        }
        let secrets = fs::read_to_string(chat_secrets_path_for_home(home.path())).unwrap();
        assert!(secrets.contains("sk-secret"));
    }

    #[test]
    fn persistence_round_trips_conversations_and_drops_bad_ids() {
        let home = tempfile::tempdir().unwrap();
        let conversation = ChatConversation {
            id: "chat_1".to_string(),
            title: "Hello".to_string(),
            model_id: "cm_1".to_string(),
            model_name: "Test chat".to_string(),
            system_prompt: "be brief".to_string(),
            extra_json: "{\"temperature\":0.2}".to_string(),
            messages: vec![ChatMessage {
                id: "msg_1".to_string(),
                role: ChatMessageRole::Assistant,
                content: "Hi".to_string(),
                reasoning: Some("because".to_string()),
                status: ChatMessageStatus::Completed,
                error: None,
                model_id: Some("cm_1".to_string()),
                model_name: Some("Test chat".to_string()),
                created_at: 1,
                completed_at: Some(2),
                usage: Some(ChatUsage {
                    prompt_tokens: 1,
                    completion_tokens: 2,
                    total_tokens: 3,
                }),
                finish_reason: Some("stop".to_string()),
            }],
            created_at: 1,
            updated_at: 2,
        };
        let mut corrupt = conversation.clone();
        corrupt.id = "../bad".to_string();
        save_chat_conversations_for_home(home.path(), &[conversation, corrupt]).unwrap();

        let loaded = load_chat_conversations_for_home(home.path()).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, "chat_1");
        assert_eq!(loaded[0].system_prompt, "be brief");
        assert_eq!(loaded[0].messages.len(), 1);
        assert_eq!(loaded[0].messages[0].reasoning.as_deref(), Some("because"));
        assert_eq!(
            loaded[0].messages[0].usage,
            Some(ChatUsage {
                prompt_tokens: 1,
                completion_tokens: 2,
                total_tokens: 3,
            })
        );
    }

    fn request_end(buffer: &[u8]) -> Option<(usize, usize)> {
        let index = buffer.windows(4).position(|window| window == b"\r\n\r\n")?;
        let headers = String::from_utf8_lossy(&buffer[..index]).to_string();
        let content_length = headers.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse::<usize>().ok()
            } else {
                None
            }
        })?;
        Some((index + 4, content_length))
    }

    #[test]
    fn creates_a_chat_completion_over_http_with_sse() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let port = listener.local_addr().expect("local addr").port();
        let (sender, receiver) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buffer = Vec::new();
            let mut chunk = [0u8; 2048];
            loop {
                let read = stream.read(&mut chunk).expect("read request");
                assert!(read > 0, "client closed before sending headers");
                buffer.extend_from_slice(&chunk[..read]);
                if let Some((body_start, content_length)) = request_end(&buffer) {
                    while buffer.len() < body_start + content_length {
                        let read = stream.read(&mut chunk).expect("read body");
                        assert!(read > 0, "client closed before sending body");
                        buffer.extend_from_slice(&chunk[..read]);
                    }
                    break;
                }
            }
            sender
                .send(String::from_utf8_lossy(&buffer).to_string())
                .expect("send captured request");

            let events = concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\" world\"},\"finish_reason\":\"stop\"}],",
                "\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":2,\"total_tokens\":3}}\n\n",
                "data: [DONE]\n\n"
            );
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                events.len(),
                events
            );
            stream
                .write_all(response.as_bytes())
                .expect("write response");
        });

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let model = custom_model(ChatProtocol::Chat, &format!("http://127.0.0.1:{port}"));
        let messages = vec![
            request_message(ChatMessageRole::User, "hello"),
            request_message(ChatMessageRole::Assistant, "hi"),
            request_message(ChatMessageRole::User, "how are you?"),
        ];
        let mut deltas = Vec::new();
        let result = runtime
            .block_on(stream_chat_completion(
                &model,
                &messages,
                "be brief",
                "",
                |delta| deltas.push(delta),
                None,
            ))
            .expect("chat completion");

        assert_eq!(result.content, "Hello world");
        assert_eq!(result.finish_reason.as_deref(), Some("stop"));
        assert_eq!(result.usage.unwrap().total_tokens, 3);
        assert_eq!(
            deltas,
            vec![
                ChatDelta::Text("Hello".to_string()),
                ChatDelta::Text(" world".to_string()),
                ChatDelta::Usage(ChatUsage {
                    prompt_tokens: 1,
                    completion_tokens: 2,
                    total_tokens: 3,
                }),
            ]
        );
        let request = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("request");
        server.join().expect("server");
        assert!(request.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"));
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer sk-test"));
        assert!(request.contains(r#""model":"test-model""#));
        assert!(request.contains(r#""stream":true"#));
        assert!(request.contains(r#""role":"system""#));
        assert!(request.contains(r#""content":"be brief""#));
        assert!(request.contains(r#""role":"assistant""#));
    }
}
