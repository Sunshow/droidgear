//! Pi Coding Agent 配置管理命令（Tauri wrappers）。
//!
//! Core logic lives in `droidgear-core`.

use crate::utils::preferences::load_preferences;
use crate::utils::terminal_launch::{launch_in_terminal, LaunchSpec};

pub use droidgear_core::pi::{
    PiConfigStatus, PiCurrentConfig, PiProfile, PiProviderConfig, PiProviderTestResult,
};
pub use droidgear_core::pi_settings::{PiSettings, PiSettingsStatus};
pub use droidgear_core::pi_startup::{PiApplyResult, StartupOptions};
pub use droidgear_core::pi_subscriptions::{
    PiSubscriptionCheckResult, PiSubscriptionLoginPlan, PiSubscriptionsStatus,
};

/// List all Pi profiles
#[tauri::command]
#[specta::specta]
pub async fn list_pi_profiles() -> Result<Vec<PiProfile>, String> {
    droidgear_core::pi::list_pi_profiles()
}

/// Get a profile by ID
#[tauri::command]
#[specta::specta]
pub async fn get_pi_profile(id: String) -> Result<PiProfile, String> {
    droidgear_core::pi::get_pi_profile(&id)
}

/// Save a profile (create or update)
#[tauri::command]
#[specta::specta]
pub async fn save_pi_profile(profile: PiProfile) -> Result<(), String> {
    droidgear_core::pi::save_pi_profile(profile)
}

/// Delete a profile
#[tauri::command]
#[specta::specta]
pub async fn delete_pi_profile(id: String) -> Result<(), String> {
    droidgear_core::pi::delete_pi_profile(&id)
}

/// Duplicate a profile
#[tauri::command]
#[specta::specta]
pub async fn duplicate_pi_profile(id: String, new_name: String) -> Result<PiProfile, String> {
    droidgear_core::pi::duplicate_pi_profile(&id, &new_name)
}

/// Create default profile (when no profiles exist)
#[tauri::command]
#[specta::specta]
pub async fn create_default_pi_profile() -> Result<PiProfile, String> {
    droidgear_core::pi::create_default_pi_profile()
}

/// Get active profile ID
#[tauri::command]
#[specta::specta]
pub async fn get_active_pi_profile_id() -> Result<Option<String>, String> {
    droidgear_core::pi::get_active_pi_profile_id()
}

/// Set active profile ID
#[tauri::command]
#[specta::specta]
pub async fn set_active_pi_profile_id(id: String) -> Result<(), String> {
    droidgear_core::pi::set_active_pi_profile_id(&id)
}

/// Apply a profile to `~/.pi/agent/models.json`
#[tauri::command]
#[specta::specta]
pub async fn apply_pi_profile(id: String) -> Result<PiApplyResult, String> {
    droidgear_core::pi::apply_pi_profile(&id)
}

/// Read the startup model selection from `~/.pi/agent/settings.json`
#[tauri::command]
#[specta::specta]
pub async fn read_pi_settings() -> Result<PiSettingsStatus, String> {
    droidgear_core::pi::read_pi_settings()
}

/// Save the startup model selection, keeping every other settings key
#[tauri::command]
#[specta::specta]
pub async fn save_pi_settings(settings: PiSettings) -> Result<(), String> {
    droidgear_core::pi::save_pi_settings(settings)
}

/// Clear the startup model selection so pi picks the model itself again
#[tauri::command]
#[specta::specta]
pub async fn clear_pi_settings() -> Result<(), String> {
    droidgear_core::pi::clear_pi_settings()
}

/// List what the startup model fields can point at (models.json + pi catalog)
#[tauri::command]
#[specta::specta]
pub async fn list_pi_startup_options() -> Result<StartupOptions, String> {
    droidgear_core::pi::list_pi_startup_options()
}

/// Get Pi config status
#[tauri::command]
#[specta::specta]
pub async fn get_pi_config_status() -> Result<PiConfigStatus, String> {
    droidgear_core::pi::get_pi_config_status()
}

/// Read current Pi configuration from config files
#[tauri::command]
#[specta::specta]
pub async fn read_pi_current_config() -> Result<PiCurrentConfig, String> {
    droidgear_core::pi::read_pi_current_config()
}

