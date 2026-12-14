//! Google Antigravity CLI (`agy`) and Desktop (`Antigravity App`) configuration management.
//!
//! Layout under `<root>` (default `~/.gemini`, overridable via Paths key `antigravity`):
//! - `<root>/antigravity-cli/settings.json` — CLI settings (0600, only non-default keys saved)
//! - `<root>/config/config.json`            — Shared & Desktop `userSettings` + `plugins` (0600)
//! - `<root>/config/mcp_config.json`        — Shared MCP servers (managed by `antigravity_mcp`)
//! - `<root>/antigravity-cli/conversation_summaries.db` + `brain/` — CLI sessions (read-only)
//! - `<root>/antigravity/conversation_summaries.db` + `brain/`     — Desktop sessions (read-only)
//!
//! Authoritative schema: <https://antigravity.google/schemas/v1/settings.json>
//! All writes are lossless: unknown keys (e.g. `$schema`, `gcp`, `modelProvider`,
//! `customModelsConfig`, `statusLine`, `title`, `sandboxProxy`, `voice`, `sidecars`)
//! are preserved verbatim.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;
use std::path::{Path, PathBuf};

use crate::{antigravity_mcp, paths, storage};

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityConfigStatus {
    pub root_dir: String,
    pub cli_settings_path: String,
    pub cli_settings_exists: bool,
    pub desktop_config_path: String,
    pub desktop_config_exists: bool,
    pub mcp_config_path: String,
    pub mcp_config_exists: bool,
    pub cli_sessions_db_exists: bool,
    pub desktop_sessions_db_exists: bool,
    pub mcp_server_count: u32,
    pub trusted_workspace_count: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityPermissions {
    #[serde(default)]
    pub allow: Vec<String>,
    #[serde(default)]
    pub ask: Vec<String>,
    #[serde(default)]
    pub deny: Vec<String>,
}

/// Managed fields of `~/.gemini/antigravity-cli/settings.json`.
///
/// Defaults match <https://antigravity.google/schemas/v1/settings.json>.
/// Writing removes keys whose values equal their schema defaults so the file
/// stays normalized in the same way `agy` itself writes it.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityCliSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Read-only awareness of `modelProvider` (e.g. `"gemini"`). Never cleared by normal saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestrator_planner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestrator_executor: Option<String>,
    /// `None` = unset (CLI default: `auto` where available). `Some("")` = explicit default mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_permission: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_review_policy: Option<String>,
    #[serde(default)]
    pub enable_terminal_sandbox: bool,
    #[serde(default)]
    pub allow_non_workspace_access: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_screen_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_scheme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light_color_scheme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark_color_scheme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_light_speed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<String>,
    #[serde(default)]
    pub show_thinking: bool,
    #[serde(default)]
    pub hide_active_items: bool,
    #[serde(default = "default_true")]
    pub copy_on_select: bool,
    #[serde(default)]
    pub notifications: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor_mode: Option<String>,
    #[serde(default)]
    pub vim_insert_first: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queued_messages: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picker_grouping: Option<String>,
    #[serde(default)]
    pub use_g1_credits: bool,
    #[serde(default = "default_true")]
    pub show_tips: bool,
    #[serde(default = "default_true")]
    pub show_feedback_survey: bool,
    #[serde(default)]
    pub usage_indicators: Vec<String>,
    #[serde(default)]
    pub trusted_workspaces: Vec<String>,
    #[serde(default)]
    pub permissions: AntigravityPermissions,
}

fn default_true() -> bool {
    true
}

impl Default for AntigravityCliSettings {
    fn default() -> Self {
        Self {
            model: None,
            model_provider: None,
            orchestrator_planner: None,
            orchestrator_executor: None,
            agent_mode: None,
            tool_permission: None,
            artifact_review_policy: None,
            enable_terminal_sandbox: false,
            allow_non_workspace_access: false,
            alt_screen_mode: None,
            color_scheme: None,
            light_color_scheme: None,
            dark_color_scheme: None,
            running_light_speed: None,
            verbosity: None,
            show_thinking: false,
            hide_active_items: false,
            copy_on_select: true,
            notifications: false,
            editor: None,
            editor_mode: None,
            vim_insert_first: false,
            queued_messages: None,
            picker_grouping: None,
            use_g1_credits: false,
            show_tips: true,
            show_feedback_survey: true,
            usage_indicators: Vec::new(),
            trusted_workspaces: Vec::new(),
            permissions: AntigravityPermissions::default(),
        }
    }
}

