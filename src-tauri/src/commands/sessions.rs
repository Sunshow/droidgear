//! Sessions management commands (Tauri wrappers + watcher).
//!
//! Listing/parsing logic lives in `droidgear-core`. The watcher remains in the Tauri layer.

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::session_cache::SessionListPage;
pub use droidgear_core::sessions::{SessionDetail, SessionProject, SessionSummary};

fn sessions_dir() -> Result<PathBuf, String> {
    Ok(droidgear_core::paths::get_factory_home()?.join("sessions"))
}

/// Lists all session projects from ~/.factory/sessions directory.
#[tauri::command]
#[specta::specta]
pub async fn list_session_projects() -> Result<Vec<SessionProject>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::sessions::list_session_projects)
        .await
        .map_err(|e| format!("Session project listing task failed: {e}"))?
}

/// Lists all sessions, optionally filtered by project.
#[tauri::command]
#[specta::specta]
pub async fn list_sessions(project: Option<String>) -> Result<Vec<SessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::sessions::list_sessions(project.as_deref())
    })
    .await
    .map_err(|e| format!("Session listing task failed: {e}"))?
}

/// Lists a paginated slice of sessions, optionally filtered by project.
#[tauri::command]
#[specta::specta]
pub async fn list_sessions_page(
    project: Option<String>,
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<SessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::sessions::list_sessions_page(
            project.as_deref(),
            offset as usize,
            limit as usize,
        )
    })
    .await
    .map_err(|e| format!("Session page listing task failed: {e}"))?
}

/// Gets detailed session information including messages.
#[tauri::command]
#[specta::specta]
pub async fn get_session_detail(session_path: String) -> Result<SessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::sessions::get_session_detail(&session_path)
    })
    .await
    .map_err(|e| format!("Session detail task failed: {e}"))?
}

/// Deletes a session by removing its .jsonl and .settings.json files.
#[tauri::command]
#[specta::specta]
pub async fn delete_session(session_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::sessions::delete_session(&session_path)
    })
    .await
    .map_err(|e| format!("Session deletion task failed: {e}"))?
}

/// State for the sessions file watcher
pub struct SessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

/// Starts watching the sessions directory for changes.
#[tauri::command]
#[specta::specta]
pub async fn start_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<SessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

/// Stops watching the sessions directory.
#[tauri::command]
#[specta::specta]
pub async fn stop_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<SessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}
