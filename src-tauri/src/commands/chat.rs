//! Playground chat commands (Tauri wrappers).
//!
//! Core logic lives in `droidgear-core`.

use droidgear_core::chat::{
    self, ChatCompletionResult, ChatDelta, ChatModel, ChatRequestMessage, ChatUsage,
};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

/// Event name the frontend listens to while a chat response streams.
const CHAT_STREAM_EVENT: &str = "chat-stream";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatStreamEvent {
    request_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage: Option<ChatUsage>,
}

fn pending_requests() -> &'static Mutex<HashMap<String, oneshot::Sender<()>>> {
    static PENDING: OnceLock<Mutex<HashMap<String, oneshot::Sender<()>>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashMap::new()))
}

fn register_request(request_id: &str, sender: oneshot::Sender<()>) -> Result<(), String> {
    let mut pending = pending_requests()
        .lock()
        .map_err(|_| "Failed to lock pending chat requests.".to_string())?;
    pending.insert(request_id.to_string(), sender);
    Ok(())
}

fn take_request(request_id: &str) -> Result<Option<oneshot::Sender<()>>, String> {
    let mut pending = pending_requests()
        .lock()
        .map_err(|_| "Failed to lock pending chat requests.".to_string())?;
    Ok(pending.remove(request_id))
}

/// Loads the chat models configured for the Playground.
#[tauri::command]
#[specta::specta]
pub fn load_chat_models() -> Result<Vec<ChatModel>, String> {
    chat::load_chat_models()
}

/// Persists the chat models configured for the Playground.
#[tauri::command]
#[specta::specta]
pub fn save_chat_models(models: Vec<ChatModel>) -> Result<(), String> {
    chat::save_chat_models(&models)
}

/// Loads persisted Playground chat conversations.
#[tauri::command]
#[specta::specta]
pub fn load_chat_conversations() -> Result<Vec<chat::ChatConversation>, String> {
    chat::load_chat_conversations()
}

/// Persists Playground chat conversations.
#[tauri::command]
#[specta::specta]
pub fn save_chat_conversations(conversations: Vec<chat::ChatConversation>) -> Result<(), String> {
    chat::save_chat_conversations(&conversations)
}

/// Streams one chat completion with the model's configured protocol.
///
/// Text, reasoning and usage deltas are emitted as `chat-stream` events keyed
/// by `request_id`; the command returns the complete answer.
#[tauri::command]
#[specta::specta]
#[allow(clippy::too_many_arguments)]
pub async fn stream_chat_completion(
    app: AppHandle,
    model: ChatModel,
    request_id: String,
    messages: Vec<ChatRequestMessage>,
    system_prompt: String,
    extra_json: String,
) -> Result<ChatCompletionResult, String> {
    let (sender, receiver) = oneshot::channel();
    register_request(&request_id, sender)?;

    let emit_app = app.clone();
    let emit_request_id = request_id.clone();
    let result = chat::stream_chat_completion(
        &model,
        &messages,
        &system_prompt,
        &extra_json,
        move |delta| {
            let event = match delta {
                ChatDelta::Text(text) => ChatStreamEvent {
                    request_id: emit_request_id.clone(),
                    delta: Some(text),
                    reasoning: None,
                    usage: None,
                },
                ChatDelta::Reasoning(text) => ChatStreamEvent {
                    request_id: emit_request_id.clone(),
                    delta: None,
                    reasoning: Some(text),
                    usage: None,
                },
                ChatDelta::Usage(usage) => ChatStreamEvent {
                    request_id: emit_request_id.clone(),
                    delta: None,
                    reasoning: None,
                    usage: Some(usage),
                },
            };
            let _ = emit_app.emit(CHAT_STREAM_EVENT, event);
        },
        Some(receiver),
    )
    .await;

    let _ = take_request(&request_id);
    result
}

/// Stops an in-flight chat completion. Unknown or already-finished request
/// ids are ignored.
#[tauri::command]
#[specta::specta]
pub fn cancel_chat_completion(request_id: String) -> Result<(), String> {
    if let Some(sender) = take_request(&request_id)? {
        let _ = sender.send(());
    }
    Ok(())
}
