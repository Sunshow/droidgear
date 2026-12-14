//! Dsh session history commands (Tauri wrappers + watcher).

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::dsh_sessions::{DshSessionDetail, DshSessionSummary};
pub use droidgear_core::session_cache::SessionListPage;

#[tauri::command]
#[specta::specta]
pub async fn list_dsh_sessions() -> Result<Vec<DshSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::dsh_sessions::list_dsh_sessions)
        .await
        .map_err(|e| format!("Dsh session listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn list_dsh_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<DshSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::dsh_sessions::list_dsh_sessions_page(offset as usize, limit as usize)
    })
    .await
    .map_err(|e| format!("Dsh session page listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_dsh_session_detail(session_path: String) -> Result<DshSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::dsh_sessions::get_dsh_session_detail(&session_path)
    })
    .await
    .map_err(|e| format!("Dsh session detail task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn delete_dsh_session(session_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::dsh_sessions::delete_dsh_session(&session_path)
    })
    .await
    .map_err(|e| format!("Dsh session deletion task failed: {e}"))?
}

pub struct DshSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

#[tauri::command]
#[specta::specta]
pub async fn start_dsh_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = droidgear_core::dsh_sessions::dsh_sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "dsh-sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<DshSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_dsh_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<DshSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}
