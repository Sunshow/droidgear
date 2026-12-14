//! MiniMax Code (desktop app + mcode CLI) commands (Tauri wrappers).
//!
//! Core logic lives in droidgear-core. The desktop app and the CLI share one
//! config.yaml, so every command here manages the same document.

use crate::utils::preferences::load_preferences;
use crate::utils::session_watcher::{DebouncedSessionWatcher, DEFAULT_WATCHER_DEBOUNCE};
use crate::utils::terminal_launch::{launch_in_terminal, LaunchSpec};
use notify::RecursiveMode;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub use droidgear_core::minimax::{MinimaxConfig, MinimaxConfigStatus, MinimaxProvider};
pub use droidgear_core::minimax_cli::{MinimaxCliStatus, MinimaxInstallCommand};
pub use droidgear_core::minimax_import::{MinimaxChannelImportInput, MinimaxChannelImportResult};
pub use droidgear_core::minimax_sessions::{MinimaxSessionDetail, MinimaxSessionSummary};
pub use droidgear_core::minimax_test::MinimaxProviderTestResult;
pub use droidgear_core::session_cache::SessionListPage;

/// Get MiniMax config status (data dir, config path, provider/model counts).
#[tauri::command]
#[specta::specta]
pub async fn get_minimax_config_status() -> Result<MinimaxConfigStatus, String> {
    droidgear_core::minimax::get_minimax_config_status()
}

/// Read the managed parts of config.yaml (custom providers, runtime keys and
/// the read-only list of managed models).
#[tauri::command]
#[specta::specta]
pub async fn read_minimax_config() -> Result<MinimaxConfig, String> {
    droidgear_core::minimax::read_minimax_config()
}

/// Create or replace one custom_provider entry.
#[tauri::command]
#[specta::specta]
pub async fn save_minimax_provider(
    provider_id: String,
    provider: MinimaxProvider,
) -> Result<(), String> {
    droidgear_core::minimax::save_minimax_provider(&provider_id, &provider)
}

/// Delete one custom_provider entry. Returns whether it existed.
#[tauri::command]
#[specta::specta]
pub async fn delete_minimax_provider(provider_id: String) -> Result<bool, String> {
    droidgear_core::minimax::delete_minimax_provider(&provider_id)
}

/// Set or remove one top-level runtime scalar (defaultModel,
/// defaultModelVariant, permissionMode, minimaxModelSource).
#[tauri::command]
#[specta::specta]
pub async fn set_minimax_runtime_value(key: String, value: Option<String>) -> Result<(), String> {
    droidgear_core::minimax::set_minimax_runtime_value(&key, value.as_deref())
}

/// Run a real generation request with the values currently filled in, without
/// saving them.
#[tauri::command]
#[specta::specta]
pub async fn test_minimax_provider_model(
    provider_id: String,
    provider: MinimaxProvider,
    model_id: String,
) -> Result<MinimaxProviderTestResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::minimax_test::test_minimax_provider_model(
            &provider_id,
            &provider,
            &model_id,
        )
    })
    .await
    .map_err(|error| format!("MiniMax provider test task failed: {error}"))?
}

/// Run a real generation request against a saved provider model.
#[tauri::command]
#[specta::specta]
pub async fn test_saved_minimax_provider_model(
    provider_id: String,
    model_id: String,
) -> Result<MinimaxProviderTestResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::minimax_test::test_minimax_provider_model_saved(&provider_id, &model_id)
    })
    .await
    .map_err(|error| format!("MiniMax provider test task failed: {error}"))?
}

/// Build a custom_provider entry from a channel (pure: no disk or network).
#[tauri::command]
#[specta::specta]
pub async fn prepare_minimax_channel_import(
    input: MinimaxChannelImportInput,
) -> Result<MinimaxChannelImportResult, String> {
    droidgear_core::minimax_import::prepare_minimax_channel_import(&input)
}