/// Managed subset of `~/.gemini/config/config.json` -> `userSettings` (shared/Desktop).
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityDesktopUserSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_preset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_execution_policy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub non_workspace_file_access_policy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_terminal_sandbox: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_adc: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_control_hostname: Option<String>,
}

/// Read-only summary of plugins recorded in `~/.gemini/config/config.json`.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityPluginSummary {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityConfigSnapshot {
    pub cli: AntigravityCliSettings,
    pub desktop: AntigravityDesktopUserSettings,
    pub plugins: Vec<AntigravityPluginSummary>,
}

// ============================================================================
// Path helpers
// ============================================================================

pub fn antigravity_root_dir() -> Result<PathBuf, String> {
    paths::get_antigravity_home()
}

pub fn antigravity_root_dir_for_home(home_dir: &Path) -> PathBuf {
    let config = paths::load_config_paths_for_home(home_dir);
    paths::get_antigravity_home_for_home(home_dir, &config)
}

pub fn antigravity_cli_dir_for_home(home_dir: &Path) -> PathBuf {
    antigravity_root_dir_for_home(home_dir).join("antigravity-cli")
}

pub fn antigravity_desktop_dir_for_home(home_dir: &Path) -> PathBuf {
    antigravity_root_dir_for_home(home_dir).join("antigravity")
}

pub fn antigravity_config_dir_for_home(home_dir: &Path) -> PathBuf {
    antigravity_root_dir_for_home(home_dir).join("config")
}

pub fn cli_settings_path_for_home(home_dir: &Path) -> PathBuf {
    antigravity_cli_dir_for_home(home_dir).join("settings.json")
}

pub fn desktop_config_path_for_home(home_dir: &Path) -> PathBuf {
    antigravity_config_dir_for_home(home_dir).join("config.json")
}

pub fn mcp_config_path_for_home(home_dir: &Path) -> PathBuf {
    antigravity_config_dir_for_home(home_dir).join("mcp_config.json")
}

// ============================================================================
// JSON helpers
// ============================================================================

fn read_json_object(path: &Path, label: &str) -> Result<Map<String, Value>, String> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("Failed to read {label}: {e}"))?;
    if content.trim().is_empty() {
        return Ok(Map::new());
    }
    let value: Value =
        serde_json::from_str(&content).map_err(|e| format!("Failed to parse {label}: {e}"))?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(format!("Invalid {label}: expected a JSON object")),
    }
}

fn write_json_object_private(
    path: &Path,
    map: &Map<String, Value>,
    label: &str,
) -> Result<(), String> {
    let actual_path = if path.is_symlink() {
        std::fs::canonicalize(path).map_err(|e| format!("Failed to resolve symlink: {e}"))?
    } else {
        path.to_path_buf()
    };
    let json = serde_json::to_string_pretty(&Value::Object(map.clone()))
        .map_err(|e| format!("Failed to serialize {label}: {e}"))?;
    storage::atomic_write_private(&actual_path, json.as_bytes())
        .map_err(|e| format!("Failed to write {label}: {e}"))
}

