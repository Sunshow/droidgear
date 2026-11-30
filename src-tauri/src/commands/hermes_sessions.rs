//! Hermes Agent session history commands (Tauri wrappers + watcher).
//!
//! Read-only by design: `state.db` belongs to the Hermes gateway, so DroidGear
//! never writes to it. Deleting/renaming sessions stays in `hermes sessions`.

use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub use droidgear_core::hermes_sessions::{HermesSessionDetail, HermesSessionSummary};

/// Minimum gap between two `hermes-sessions-changed` events. A live gateway
/// touches `state.db-wal` several times per model turn, and every event makes
/// the UI re-read the (multi-MB) store, so bursts are coalesced.
const WATCHER_DEBOUNCE: Duration = Duration::from_millis(750);

#[tauri::command]
#[specta::specta]
pub async fn list_hermes_sessions() -> Result<Vec<HermesSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::hermes_sessions::list_hermes_sessions)
        .await
        .map_err(|e| format!("Hermes session listing task failed: {e}"))?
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

pub struct HermesSessionsWatcherState(pub Mutex<Option<RecommendedWatcher>>);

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
    if !hermes_dir.exists() {
        return Ok(());
    }

    let app_handle = app.clone();
    let last_emit: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
    let watcher = RecommendedWatcher::new(
        move |res: Result<notify::Event, notify::Error>| {
            if let Ok(event) = res {
                use notify::EventKind;
                if matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                ) && event.paths.iter().any(|path| is_state_db_change(path))
                {
                    let Ok(mut last) = last_emit.lock() else {
                        return;
                    };
                    let now = Instant::now();
                    if last.is_some_and(|previous| now.duration_since(previous) < WATCHER_DEBOUNCE)
                    {
                        return;
                    }
                    *last = Some(now);
                    drop(last);
                    let _ = app_handle.emit("hermes-sessions-changed", ());
                }
            }
        },
        Config::default(),
    )
    .map_err(|e| format!("Failed to create Hermes session watcher: {e}"))?;

    let state = app.state::<HermesSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(mut old_watcher) = guard.take() {
        let _ = old_watcher.unwatch(&hermes_dir);
    }
    let mut watcher = watcher;
    watcher
        .watch(&hermes_dir, RecursiveMode::NonRecursive)
        .map_err(|e| format!("Failed to watch Hermes state database: {e}"))?;
    *guard = Some(watcher);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_hermes_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let hermes_dir = droidgear_core::hermes::hermes_home_dir()?;
    let state = app.state::<HermesSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(mut watcher) = guard.take() {
        let _ = watcher.unwatch(&hermes_dir);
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
