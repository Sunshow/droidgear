//! Google Antigravity session history commands (Tauri wrappers + watcher).
//!
//! Read-only by design: watches `<root>/antigravity-cli` and `<root>/antigravity`
//! for `conversation_summaries.db*` writes with leading+trailing debouncing.

use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::antigravity_sessions::{
    AntigravitySessionDetail, AntigravitySessionSummary,
};
pub use droidgear_core::session_cache::SessionListPage;

#[tauri::command]
#[specta::specta]
pub async fn list_antigravity_sessions() -> Result<Vec<AntigravitySessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(
        droidgear_core::antigravity_sessions::list_antigravity_sessions,
    )
    .await
    .map_err(|e| format!("Antigravity session listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn list_antigravity_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<AntigravitySessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::antigravity_sessions::list_antigravity_sessions_page(
            offset as usize,
            limit as usize,
        )
    })
    .await
    .map_err(|e| format!("Antigravity session page listing task failed: {e}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_antigravity_session_detail(
    session_id: String,
    source: String,
) -> Result<AntigravitySessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::antigravity_sessions::get_antigravity_session_detail(&session_id, &source)
    })
    .await
    .map_err(|e| format!("Antigravity session detail task failed: {e}"))?
}

pub struct AntigravitySessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

fn is_summaries_db_change(path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("conversation_summaries.db"))
}

#[tauri::command]
#[specta::specta]
pub async fn start_antigravity_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let root = droidgear_core::antigravity::antigravity_root_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "antigravity-sessions-changed",
        vec![root.join("antigravity-cli"), root.join("antigravity")],
        RecursiveMode::NonRecursive,
        DEFAULT_WATCHER_DEBOUNCE,
        is_summaries_db_change,
    )?;

    let state = app.state::<AntigravitySessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_antigravity_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AntigravitySessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_summaries_db_change;
    use std::path::Path;

    #[test]
    fn only_conversation_summaries_db_files_trigger_reload() {
        assert!(is_summaries_db_change(Path::new(
            "/home/u/.gemini/antigravity-cli/conversation_summaries.db"
        )));
        assert!(is_summaries_db_change(Path::new(
            "/home/u/.gemini/antigravity/conversation_summaries.db-wal"
        )));
        assert!(is_summaries_db_change(Path::new(
            "/home/u/.gemini/antigravity-cli/conversation_summaries.db-shm"
        )));
        assert!(!is_summaries_db_change(Path::new(
            "/home/u/.gemini/antigravity-cli/settings.json"
        )));
        assert!(!is_summaries_db_change(Path::new(
            "/home/u/.gemini/antigravity-cli/cli.log"
        )));
    }
}
