//! Cross-platform debounced directory watcher for session stores.
//!
//! Backed by `notify::RecommendedWatcher` (FSEvents on macOS,
//! ReadDirectoryChangesW on Windows, inotify on Linux).
//!
//! Coalescing strategy (leading + trailing):
//! - Emits promptly when an idle directory first changes (responsive follow mode).
//! - During an active burst (e.g. an agent streaming 30 writes/sec to JSONL or
//!   SQLite WAL), coalesces intermediate notifications into a single trailing
//!   emission after `debounce` elapses, so the UI never thrashes AND never misses
//!   the final write of a turn.

use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// Default coalescing window across all session watchers.
pub const DEFAULT_WATCHER_DEBOUNCE: Duration = Duration::from_millis(500);

struct CoalesceState {
    last_emit: Option<Instant>,
    trailing_scheduled: bool,
}

/// Active cross-platform session watcher handle. Dropping stops watching and
/// cancels any pending trailing emission.
pub struct DebouncedSessionWatcher {
    watcher: RecommendedWatcher,
    dirs: Vec<PathBuf>,
    cancelled: Arc<AtomicBool>,
}

impl DebouncedSessionWatcher {
    /// Start watching `dirs` (skipping non-existent directories) and emit
    /// `event_name` when any `Create`/`Modify`/`Remove` event matches `path_filter`.
    pub fn start<F>(
        app: AppHandle,
        event_name: &'static str,
        dirs: Vec<PathBuf>,
        mode: RecursiveMode,
        debounce: Duration,
        path_filter: F,
    ) -> Result<Option<Self>, String>
    where
        F: Fn(&Path) -> bool + Send + Sync + 'static,
    {
        let existing_dirs: Vec<PathBuf> = dirs.into_iter().filter(|d| d.exists()).collect();
        if existing_dirs.is_empty() {
            return Ok(None);
        }

        let state = Arc::new(Mutex::new(CoalesceState {
            last_emit: None,
            trailing_scheduled: false,
        }));
        let cancelled = Arc::new(AtomicBool::new(false));
        let cb_cancelled = Arc::clone(&cancelled);
        let cb_state = Arc::clone(&state);
        let filter = Arc::new(path_filter);

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<notify::Event, notify::Error>| {
                if cb_cancelled.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(event) = res else {
                    return;
                };
                if !matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                ) {
                    return;
                }
                if !event.paths.iter().any(|p| filter(p)) {
                    return;
                }

                let mut emit_now = false;
                let mut spawn_trailing = false;
                let mut wait_duration = debounce;

                if let Ok(mut guard) = cb_state.lock() {
                    let now = Instant::now();
                    match guard.last_emit {
                        None => {
                            guard.last_emit = Some(now);
                            emit_now = true;
                        }
                        Some(prev) => {
                            let elapsed = now.duration_since(prev);
                            if elapsed >= debounce {
                                guard.last_emit = Some(now);
                                guard.trailing_scheduled = false;
                                emit_now = true;
                            } else if !guard.trailing_scheduled {
                                guard.trailing_scheduled = true;
                                wait_duration = debounce.saturating_sub(elapsed);
                                spawn_trailing = true;
                            }
                        }
                    }
                }

                if emit_now {
                    let _ = app.emit(event_name, ());
                } else if spawn_trailing {
                    let trailing_app = app.clone();
                    let trailing_state = Arc::clone(&cb_state);
                    let trailing_cancelled = Arc::clone(&cb_cancelled);
                    tauri::async_runtime::spawn_blocking(move || {
                        std::thread::sleep(wait_duration);
                        if trailing_cancelled.load(Ordering::Relaxed) {
                            return;
                        }
                        if let Ok(mut guard) = trailing_state.lock() {
                            guard.trailing_scheduled = false;
                            guard.last_emit = Some(Instant::now());
                        }
                        let _ = trailing_app.emit(event_name, ());
                    });
                }
            },
            Config::default(),
        )
        .map_err(|e| format!("Failed to create watcher for {event_name}: {e}"))?;

        for dir in &existing_dirs {
            watcher
                .watch(dir, mode)
                .map_err(|e| format!("Failed to watch {}: {e}", dir.display()))?;
        }

        Ok(Some(Self {
            watcher,
            dirs: existing_dirs,
            cancelled,
        }))
    }

    pub fn stop(mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
        for dir in self.dirs.drain(..) {
            let _ = self.watcher.unwatch(&dir);
        }
    }
}

impl Drop for DebouncedSessionWatcher {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
        for dir in &self.dirs {
            let _ = self.watcher.unwatch(dir);
        }
    }
}