/// Test a Pi provider using an isolated temporary models.json and Pi CLI run.
#[tauri::command]
#[specta::specta]
pub async fn test_pi_provider_connection(
    provider_id: String,
    config: PiProviderConfig,
) -> Result<PiProviderTestResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi::test_pi_provider_connection(&provider_id, config)
    })
    .await
    .map_err(|e| format!("Pi connection test task failed: {e}"))?
}

/// Read status for all Pi subscription providers (`~/.pi/agent/auth.json` + Pi CLI probe).
#[tauri::command]
#[specta::specta]
pub async fn get_pi_subscriptions_status() -> Result<PiSubscriptionsStatus, String> {
    tauri::async_runtime::spawn_blocking(
        droidgear_core::pi_subscriptions::read_pi_subscriptions_status,
    )
    .await
    .map_err(|e| format!("Pi subscriptions status task failed: {e}"))?
}

/// Verify and refresh credentials for one subscription provider via `pi auth check`.
#[tauri::command]
#[specta::specta]
pub async fn check_pi_subscription_auth(
    provider_id: String,
) -> Result<PiSubscriptionCheckResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_subscriptions::check_pi_subscription_auth(&provider_id)
    })
    .await
    .map_err(|e| format!("Pi auth check task failed: {e}"))?
}

/// Save a plan API key directly into `~/.pi/agent/auth.json`.
#[tauri::command]
#[specta::specta]
pub async fn save_pi_subscription_api_key(
    provider_id: String,
    api_key: String,
) -> Result<(), String> {
    droidgear_core::pi_subscriptions::save_pi_subscription_api_key(&provider_id, &api_key)
}

/// Sign out / remove stored credentials for one subscription provider.
#[tauri::command]
#[specta::specta]
pub async fn logout_pi_subscription(provider_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_subscriptions::logout_pi_subscription(&provider_id)
    })
    .await
    .map_err(|e| format!("Pi logout task failed: {e}"))?
}

/// Build the command + environment to run `pi auth login <provider>` inside the in-app terminal.
#[tauri::command]
#[specta::specta]
pub async fn get_pi_subscription_login_plan(
    provider_id: String,
    use_api_key: bool,
    no_browser: bool,
) -> Result<PiSubscriptionLoginPlan, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_subscriptions::pi_subscription_login_plan(
            &provider_id,
            use_api_key,
            no_browser,
        )
    })
    .await
    .map_err(|e| format!("Pi login plan task failed: {e}"))?
}

/// Launch `pi auth login <provider>` in the user's preferred external terminal.
#[tauri::command]
#[specta::specta]
pub async fn launch_pi_subscription_login(
    app: tauri::AppHandle,
    provider_id: String,
    use_api_key: bool,
    no_browser: bool,
) -> Result<(), String> {
    let plan = tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_subscriptions::pi_subscription_login_plan(
            &provider_id,
            use_api_key,
            no_browser,
        )
    })
    .await
    .map_err(|e| format!("Pi login plan task failed: {e}"))??;

    let prefs = load_preferences(&app).unwrap_or_default();
    let preferred = prefs.preferred_terminal.unwrap_or_default();
    let env: Vec<(String, String)> = plan.env.into_iter().collect();

    let spec = LaunchSpec {
        program: plan.program,
        args: plan.args,
        env,
        secret_env: Vec::new(),
        unset_env: Vec::new(),
        cwd: None,
        support_dir: None,
        no_keep_open: false,
    };

    launch_in_terminal(&spec, &preferred)
}

/// List available models for a subscription provider (via `pi --offline --list-models` with cache fallback).
#[tauri::command]
#[specta::specta]
pub async fn list_pi_subscription_models(provider_id: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi_subscriptions::list_pi_subscription_models(&provider_id)
    })
    .await
    .map_err(|e| format!("Pi subscription models task failed: {e}"))?
}

/// Test a Pi subscription provider using an isolated temporary config and its single auth.json entry.
#[tauri::command]
#[specta::specta]
pub async fn test_pi_subscription_connection(
    provider_id: String,
    model_id: Option<String>,
) -> Result<PiProviderTestResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        droidgear_core::pi::test_pi_subscription_connection(&provider_id, model_id)
    })
    .await
    .map_err(|e| format!("Pi subscription connection test task failed: {e}"))?
}

/// Build a safe `models.json` overlay preset for a subscription provider.
#[tauri::command]
#[specta::specta]
pub async fn get_pi_subscription_overlay_preset(
    provider_id: String,
) -> Result<PiProviderConfig, String> {
    droidgear_core::pi_subscriptions::pi_subscription_overlay_preset(&provider_id)
}
