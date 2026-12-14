//! Hermes Agent session history commands (Tauri wrappers + watcher).
//!
//! Read-only by design: `state.db` belongs to the Hermes gateway, so DroidGear
//! never writes to it. Deleting/renaming sessions stays in `hermes sessions`.

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::hermes_sessions::{HermesSessionDetail, HermesSessionSummary};
pub use droidgear_core::session_cache::SessionListPage;

#[tauri::command]
#[specta::specta]
pub async fn list_hermes_sessions() -> Result<Vec<HermesSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::hermes_sessions::list_hermes_sessions)
        .await
        .map_err(|e| format!("Hermes session listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn list_hermes_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<HermesSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::hermes_sessions::list_hermes_sessions_page(offset as usize, limit as usize)
    })
    .await
    .map_err(|e| format!("Hermes session page listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_hermes_session_detail(session_id: String) -> Result<HermesSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::hermes_sessions::get_hermes_session_detail(&session_id)
    })
    .await
    .map_err(|e| format!("Hermes session detail task failed: {e}"))?
}

pub struct HermesSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

/// Whether a filesystem event touches the canonical store (`state.db` or one of
/// SQLite's `-wal` / `-shm` sidecars).
fn is_state_db_change(path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("state.db"))
}

/// Watches the Hermes home directory (not the database) for `state.db` writes.
#[tauri::command]
#[specta::specta]
pub async fn start_hermes_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let hermes_dir = droidgear_core::hermes::hermes_home_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "hermes-sessions-changed",
        vec![hermes_dir],
        RecursiveMode::NonRecursive,
        DEFAULT_WATCHER_DEBOUNCE,
        is_state_db_change,
    )?;

    let state = app.state::<HermesSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_hermes_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<HermesSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_state_db_change;
    use std::path::Path;

    #[test]
    fn only_state_db_files_trigger_a_reload() {
        assert!(is_state_db_change(Path::new("/home/u/.hermes/state.db")));
        assert!(is_state_db_change(Path::new(
            "/home/u/.hermes/state.db-wal"
        )));
        assert!(is_state_db_change(Path::new(
            "/home/u/.hermes/state.db-shm"
        )));
        // Other Hermes home traffic (logs, caches, sessions) must not reload.
        assert!(!is_state_db_change(Path::new(
            "/home/u/.hermes/logs/run.log"
        )));
        assert!(!is_state_db_change(Path::new("/home/u/.hermes/logs")));
        assert!(!is_state_db_change(Path::new(
            "/home/u/.hermes/sessions/20260510_084345_24e75741.jsonl"
        )));
    }
}
