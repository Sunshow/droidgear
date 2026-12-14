//! Pi session history commands (Tauri wrappers + watcher).

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::pi_sessions::{PiSessionDetail, PiSessionSummary};
pub use droidgear_core::session_cache::SessionListPage;

#[tauri::command]
#[specta::specta]
pub async fn list_pi_sessions() -> Result<Vec<PiSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::pi_sessions::list_pi_sessions)
        .await
        .map_err(|e| format!("Pi session listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn list_pi_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<PiSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_sessions::list_pi_sessions_page(offset as usize, limit as usize)
    })
    .await
    .map_err(|e| format!("Pi session page listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_pi_session_detail(session_path: String) -> Result<PiSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_sessions::get_pi_session_detail(&session_path)
    })
    .await
    .map_err(|e| format!("Pi session detail task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn delete_pi_session(session_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_sessions::delete_pi_session(&session_path)
    })
    .await
    .map_err(|e| format!("Pi session deletion task failed: {e}"))?
}

pub struct PiSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

#[tauri::command]
#[specta::specta]
pub async fn start_pi_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = droidgear_core::pi_sessions::pi_sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "pi-sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<PiSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_pi_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<PiSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}