fn get_non_empty_str(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn get_string_vec(map: &Map<String, Value>, key: &str) -> Vec<String> {
    map.get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn set_optional_string_with_default(
    map: &mut Map<String, Value>,
    key: &str,
    value: &Option<String>,
    default_value: &str,
) {
    match value.as_deref().map(str::trim) {
        Some(v) if !v.is_empty() && v != default_value => {
            map.insert(key.to_string(), Value::String(v.to_string()));
        }
        _ => {
            map.remove(key);
        }
    }
}

fn set_bool_with_default(
    map: &mut Map<String, Value>,
    key: &str,
    value: bool,
    default_value: bool,
) {
    if value == default_value {
        map.remove(key);
    } else {
        map.insert(key.to_string(), Value::Bool(value));
    }
}

fn dedup_trimmed(items: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.iter().any(|existing: &String| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn parse_cli_settings(map: &Map<String, Value>) -> AntigravityCliSettings {
    let orchestrator = map.get("orchestrator").and_then(Value::as_object);
    let permissions_obj = map.get("permissions").and_then(Value::as_object);

    // `agentMode` distinguishes absent (`None`) from explicit `""` (standard default mode).
    let agent_mode = map
        .get("agentMode")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string());

    AntigravityCliSettings {
        model: get_non_empty_str(map, "model"),
        model_provider: get_non_empty_str(map, "modelProvider"),
        orchestrator_planner: orchestrator.and_then(|o| get_non_empty_str(o, "planner")),
        orchestrator_executor: orchestrator.and_then(|o| get_non_empty_str(o, "executor")),
        agent_mode,
        tool_permission: get_non_empty_str(map, "toolPermission"),
        artifact_review_policy: get_non_empty_str(map, "artifactReviewPolicy"),
        enable_terminal_sandbox: map
            .get("enableTerminalSandbox")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        allow_non_workspace_access: map
            .get("allowNonWorkspaceAccess")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        alt_screen_mode: get_non_empty_str(map, "altScreenMode"),
        color_scheme: get_non_empty_str(map, "colorScheme"),
        light_color_scheme: get_non_empty_str(map, "lightColorScheme"),
        dark_color_scheme: get_non_empty_str(map, "darkColorScheme"),
        running_light_speed: get_non_empty_str(map, "runningLightSpeed"),
        verbosity: get_non_empty_str(map, "verbosity"),
        show_thinking: map
            .get("showThinking")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        hide_active_items: map
            .get("hideActiveItems")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        copy_on_select: map
            .get("copyOnSelect")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        notifications: map
            .get("notifications")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        editor: get_non_empty_str(map, "editor"),
        editor_mode: get_non_empty_str(map, "editorMode"),
        vim_insert_first: map
            .get("vimInsertFirst")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        queued_messages: get_non_empty_str(map, "queuedMessages"),
        picker_grouping: get_non_empty_str(map, "pickerGrouping"),
        use_g1_credits: map
            .get("useG1Credits")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        show_tips: map.get("showTips").and_then(Value::as_bool).unwrap_or(true),
        show_feedback_survey: map
            .get("showFeedbackSurvey")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        usage_indicators: get_string_vec(map, "usageIndicators"),
        trusted_workspaces: get_string_vec(map, "trustedWorkspaces"),
        permissions: AntigravityPermissions {
            allow: permissions_obj
                .map(|p| get_string_vec(p, "allow"))
                .unwrap_or_default(),
            ask: permissions_obj
                .map(|p| get_string_vec(p, "ask"))
                .unwrap_or_default(),
            deny: permissions_obj
                .map(|p| get_string_vec(p, "deny"))
                .unwrap_or_default(),
        },
    }
}

fn apply_cli_settings(map: &mut Map<String, Value>, settings: &AntigravityCliSettings) {
    set_optional_string_with_default(map, "model", &settings.model, "");

    // Update orchestrator while preserving any unknown sub-keys.
    let mut orchestrator = map
        .get("orchestrator")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    set_optional_string_with_default(
        &mut orchestrator,
        "planner",
        &settings.orchestrator_planner,
        "",
    );
    set_optional_string_with_default(
        &mut orchestrator,
        "executor",
        &settings.orchestrator_executor,
        "",
    );
    if orchestrator.is_empty() {
        map.remove("orchestrator");
    } else {
        map.insert("orchestrator".to_string(), Value::Object(orchestrator));
    }

    match settings.agent_mode.as_deref() {
        Some(mode) => {
            map.insert(
                "agentMode".to_string(),
                Value::String(mode.trim().to_string()),
            );
        }
        None => {
            map.remove("agentMode");
        }
    }

    set_optional_string_with_default(
        map,
        "toolPermission",
        &settings.tool_permission,
        "request-review",
    );
    set_optional_string_with_default(
        map,
        "artifactReviewPolicy",
        &settings.artifact_review_policy,
        "asks-for-review",
    );
    set_bool_with_default(
        map,
        "enableTerminalSandbox",
        settings.enable_terminal_sandbox,
        false,
    );
    set_bool_with_default(
        map,
        "allowNonWorkspaceAccess",
        settings.allow_non_workspace_access,
        false,
    );
    set_optional_string_with_default(map, "altScreenMode", &settings.alt_screen_mode, "default");
    set_optional_string_with_default(map, "colorScheme", &settings.color_scheme, "terminal");
    set_optional_string_with_default(
        map,
        "lightColorScheme",
        &settings.light_color_scheme,
        "light",
    );
    set_optional_string_with_default(map, "darkColorScheme", &settings.dark_color_scheme, "dark");
    set_optional_string_with_default(
        map,
        "runningLightSpeed",
        &settings.running_light_speed,
        "medium",
    );
    set_optional_string_with_default(map, "verbosity", &settings.verbosity, "medium");
    set_bool_with_default(map, "showThinking", settings.show_thinking, false);
    set_bool_with_default(map, "hideActiveItems", settings.hide_active_items, false);
    set_bool_with_default(map, "copyOnSelect", settings.copy_on_select, true);
    set_bool_with_default(map, "notifications", settings.notifications, false);
    set_optional_string_with_default(map, "editor", &settings.editor, "auto");
    set_optional_string_with_default(map, "editorMode", &settings.editor_mode, "default");
    set_bool_with_default(map, "vimInsertFirst", settings.vim_insert_first, false);
    set_optional_string_with_default(map, "queuedMessages", &settings.queued_messages, "queue");
    set_optional_string_with_default(map, "pickerGrouping", &settings.picker_grouping, "none");
    set_bool_with_default(map, "useG1Credits", settings.use_g1_credits, false);
    set_bool_with_default(map, "showTips", settings.show_tips, true);
    set_bool_with_default(
        map,
        "showFeedbackSurvey",
        settings.show_feedback_survey,
        true,
    );

    let indicators = dedup_trimmed(&settings.usage_indicators);
    if indicators.is_empty() {
        map.remove("usageIndicators");
    } else {
        map.insert(
            "usageIndicators".to_string(),
            Value::Array(indicators.into_iter().map(Value::String).collect()),
        );
    }

    let workspaces = dedup_trimmed(&settings.trusted_workspaces);
    if workspaces.is_empty() {
        map.remove("trustedWorkspaces");
    } else {
        map.insert(
            "trustedWorkspaces".to_string(),
            Value::Array(workspaces.into_iter().map(Value::String).collect()),
        );
    }

    let mut perms = map
        .get("permissions")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (key, list) in [
        ("allow", &settings.permissions.allow),
        ("ask", &settings.permissions.ask),
        ("deny", &settings.permissions.deny),
    ] {
        let cleaned = dedup_trimmed(list);
        if cleaned.is_empty() {
            perms.remove(key);
        } else {
            perms.insert(
                key.to_string(),
                Value::Array(cleaned.into_iter().map(Value::String).collect()),
            );
        }
    }
    if perms.is_empty() {
        map.remove("permissions");
    } else {
        map.insert("permissions".to_string(), Value::Object(perms));
    }
}

fn parse_desktop_config(
    map: &Map<String, Value>,
) -> (
    AntigravityDesktopUserSettings,
    Vec<AntigravityPluginSummary>,
) {
    let user = map.get("userSettings").and_then(Value::as_object);
    let desktop = AntigravityDesktopUserSettings {
        permission_preset: user.and_then(|u| get_non_empty_str(u, "permissionPreset")),
        auto_execution_policy: user.and_then(|u| get_non_empty_str(u, "autoExecutionPolicy")),
        non_workspace_file_access_policy: user
            .and_then(|u| get_non_empty_str(u, "nonWorkspaceFileAccessPolicy")),
        enable_terminal_sandbox: user
            .and_then(|u| u.get("enableTerminalSandbox"))
            .and_then(Value::as_bool),
        enable_adc: user
            .and_then(|u| u.get("enableAdc"))
            .and_then(Value::as_bool),
        remote_control_hostname: user.and_then(|u| get_non_empty_str(u, "remoteControlHostname")),
    };

    let mut plugins: Vec<AntigravityPluginSummary> = map
        .get("plugins")
        .and_then(Value::as_object)
        .map(|obj| {
            obj.iter()
                .map(|(name, value)| AntigravityPluginSummary {
                    name: name.clone(),
                    enabled: value
                        .get("enabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();
    plugins.sort_by(|a, b| a.name.cmp(&b.name));

    (desktop, plugins)
}

fn apply_desktop_settings(map: &mut Map<String, Value>, settings: &AntigravityDesktopUserSettings) {
    let mut user = map
        .get("userSettings")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();

    for (key, value) in [
        ("permissionPreset", &settings.permission_preset),
        ("autoExecutionPolicy", &settings.auto_execution_policy),
        (
            "nonWorkspaceFileAccessPolicy",
            &settings.non_workspace_file_access_policy,
        ),
        ("remoteControlHostname", &settings.remote_control_hostname),
    ] {
        match value.as_deref().map(str::trim) {
            Some(v) if !v.is_empty() => {
                user.insert(key.to_string(), Value::String(v.to_string()));
            }
            _ => {
                user.remove(key);
            }
        }
    }

    for (key, value) in [
        ("enableTerminalSandbox", settings.enable_terminal_sandbox),
        ("enableAdc", settings.enable_adc),
    ] {
        match value {
            Some(v) => {
                user.insert(key.to_string(), Value::Bool(v));
            }
            None => {
                user.remove(key);
            }
        }
    }

    if user.is_empty() {
        map.remove("userSettings");
    } else {
        map.insert("userSettings".to_string(), Value::Object(user));
    }
}

// ============================================================================
// Public API
// ============================================================================

pub fn get_antigravity_config_status_for_home(
    home_dir: &Path,
) -> Result<AntigravityConfigStatus, String> {
    let root_dir = antigravity_root_dir_for_home(home_dir);
    let cli_settings_path = cli_settings_path_for_home(home_dir);
    let desktop_config_path = desktop_config_path_for_home(home_dir);
    let mcp_config_path = mcp_config_path_for_home(home_dir);
    let cli_db = antigravity_cli_dir_for_home(home_dir).join("conversation_summaries.db");
    let desktop_db = antigravity_desktop_dir_for_home(home_dir).join("conversation_summaries.db");

    let mcp_server_count = antigravity_mcp::load_antigravity_mcp_servers_for_home(home_dir)
        .map(|s| s.len() as u32)
        .unwrap_or(0);
    let trusted_workspace_count = read_json_object(&cli_settings_path, "Antigravity CLI settings")
        .map(|m| parse_cli_settings(&m).trusted_workspaces.len() as u32)
        .unwrap_or(0);

    Ok(AntigravityConfigStatus {
        root_dir: root_dir.to_string_lossy().to_string(),
        cli_settings_path: cli_settings_path.to_string_lossy().to_string(),
        cli_settings_exists: cli_settings_path.is_file(),
        desktop_config_path: desktop_config_path.to_string_lossy().to_string(),
        desktop_config_exists: desktop_config_path.is_file(),
        mcp_config_path: mcp_config_path.to_string_lossy().to_string(),
        mcp_config_exists: mcp_config_path.is_file(),
        cli_sessions_db_exists: cli_db.is_file(),
        desktop_sessions_db_exists: desktop_db.is_file(),
        mcp_server_count,
        trusted_workspace_count,
    })
}

pub fn get_antigravity_config_status() -> Result<AntigravityConfigStatus, String> {
    get_antigravity_config_status_for_home(&paths::get_home_dir()?)
}

pub fn read_antigravity_config_for_home(
    home_dir: &Path,
) -> Result<AntigravityConfigSnapshot, String> {
    let cli_map = read_json_object(
        &cli_settings_path_for_home(home_dir),
        "Antigravity CLI settings",
    )?;
    let desktop_map = read_json_object(
        &desktop_config_path_for_home(home_dir),
        "Antigravity shared config",
    )?;
    let cli = parse_cli_settings(&cli_map);
    let (desktop, plugins) = parse_desktop_config(&desktop_map);
    Ok(AntigravityConfigSnapshot {
        cli,
        desktop,
        plugins,
    })
}

pub fn read_antigravity_config() -> Result<AntigravityConfigSnapshot, String> {
    read_antigravity_config_for_home(&paths::get_home_dir()?)
}

pub fn save_antigravity_cli_settings_for_home(
    home_dir: &Path,
    settings: &AntigravityCliSettings,
) -> Result<(), String> {
    let path = cli_settings_path_for_home(home_dir);
    let mut map = read_json_object(&path, "Antigravity CLI settings")?;
    apply_cli_settings(&mut map, settings);
    write_json_object_private(&path, &map, "Antigravity CLI settings")
}

pub fn save_antigravity_cli_settings(settings: &AntigravityCliSettings) -> Result<(), String> {
    save_antigravity_cli_settings_for_home(&paths::get_home_dir()?, settings)
}

pub fn add_antigravity_trusted_workspace_for_home(
    home_dir: &Path,
    workspace_path: &str,
) -> Result<Vec<String>, String> {
    let trimmed = workspace_path.trim();
    if trimmed.is_empty() {
        return Err("Workspace path cannot be empty".to_string());
    }
    let path = cli_settings_path_for_home(home_dir);
    let mut map = read_json_object(&path, "Antigravity CLI settings")?;
    let mut settings = parse_cli_settings(&map);
    if !settings
        .trusted_workspaces
        .iter()
        .any(|existing| existing == trimmed)
    {
        settings.trusted_workspaces.push(trimmed.to_string());
    }
    apply_cli_settings(&mut map, &settings);
    write_json_object_private(&path, &map, "Antigravity CLI settings")?;
    Ok(settings.trusted_workspaces)
}

pub fn add_antigravity_trusted_workspace(workspace_path: &str) -> Result<Vec<String>, String> {
    add_antigravity_trusted_workspace_for_home(&paths::get_home_dir()?, workspace_path)
}

pub fn remove_antigravity_trusted_workspace_for_home(
    home_dir: &Path,
    workspace_path: &str,
) -> Result<Vec<String>, String> {
    let trimmed = workspace_path.trim();
    let path = cli_settings_path_for_home(home_dir);
    let mut map = read_json_object(&path, "Antigravity CLI settings")?;
    let mut settings = parse_cli_settings(&map);
    settings
        .trusted_workspaces
        .retain(|existing| existing != trimmed);
    apply_cli_settings(&mut map, &settings);
    write_json_object_private(&path, &map, "Antigravity CLI settings")?;
    Ok(settings.trusted_workspaces)
}

pub fn remove_antigravity_trusted_workspace(workspace_path: &str) -> Result<Vec<String>, String> {
    remove_antigravity_trusted_workspace_for_home(&paths::get_home_dir()?, workspace_path)
}

pub fn save_antigravity_desktop_settings_for_home(
    home_dir: &Path,
    settings: &AntigravityDesktopUserSettings,
) -> Result<(), String> {
    let path = desktop_config_path_for_home(home_dir);
    let mut map = read_json_object(&path, "Antigravity shared config")?;
    apply_desktop_settings(&mut map, settings);
    write_json_object_private(&path, &map, "Antigravity shared config")
}

pub fn save_antigravity_desktop_settings(
    settings: &AntigravityDesktopUserSettings,
) -> Result<(), String> {
    save_antigravity_desktop_settings_for_home(&paths::get_home_dir()?, settings)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn reads_defaults_when_files_do_not_exist() {
        let temp = TempDir::new().unwrap();
        let snapshot = read_antigravity_config_for_home(temp.path()).unwrap();
        assert_eq!(snapshot.cli, AntigravityCliSettings::default());
        assert_eq!(snapshot.desktop, AntigravityDesktopUserSettings::default());
        assert!(snapshot.plugins.is_empty());

        let status = get_antigravity_config_status_for_home(temp.path()).unwrap();
        assert!(!status.cli_settings_exists);
        assert!(!status.desktop_config_exists);
        assert_eq!(status.mcp_server_count, 0);
        assert_eq!(status.trusted_workspace_count, 0);
    }

    #[test]
    fn cli_settings_save_preserves_unknown_keys_and_omits_defaults() {
        let temp = TempDir::new().unwrap();
        let settings_path = cli_settings_path_for_home(temp.path());
        std::fs::create_dir_all(settings_path.parent().unwrap()).unwrap();
        std::fs::write(
            &settings_path,
            r#"{
  "$schema": "https://antigravity.google/schemas/v1/settings.json",
  "modelProvider": "gemini",
  "statusLine": { "command": "echo hi", "enabled": true },
  "voice": { "voice": "Fola", "volume": 80 },
  "colorScheme": "tokyo night",
  "showFeedbackSurvey": false
}"#,
        )
        .unwrap();

        let mut snapshot = read_antigravity_config_for_home(temp.path()).unwrap();
        assert_eq!(snapshot.cli.model_provider.as_deref(), Some("gemini"));
        assert_eq!(snapshot.cli.color_scheme.as_deref(), Some("tokyo night"));
        assert!(!snapshot.cli.show_feedback_survey);

        // Reset colorScheme to default ("terminal") and enable thinking + orchestrator.
        snapshot.cli.color_scheme = Some("terminal".to_string());
        snapshot.cli.show_thinking = true;
        snapshot.cli.orchestrator_planner = Some("Gemini 4 Neon (High)".to_string());
        snapshot.cli.permissions.allow = vec!["command(git status)".to_string()];
        snapshot.cli.usage_indicators = vec!["context".to_string(), "quota".to_string()];

        save_antigravity_cli_settings_for_home(temp.path(), &snapshot.cli).unwrap();

        let raw: Value =
            serde_json::from_str(&std::fs::read_to_string(&settings_path).unwrap()).unwrap();
        // Unknown keys survived intact.
        assert_eq!(
            raw["$schema"],
            "https://antigravity.google/schemas/v1/settings.json"
        );
        assert_eq!(raw["modelProvider"], "gemini");
        assert_eq!(raw["statusLine"]["command"], "echo hi");
        assert_eq!(raw["voice"]["voice"], "Fola");
        // Default values omitted.
        assert!(raw.get("colorScheme").is_none());
        assert!(raw.get("copyOnSelect").is_none());
        // Non-defaults written.
        assert_eq!(raw["showThinking"], true);
        assert_eq!(raw["showFeedbackSurvey"], false);
        assert_eq!(raw["orchestrator"]["planner"], "Gemini 4 Neon (High)");
        assert_eq!(raw["permissions"]["allow"][0], "command(git status)");
        assert_eq!(raw["usageIndicators"][1], "quota");
    }

    #[test]
    fn trusted_workspaces_add_dedup_and_remove() {
        let temp = TempDir::new().unwrap();
        let list =
            add_antigravity_trusted_workspace_for_home(temp.path(), "/Users/dev/proj").unwrap();
        assert_eq!(list, vec!["/Users/dev/proj"]);

        let list =
            add_antigravity_trusted_workspace_for_home(temp.path(), "/Users/dev/proj").unwrap();
        assert_eq!(list, vec!["/Users/dev/proj"]);

        let list =
            remove_antigravity_trusted_workspace_for_home(temp.path(), "/Users/dev/proj").unwrap();
        assert!(list.is_empty());

        let raw: Value = serde_json::from_str(
            &std::fs::read_to_string(cli_settings_path_for_home(temp.path())).unwrap(),
        )
        .unwrap();
        assert!(raw.get("trustedWorkspaces").is_none());
    }

    #[test]
    fn desktop_settings_save_preserves_plugins_sidecars_and_unknown_user_keys() {
        let temp = TempDir::new().unwrap();
        let config_path = desktop_config_path_for_home(temp.path());
        std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        std::fs::write(
            &config_path,
            r#"{
  "plugins": { "swarm": { "enabled": true } },
  "sidecars": { "swarm/swarm_board": { "schemaVersion": 1 } },
  "userSettings": {
    "permissionPreset": "AGENT_PERMISSION_PRESET_TURBO",
    "permissionGrantsV2Migrated": true,
    "enableTerminalSandbox": false
  }
}"#,
        )
        .unwrap();

        let mut snapshot = read_antigravity_config_for_home(temp.path()).unwrap();
        assert_eq!(snapshot.plugins.len(), 1);
        assert_eq!(snapshot.plugins[0].name, "swarm");
        assert!(snapshot.plugins[0].enabled);
        assert_eq!(
            snapshot.desktop.permission_preset.as_deref(),
            Some("AGENT_PERMISSION_PRESET_TURBO")
        );

        snapshot.desktop.enable_terminal_sandbox = Some(true);
        snapshot.desktop.enable_adc = Some(true);
        save_antigravity_desktop_settings_for_home(temp.path(), &snapshot.desktop).unwrap();

        let raw: Value =
            serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
        assert_eq!(raw["plugins"]["swarm"]["enabled"], true);
        assert_eq!(raw["sidecars"]["swarm/swarm_board"]["schemaVersion"], 1);
        assert_eq!(raw["userSettings"]["permissionGrantsV2Migrated"], true);
        assert_eq!(raw["userSettings"]["enableTerminalSandbox"], true);
        assert_eq!(raw["userSettings"]["enableAdc"], true);
    }
}
