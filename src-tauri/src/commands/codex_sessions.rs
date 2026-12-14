//! Codex sessions management commands (Tauri wrappers + watcher).
//!
//! Listing/parsing logic lives in `droidgear-core`. The watcher remains in the Tauri layer.

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::codex_sessions::{
    CodexSessionDetail, CodexSessionProvider, CodexSessionSummary,
};
pub use droidgear_core::session_cache::SessionListPage;

fn codex_sessions_dir() -> Result<PathBuf, String> {
    Ok(droidgear_core::paths::get_codex_home()?.join("sessions"))
}

/// Lists all Codex sessions from `<codex home>/sessions`.
#[tauri::command]
#[specta::specta]
pub async fn list_codex_sessions() -> Result<Vec<CodexSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::codex_sessions::list_codex_sessions)
        .await
        .map_err(|e| format!("Codex session listing task failed: {e}"))?
}

/// Lists a paginated slice of Codex sessions (newest first).
#[tauri::command]
#[specta::specta]
pub async fn list_codex_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<CodexSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::codex_sessions::list_codex_sessions_page(offset as usize, limit as usize)
    })
    .await
    .map_err(|e| format!("Codex session page listing task failed: {e}"))?
}

/// Lists all Codex model providers aggregated from every configured profile.
#[tauri::command]
#[specta::specta]
pub async fn list_codex_session_providers() -> Result<Vec<CodexSessionProvider>, String> {
    tauri::async_runtime::spawn_blocking(
        droidgear_core::codex_sessions::list_codex_session_providers,
    )
    .await
    .map_err(|e| format!("Codex session provider listing task failed: {e}"))?
}

/// Rewrites the `model_provider` of a session file's `session_meta` line.
#[tauri::command]
#[specta::specta]
pub async fn set_codex_session_provider(
    session_path: String,
    provider_id: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::codex_sessions::set_codex_session_provider(&session_path, &provider_id)
    })
    .await
    .map_err(|e| format!("Codex session provider update task failed: {e}"))?
}

/// Gets detailed Codex session information including messages.
#[tauri::command]
#[specta::specta]
pub async fn get_codex_session_detail(session_path: String) -> Result<CodexSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::codex_sessions::get_codex_session_detail(&session_path)
    })
    .await
    .map_err(|e| format!("Codex session detail task failed: {e}"))?
}

/// Deletes a Codex session by removing its .jsonl file.
#[tauri::command]
#[specta::specta]
pub async fn delete_codex_session(session_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::codex_sessions::delete_codex_session(&session_path)
    })
    .await
    .map_err(|e| format!("Codex session deletion task failed: {e}"))?
}

/// State for the codex sessions file watcher
pub struct CodexSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

/// Starts watching the codex sessions directory for changes.
#[tauri::command]
#[specta::specta]
pub async fn start_codex_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = codex_sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "codex-sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<CodexSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

/// Stops watching the codex sessions directory.
#[tauri::command]
#[specta::specta]
pub async fn stop_codex_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<CodexSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}
