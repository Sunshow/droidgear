//! OMP session history commands (Tauri wrappers + watcher).

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::omp_sessions::{OmpSessionDetail, OmpSessionSummary};
pub use droidgear_core::session_cache::SessionListPage;

#[tauri::command]
#[specta::specta]
pub async fn list_omp_sessions() -> Result<Vec<OmpSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::omp_sessions::list_omp_sessions)
        .await
        .map_err(|e| format!("OMP session listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn list_omp_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<OmpSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::omp_sessions::list_omp_sessions_page(offset as usize, limit as usize)
    })
    .await
    .map_err(|e| format!("OMP session page listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_omp_session_detail(session_path: String) -> Result<OmpSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::omp_sessions::get_omp_session_detail(&session_path)
    })
    .await
    .map_err(|e| format!("OMP session detail task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn delete_omp_session(session_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::omp_sessions::delete_omp_session(&session_path)
    })
    .await
    .map_err(|e| format!("OMP session deletion task failed: {e}"))?
}

pub struct OmpSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

#[tauri::command]
#[specta::specta]
pub async fn start_omp_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = droidgear_core::omp_sessions::omp_sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "omp-sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<OmpSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_omp_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<OmpSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}
