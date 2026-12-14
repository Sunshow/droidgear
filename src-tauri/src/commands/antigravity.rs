//! Google Antigravity CLI (`agy`) and Desktop (`Antigravity App`) commands (Tauri wrappers).
//!
//! Core logic lives in `droidgear-core`.

use crate::utils::preferences::load_preferences;
use crate::utils::terminal_launch::{launch_in_terminal, LaunchSpec};

pub use droidgear_core::antigravity::{
    AntigravityCliSettings, AntigravityConfigSnapshot, AntigravityConfigStatus,
    AntigravityDesktopUserSettings,
};
pub use droidgear_core::antigravity_cli::{
    AntigravityCliStatus, AntigravityInstallCommand, AntigravityModelOption, AntigravityQuotaUsage,
};
pub use droidgear_core::antigravity_mcp::AntigravityMcpServer;

#[tauri::command]
#[specta::specta]
pub async fn get_antigravity_config_status() -> Result<AntigravityConfigStatus, String> {
    droidgear_core::antigravity::get_antigravity_config_status()
}

#[tauri::command]
#[specta::specta]
pub async fn read_antigravity_config() -> Result<AntigravityConfigSnapshot, String> {
    droidgear_core::antigravity::read_antigravity_config()
}

#[tauri::command]
#[specta::specta]
pub async fn save_antigravity_cli_settings(settings: AntigravityCliSettings) -> Result<(), String> {
    droidgear_core::antigravity::save_antigravity_cli_settings(&settings)
}

#[tauri::command]
#[specta::specta]
pub async fn add_antigravity_trusted_workspace(path: String) -> Result<Vec<String>, String> {
    droidgear_core::antigravity::add_antigravity_trusted_workspace(&path)
}

#[tauri::command]
#[specta::specta]
pub async fn remove_antigravity_trusted_workspace(path: String) -> Result<Vec<String>, String> {
    droidgear_core::antigravity::remove_antigravity_trusted_workspace(&path)
}

#[tauri::command]
#[specta::specta]
pub async fn save_antigravity_desktop_settings(
    settings: AntigravityDesktopUserSettings,
) -> Result<(), String> {
    droidgear_core::antigravity::save_antigravity_desktop_settings(&settings)
}

#[tauri::command]
#[specta::specta]
pub async fn load_antigravity_mcp_servers() -> Result<Vec<AntigravityMcpServer>, String> {
    droidgear_core::antigravity_mcp::load_antigravity_mcp_servers()
}

#[tauri::command]
#[specta::specta]
pub async fn save_antigravity_mcp_server(server: AntigravityMcpServer) -> Result<(), String> {
    droidgear_core::antigravity_mcp::save_antigravity_mcp_server(server)
}

#[tauri::command]
#[specta::specta]
pub async fn toggle_antigravity_mcp_server(name: String, disabled: bool) -> Result<(), String> {
    droidgear_core::antigravity_mcp::toggle_antigravity_mcp_server(&name, disabled)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_antigravity_mcp_server(name: String) -> Result<(), String> {
    droidgear_core::antigravity_mcp::delete_antigravity_mcp_server(&name)
}

#[tauri::command]
#[specta::specta]
pub async fn get_agy_cli_status() -> Result<AntigravityCliStatus, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::antigravity_cli::detect_agy_cli)
        .await
        .map_err(|error| format!("agy probe task failed: {error}"))
}

#[tauri::command]
#[specta::specta]
pub async fn get_agy_install_commands() -> Result<Vec<AntigravityInstallCommand>, String> {
    Ok(droidgear_core::antigravity_cli::agy_install_commands())
}

#[tauri::command]
#[specta::specta]
pub async fn list_agy_models() -> Result<Vec<AntigravityModelOption>, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::antigravity_cli::list_agy_models)
        .await
        .map_err(|error| format!("agy models task failed: {error}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_agy_quota_usage() -> Result<AntigravityQuotaUsage, String> {
    tauri::async_runtime::spawn_blocking(droidgear_core::antigravity_cli::get_agy_quota_usage)
        .await
        .map_err(|error| format!("agy usage task failed: {error}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn get_agy_launch_command(conversation_id: Option<String>) -> Result<String, String> {
    Ok(droidgear_core::antigravity_cli::build_agy_launch_command(
        conversation_id.as_deref(),
    ))
}

#[tauri::command]
#[specta::specta]
pub async fn launch_agy(
    app: tauri::AppHandle,
    cwd: Option<String>,
    conversation_id: Option<String>,
) -> Result<(), String> {
    let prefs = load_preferences(&app).unwrap_or_default();
    let preferred = prefs.preferred_terminal.unwrap_or_default();

    let mut args = Vec::new();
    if let Some(id) = conversation_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        args.push("--resume".to_string());
        args.push(id.to_string());
    }

    let spec = LaunchSpec {
        program: droidgear_core::antigravity_cli::AGY_PROGRAM.to_string(),
        args,
        env: Vec::new(),
        secret_env: Vec::new(),
        unset_env: Vec::new(),
        cwd: cwd
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(std::path::PathBuf::from),
        support_dir: None,
        no_keep_open: false,
    };

    launch_in_terminal(&spec, &preferred)
}