/// List MiniMax sessions (read-only).
#[tauri::command]
#[specta::specta]
pub async fn list_minimax_sessions() -> Result<Vec<MinimaxSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::minimax_sessions::list_minimax_sessions)
        .await
        .map_err(|error| format!("MiniMax session listing task failed: {error}"))?
}

/// List a paginated slice of MiniMax sessions (read-only, newest first).
#[tauri::command]
#[specta::specta]
pub async fn list_minimax_sessions_page(
    offset: u32,
    limit: u32,
) -> Result<SessionListPage<MinimaxSessionSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::minimax_sessions::list_minimax_sessions_page(
            offset as usize,
            limit as usize,
        )
    })
    .await
    .map_err(|error| format!("MiniMax session page listing task failed: {error}"))?
}

/// Read one MiniMax session with its messages (read-only).
#[tauri::command]
#[specta::specta]
pub async fn get_minimax_session_detail(
    session_dir: String,
) -> Result<MinimaxSessionDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::minimax_sessions::get_minimax_session_detail(&session_dir)
    })
    .await
    .map_err(|error| format!("MiniMax session detail task failed: {error}"))?
}

/// State for the MiniMax sessions file watcher.
pub struct MinimaxSessionsWatcherState(pub Mutex<Option<DebouncedSessionWatcher>>);

/// Starts watching `<dataDir>/v2/sessions` for MiniMax session changes.
#[tauri::command]
#[specta::specta]
pub async fn start_minimax_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let sessions_dir = droidgear_core::minimax_sessions::minimax_sessions_dir()?;
    let watcher = DebouncedSessionWatcher::start(
        app.clone(),
        "minimax-sessions-changed",
        vec![sessions_dir],
        RecursiveMode::Recursive,
        DEFAULT_WATCHER_DEBOUNCE,
        |_| true,
    )?;

    let state = app.state::<MinimaxSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(old_watcher) = guard.take() {
        old_watcher.stop();
    }
    *guard = watcher;
    Ok(())
}

/// Stops watching the MiniMax sessions directory.
#[tauri::command]
#[specta::specta]
pub async fn stop_minimax_sessions_watcher(app: AppHandle) -> Result<(), String> {
    let state = app.state::<MinimaxSessionsWatcherState>();
    let mut guard = state.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    if let Some(watcher) = guard.take() {
        watcher.stop();
    }
    Ok(())
}

/// Probe the mcode CLI (mcode --version).
#[tauri::command]
#[specta::specta]
pub async fn get_mcode_cli_status() -> Result<MinimaxCliStatus, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::minimax_cli::detect_mcode_cli)
        .await
        .map_err(|error| format!("mcode probe task failed: {error}"))
}

/// Install commands DroidGear shows for the mcode CLI.
#[tauri::command]
#[specta::specta]
pub async fn get_mcode_install_commands() -> Result<Vec<MinimaxInstallCommand>, String> {
    Ok(droidgear_core::minimax_cli::mcode_install_commands())
}

/// Command the in-app terminal should run to start the mcode CLI.
#[tauri::command]
#[specta::specta]
pub async fn get_mcode_launch_command() -> Result<String, String> {
    Ok(droidgear_core::minimax_cli::MCODE_PROGRAM.to_string())
}

/// Launch the mcode CLI in the user's preferred external terminal.
#[tauri::command]
#[specta::specta]
pub async fn launch_mcode(app: tauri::AppHandle, cwd: Option<String>) -> Result<(), String> {
    let prefs = load_preferences(&app).unwrap_or_default();
    let preferred = prefs.preferred_terminal.unwrap_or_default();

    let spec = LaunchSpec {
        program: droidgear_core::minimax_cli::MCODE_PROGRAM.to_string(),
        args: Vec::new(),
        env: Vec::new(),
        secret_env: Vec::new(),
        unset_env: Vec::new(),
        cwd: cwd.map(std::path::PathBuf::from),
        support_dir: None,
        no_keep_open: false,
    };

    launch_in_terminal(&spec, &preferred)
}
