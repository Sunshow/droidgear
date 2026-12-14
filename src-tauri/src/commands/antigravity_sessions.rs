//! Google Antigravity session history commands (Tauri wrappers + watcher).
//!
//! Read-only by design: watches `<root>/antigravity-cli` and `<root>/antigravity`
//! for `conversation_summaries.db*` writes with a 750ms debounce.

use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub use droidgear_core::antigravity_sessions::{
    AntigravitySessionDetail, AntigravitySessionSummary,
};

const WATCHER_DEBOUNCE: Duration = Duration::from_millis(750);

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

pub struct AntigravitySessionsWatcherState(pub Mutex<Option<(RecommendedWatcher, Vec<PathBuf>)>>);

fn is_summaries_db_change(path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("conversation_summaries.db"))
}

#[tauri::command]
#[specta::specta]
pub async fn start_antigravity_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let root = droidgear_core::antigravity::antigravity_root_dir()?;
    let watch_dirs: Vec<PathBuf> = [root.join("antigravity-cli"), root.join("antigravity")]
        .into_iter()
        .filter(|dir| dir.exists())
        .collect();
    if watch_dirs.is_empty() {
        return Ok(());
    }

    let app_handle = app.clone();
    let last_emit: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
    let mut watcher = RecommendedWatcher::new(
        move |res: Result<notify::Event, notify::Error>| {
            if let Ok(event) = res {
                use notify::EventKind;
                if matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                ) && event.paths.iter().any(|path| is_summaries_db_change(path))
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
                    let _ = app_handle.emit("antigravity-sessions-changed", ());
                }
            }
        },
        Config::default(),
    )
    .map_err(|e| format!("Failed to create Antigravity session watcher: {e}"))?;

    for dir in &watch_dirs {
        watcher
            .watch(dir, RecursiveMode::NonRecursive)
            .map_err(|e| {
                format!(
                    "Failed to watch Antigravity directory {}: {e}",
                    dir.display()
                )
            })?;
    }

    let state = app.state::<AntigravitySessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some((mut old_watcher, old_dirs)) = guard.take() {
        for dir in old_dirs {
            let _ = old_watcher.unwatch(&dir);
        }
    }
    *guard = Some((watcher, watch_dirs));
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn stop_antigravity_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AntigravitySessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some((mut watcher, dirs)) = guard.take() {
        for dir in dirs {
            let _ = watcher.unwatch(&dir);
        }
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
