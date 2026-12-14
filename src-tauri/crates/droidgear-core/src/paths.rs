use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::path::{Path, PathBuf};

// ============================================================================
// Types (compatible with existing Tauri bindings)
// ============================================================================

/// User-defined configuration paths (only stores explicitly set paths)
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPaths {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opencode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opencode_auth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claude: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openclaw: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hermes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub omp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antigravity: Option<String>,
}

/// Effective path info with default indicator
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EffectivePath {
    pub key: String,
    pub path: String,
    pub is_default: bool,
}

/// All effective paths
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EffectivePaths {
    pub factory: EffectivePath,
    pub opencode: EffectivePath,
    pub opencode_auth: EffectivePath,
    pub codex: EffectivePath,
    pub claude: EffectivePath,
    pub openclaw: EffectivePath,
    pub hermes: EffectivePath,
    pub pi: EffectivePath,
    pub omp: EffectivePath,
    pub minimax: EffectivePath,
    pub antigravity: EffectivePath,
}

/// WSL distribution info
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WslDistro {
    pub name: String,
    pub is_default: bool,
    pub version: u8,
    pub state: String,
}

/// WSL information including distributions and current user
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WslInfo {
    pub available: bool,
    pub distros: Vec<WslDistro>,
}

// ============================================================================
// Core path resolution
// ============================================================================

const SETTINGS_FILE: &str = "settings.json";

pub fn get_home_dir() -> Result<PathBuf, String> {
    let result = dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string());
    match &result {
        Ok(home) => log::info!("Resolved home directory: {}", home.display()),
        Err(e) => log::error!("Failed to resolve home directory: {e}"),
    }
    result
}

pub fn droidgear_dir_from_home(home_dir: &Path) -> PathBuf {
    home_dir.join(".droidgear")
}

pub fn get_droidgear_settings_path_for_home(home_dir: &Path) -> PathBuf {
    droidgear_dir_from_home(home_dir).join(SETTINGS_FILE)
}

fn read_droidgear_settings_from_path(path: &Path) -> Result<Value, String> {
    if !path.exists() {
        return Ok(serde_json::json!({}));
    }
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("Failed to read settings: {e}"))?;
    if content.trim().is_empty() {
        return Ok(serde_json::json!({}));
    }
    serde_json::from_str(&content).map_err(|e| format!("Failed to parse settings: {e}"))
}

/// Public wrapper for reading droidgear settings from a path
pub fn read_droidgear_settings_from_path_internal(path: &Path) -> Result<Value, String> {
    read_droidgear_settings_from_path(path)
}

fn write_droidgear_settings_to_path(path: &Path, settings: &Value) -> Result<(), String> {
    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    crate::storage::atomic_write(path, content.as_bytes())
        .map_err(|e| format!("Failed to write settings: {e}"))
}

/// Public wrapper for writing droidgear settings to a path
pub fn write_droidgear_settings_to_path_internal(
    path: &Path,
    settings: &Value,
) -> Result<(), String> {
    write_droidgear_settings_to_path(path, settings)
}

fn load_config_paths_from_settings(settings: &Value) -> ConfigPaths {
    settings
        .get("configPaths")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

pub fn load_config_paths() -> ConfigPaths {
    match get_home_dir() {
        Ok(home) => load_config_paths_for_home(&home),
        Err(_) => ConfigPaths::default(),
    }
}

pub fn load_config_paths_for_home(home_dir: &Path) -> ConfigPaths {
    let path = get_droidgear_settings_path_for_home(home_dir);
    match read_droidgear_settings_from_path(&path) {
        Ok(settings) => load_config_paths_from_settings(&settings),
        Err(_) => ConfigPaths::default(),
    }
}

pub fn get_default_paths_for_home(home_dir: &Path) -> Result<EffectivePaths, String> {
    Ok(EffectivePaths {
        factory: EffectivePath {
            key: "factory".to_string(),
            path: default_factory_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        opencode: EffectivePath {
            key: "opencode".to_string(),
            path: default_opencode_config_dir_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        opencode_auth: EffectivePath {
            key: "opencodeAuth".to_string(),
            path: default_opencode_auth_dir_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        codex: EffectivePath {
            key: "codex".to_string(),
            path: default_codex_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        claude: EffectivePath {
            key: "claude".to_string(),
            path: default_claude_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        openclaw: EffectivePath {
            key: "openclaw".to_string(),
            path: default_openclaw_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        hermes: EffectivePath {
            key: "hermes".to_string(),
            path: default_hermes_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        pi: EffectivePath {
            key: "pi".to_string(),
            path: default_pi_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        omp: EffectivePath {
            key: "omp".to_string(),
            path: default_omp_home_for_home(home_dir)?
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        minimax: EffectivePath {
            key: "minimax".to_string(),
            path: default_minimax_home_for_home(home_dir)
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
        antigravity: EffectivePath {
            key: "antigravity".to_string(),
            path: default_antigravity_home_for_home(home_dir)
                .to_string_lossy()
                .to_string(),
            is_default: true,
        },
    })
}

pub fn get_effective_paths_for_home(home_dir: &Path) -> Result<EffectivePaths, String> {
    let config = load_config_paths_for_home(home_dir);

    let factory_path = get_factory_home_for_home(home_dir, &config)?;
    let opencode_path = get_opencode_config_dir_for_home(home_dir, &config)?;
    let opencode_auth_path = get_opencode_auth_dir_for_home(home_dir, &config)?;
    let codex_path = get_codex_home_for_home(home_dir, &config)?;
    let claude_path = get_claude_home_for_home(home_dir, &config)?;
    let openclaw_path = get_openclaw_home_for_home(home_dir, &config)?;
    let hermes_path = get_hermes_home_for_home(home_dir, &config)?;
    let pi_path = get_pi_home_for_home(home_dir, &config)?;
    let omp_path = get_omp_home_for_home(home_dir, &config)?;
    let minimax_path = crate::minimax::resolve_minimax_home(
        home_dir,
        &config,
        crate::minimax::minimax_home_env_override().as_deref(),
    );
    let antigravity_path = get_antigravity_home_for_home(home_dir, &config);

    Ok(EffectivePaths {
        factory: EffectivePath {
            key: "factory".to_string(),
            path: factory_path.to_string_lossy().to_string(),
            is_default: config.factory.is_none(),
        },
        opencode: EffectivePath {
            key: "opencode".to_string(),
            path: opencode_path.to_string_lossy().to_string(),
            is_default: config.opencode.is_none(),
        },
        opencode_auth: EffectivePath {
            key: "opencodeAuth".to_string(),
            path: opencode_auth_path.to_string_lossy().to_string(),
            is_default: config.opencode_auth.is_none(),
        },
        codex: EffectivePath {
            key: "codex".to_string(),
            path: codex_path.to_string_lossy().to_string(),
            is_default: config.codex.is_none(),
        },
        claude: EffectivePath {
            key: "claude".to_string(),
            path: claude_path.to_string_lossy().to_string(),
            is_default: config.claude.is_none(),
        },
        openclaw: EffectivePath {
            key: "openclaw".to_string(),
            path: openclaw_path.to_string_lossy().to_string(),
            is_default: config.openclaw.is_none(),
        },
        hermes: EffectivePath {
            key: "hermes".to_string(),
            path: hermes_path.to_string_lossy().to_string(),
            is_default: config.hermes.is_none(),
        },
        pi: EffectivePath {
            key: "pi".to_string(),
            path: pi_path.to_string_lossy().to_string(),
            is_default: config.pi.is_none(),
        },
        omp: EffectivePath {
            key: "omp".to_string(),
            path: omp_path.to_string_lossy().to_string(),
            is_default: config.omp.is_none(),
        },
        minimax: EffectivePath {
            key: "minimax".to_string(),
            path: minimax_path.to_string_lossy().to_string(),
            is_default: config.minimax.is_none(),
        },
        antigravity: EffectivePath {
            key: "antigravity".to_string(),
            path: antigravity_path.to_string_lossy().to_string(),
            is_default: config.antigravity.is_none(),
        },
    })
}

pub fn get_effective_paths() -> Result<EffectivePaths, String> {
    let home = get_home_dir()?;
    let mut paths = get_effective_paths_for_home(&home)?;
    // On Windows, use WSL-aware default for Hermes when no custom path is set
    if paths.hermes.is_default {
        paths.hermes.path = default_hermes_home_with_priority(&home)?
            .to_string_lossy()
            .to_string();
    }
    Ok(paths)
}

pub fn get_default_paths() -> Result<EffectivePaths, String> {
    let home = get_home_dir()?;
    let mut paths = get_default_paths_for_home(&home)?;
    // On Windows, resolve hermes path with priority
    paths.hermes.path = default_hermes_home_with_priority(&home)?
        .to_string_lossy()
        .to_string();
    Ok(paths)
}

pub fn save_config_path(key: &str, path: &str) -> Result<(), String> {
    save_config_path_for_home(&get_home_dir()?, key, path)
}

pub fn save_config_path_for_home(home_dir: &Path, key: &str, path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("Path cannot be empty".to_string());
    }

    let settings_path = get_droidgear_settings_path_for_home(home_dir);
    let mut settings = read_droidgear_settings_from_path(&settings_path)?;

    let config_paths = settings
        .as_object_mut()
        .ok_or("Invalid settings format")?
        .entry("configPaths")
        .or_insert_with(|| serde_json::json!({}));

    let obj = config_paths
        .as_object_mut()
        .ok_or("Invalid configPaths format")?;

    let storage_key = match key {
        "factory" => "factory",
        "opencode" => "opencode",
        "opencodeAuth" => "opencodeAuth",
        "codex" => "codex",
        "claude" => "claude",
        "openclaw" => "openclaw",
        "hermes" => "hermes",
        "pi" => "pi",
        "omp" => "omp",
        "minimax" => "minimax",
        "antigravity" => "antigravity",
        _ => return Err(format!("Unknown config path key: {key}")),
    };

    obj.insert(storage_key.to_string(), serde_json::json!(path));
    write_droidgear_settings_to_path(&settings_path, &settings)?;
    Ok(())
}

pub fn reset_config_path(key: &str) -> Result<(), String> {
    reset_config_path_for_home(&get_home_dir()?, key)
}

pub fn reset_config_path_for_home(home_dir: &Path, key: &str) -> Result<(), String> {
    let settings_path = get_droidgear_settings_path_for_home(home_dir);
    let mut settings = read_droidgear_settings_from_path(&settings_path)?;

    if let Some(obj) = settings.as_object_mut() {
        if let Some(config_paths) = obj.get_mut("configPaths") {
            if let Some(paths_obj) = config_paths.as_object_mut() {
                let storage_key = match key {
                    "factory" => "factory",
                    "opencode" => "opencode",
                    "opencodeAuth" => "opencodeAuth",
                    "codex" => "codex",
                    "claude" => "claude",
                    "openclaw" => "openclaw",
                    "hermes" => "hermes",
                    "pi" => "pi",
                    "omp" => "omp",
                    "minimax" => "minimax",
                    "antigravity" => "antigravity",
                    _ => return Err(format!("Unknown config path key: {key}")),
                };
                paths_obj.remove(storage_key);

                if paths_obj.is_empty() {
                    obj.remove("configPaths");
                }
            }
        }
    }

    write_droidgear_settings_to_path(&settings_path, &settings)?;
    Ok(())
}

// ============================================================================
// Default path getters
// ============================================================================

fn default_factory_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".factory"))
}

fn default_opencode_config_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".config").join("opencode"))
}

fn default_opencode_auth_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".local").join("share").join("opencode"))
}

fn default_codex_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".codex"))
}

fn default_claude_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".claude"))
}

fn default_openclaw_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".openclaw"))
}

fn default_hermes_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".hermes"))
}

/// On Windows, resolve hermes home with priority:
/// 1. User config at AppData/Local/hermes (if exists)
/// 2. Main config at home_dir/.hermes
/// 3. WSL path
fn default_hermes_home_with_priority(home_dir: &Path) -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        // 1. User config at AppData/Local/hermes
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            let user_path = PathBuf::from(local_app_data).join("hermes");
            if user_path.join("config.yaml").exists() {
                return Ok(user_path);
            }
        }
        // 2. Main config at home_dir/.hermes
        let main_path = home_dir.join(".hermes");
        if main_path.join("config.yaml").exists() {
            return Ok(main_path);
        }
        // 3. WSL path
        if let Ok(wsl_info) = get_wsl_info() {
            if let Some(distro) = wsl_info.distros.iter().find(|d| d.is_default) {
                if let Ok(username) = get_wsl_username(&distro.name) {
                    if let Ok(wsl_path) = build_wsl_path(&distro.name, &username, "hermes") {
                        return Ok(PathBuf::from(wsl_path));
                    }
                }
            }
        }
        // 4. Default to main config location
        Ok(main_path)
    }
    #[cfg(not(target_os = "windows"))]
    default_hermes_home_for_home(home_dir)
}

/// Pi home defaults to `~/.pi/agent`
fn default_pi_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".pi").join("agent"))
}

/// OMP home defaults to `~/.omp/agent`
fn default_omp_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(home_dir.join(".omp").join("agent"))
}

/// MiniMax Code data directory defaults to `~/.minimax`.
fn default_minimax_home_for_home(home_dir: &Path) -> PathBuf {
    crate::minimax::default_minimax_home_for_home(home_dir)
}

/// Antigravity root data directory defaults to `~/.gemini`.
fn default_antigravity_home_for_home(home_dir: &Path) -> PathBuf {
    home_dir.join(".gemini")
}

// ============================================================================
// Public path getters (honor overrides)
// ============================================================================

pub fn get_factory_home() -> Result<PathBuf, String> {
    let home = get_home_dir()?;
    let config = load_config_paths_for_home(&home);
    get_factory_home_for_home(&home, &config)
}

pub fn get_factory_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.factory {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_factory_home_for_home(home_dir),
    }
}

pub fn get_opencode_config_dir_for_home(
    home_dir: &Path,
    config: &ConfigPaths,
) -> Result<PathBuf, String> {
    match &config.opencode {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_opencode_config_dir_for_home(home_dir),
    }
}

pub fn get_opencode_auth_dir_for_home(
    home_dir: &Path,
    config: &ConfigPaths,
) -> Result<PathBuf, String> {
    match &config.opencode_auth {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_opencode_auth_dir_for_home(home_dir),
    }
}

pub fn get_codex_home() -> Result<PathBuf, String> {
    let home = get_home_dir()?;
    let config = load_config_paths_for_home(&home);
    get_codex_home_for_home(&home, &config)
}

pub fn get_codex_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.codex {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_codex_home_for_home(home_dir),
    }
}

pub fn get_claude_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.claude {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_claude_home_for_home(home_dir),
    }
}

pub fn get_openclaw_home_for_home(
    home_dir: &Path,
    config: &ConfigPaths,
) -> Result<PathBuf, String> {
    match &config.openclaw {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_openclaw_home_for_home(home_dir),
    }
}

pub fn get_hermes_home() -> Result<PathBuf, String> {
    let home = get_home_dir()?;
    let config = load_config_paths_for_home(&home);
    match &config.hermes {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_hermes_home_with_priority(&home),
    }
}

pub fn get_hermes_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.hermes {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_hermes_home_for_home(home_dir),
    }
}

pub fn get_pi_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.pi {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_pi_home_for_home(home_dir),
    }
}

pub fn get_omp_home() -> Result<PathBuf, String> {
    let home = get_home_dir()?;
    let config = load_config_paths_for_home(&home);
    get_omp_home_for_home(&home, &config)
}

pub fn get_omp_home_for_home(home_dir: &Path, config: &ConfigPaths) -> Result<PathBuf, String> {
    match &config.omp {
        Some(custom) => Ok(PathBuf::from(custom)),
        None => default_omp_home_for_home(home_dir),
    }
}

pub fn get_antigravity_home() -> Result<PathBuf, String> {
    let home = get_home_dir()?;
    let config = load_config_paths_for_home(&home);
    Ok(get_antigravity_home_for_home(&home, &config))
}

pub fn get_antigravity_home_for_home(home_dir: &Path, config: &ConfigPaths) -> PathBuf {
    match &config.antigravity {
        Some(custom) => PathBuf::from(custom),
        None => default_antigravity_home_for_home(home_dir),
    }
}

// ============================================================================
// WSL (Windows only)
// ============================================================================

#[cfg(not(target_os = "windows"))]
pub fn get_wsl_info() -> Result<WslInfo, String> {
    Ok(WslInfo {
        available: false,
        distros: vec![],
    })
}

/// `CREATE_NO_WINDOW` — prevents a console window from flashing when spawning
/// WSL helper processes on Windows.
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
pub fn get_wsl_info() -> Result<WslInfo, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let output = Command::new("wsl")
        .args(["-l", "-v"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match output {
        Ok(output) => {
            if !output.status.success() {
                return Ok(WslInfo {
                    available: false,
                    distros: vec![],
                });
            }

            let stdout = String::from_utf8_lossy(&output.stdout);
            let distros = parse_wsl_list(&stdout);

            Ok(WslInfo {
                available: !distros.is_empty(),
                distros,
            })
        }
        Err(_e) => Ok(WslInfo {
            available: false,
            distros: vec![],
            // keep error out of UI - matches previous behavior
        }),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn get_wsl_username(_distro: &str) -> Result<String, String> {
    Err("WSL is only available on Windows".to_string())
}

#[cfg(target_os = "windows")]
pub fn get_wsl_username(distro: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let output = Command::new("wsl")
        .args(["-d", distro, "whoami"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run wsl whoami: {e}"))?;

    if !output.status.success() {
        return Err("Failed to get WSL username".to_string());
    }

    let username = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if username.is_empty() {
        return Err("Empty username returned from WSL".to_string());
    }
    Ok(username)
}

pub fn build_wsl_path(distro: &str, username: &str, config_key: &str) -> Result<String, String> {
    let subdir = match config_key {
        "factory" => ".factory",
        "opencode" => ".config/opencode",
        "opencodeAuth" => ".local/share/opencode",
        "codex" => ".codex",
        "claude" => ".claude",
        "openclaw" => ".openclaw",
        "hermes" => ".hermes",
        "pi" => ".pi/agent",
        "minimax" => ".minimax",
        "antigravity" => ".gemini",
        _ => return Err(format!("Unknown config key: {config_key}")),
    };

    Ok(format!(r"\\wsl$\{}\home\{}\{}", distro, username, subdir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn default_paths_include_claude() {
        let temp = TempDir::new().unwrap();
        let paths = get_default_paths_for_home(temp.path()).unwrap();

        assert_eq!(paths.claude.key, "claude");
        assert!(paths.claude.is_default);
        assert!(paths.claude.path.ends_with(".claude"));
    }

    #[test]
    fn effective_paths_use_custom_claude_override() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let custom_claude = home.join("custom-claude");

        save_config_path_for_home(home, "claude", &custom_claude.to_string_lossy()).unwrap();

        let config = load_config_paths_for_home(home);
        assert_eq!(
            config.claude.as_deref(),
            Some(custom_claude.to_string_lossy().as_ref())
        );

        let effective = get_effective_paths_for_home(home).unwrap();
        assert_eq!(effective.claude.path, custom_claude.to_string_lossy());
        assert!(!effective.claude.is_default);
    }

    #[test]
    fn reset_config_path_clears_claude_override() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let custom_claude = home.join("custom-claude");

        save_config_path_for_home(home, "claude", &custom_claude.to_string_lossy()).unwrap();
        reset_config_path_for_home(home, "claude").unwrap();

        let config = load_config_paths_for_home(home);
        assert_eq!(config.claude, None);

        let effective = get_effective_paths_for_home(home).unwrap();
        assert!(effective.claude.is_default);
        assert!(effective.claude.path.ends_with(".claude"));
    }

    #[test]
    fn build_wsl_path_supports_claude() {
        let path = build_wsl_path("Ubuntu", "dl", "claude").unwrap();
        assert_eq!(path, r"\\wsl$\Ubuntu\home\dl\.claude");
    }

    #[test]
    fn effective_paths_use_custom_minimax_override() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let custom = home.join("custom-minimax");

        save_config_path_for_home(home, "minimax", &custom.to_string_lossy()).unwrap();

        let effective = get_effective_paths_for_home(home).unwrap();
        assert_eq!(effective.minimax.path, custom.to_string_lossy());
        assert!(!effective.minimax.is_default);

        reset_config_path_for_home(home, "minimax").unwrap();
        let effective = get_effective_paths_for_home(home).unwrap();
        assert!(effective.minimax.is_default);
    }

    #[test]
    fn build_wsl_path_supports_minimax() {
        let path = build_wsl_path("Ubuntu", "dl", "minimax").unwrap();
        assert_eq!(path, r"\\wsl$\Ubuntu\home\dl\.minimax");
    }

    #[test]
    fn effective_paths_use_custom_antigravity_override() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let custom = home.join("custom-gemini");

        save_config_path_for_home(home, "antigravity", &custom.to_string_lossy()).unwrap();

        let effective = get_effective_paths_for_home(home).unwrap();
        assert_eq!(effective.antigravity.path, custom.to_string_lossy());
        assert!(!effective.antigravity.is_default);

        reset_config_path_for_home(home, "antigravity").unwrap();
        let effective = get_effective_paths_for_home(home).unwrap();
        assert!(effective.antigravity.is_default);
        assert!(effective.antigravity.path.ends_with(".gemini"));
    }

    #[test]
    fn build_wsl_path_supports_antigravity() {
        let path = build_wsl_path("Ubuntu", "dl", "antigravity").unwrap();
        assert_eq!(path, r"\\wsl$\Ubuntu\home\dl\.gemini");
    }
}

#[cfg(target_os = "windows")]
fn parse_wsl_list(output: &str) -> Vec<WslDistro> {
    let mut distros = Vec::new();

    for line in output.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let line: String = line
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '*' || *c == '-')
            .collect();

        let is_default = line.starts_with('*');
        let line = line.trim_start_matches('*').trim();

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let version: u8 = parts.last().and_then(|v| v.parse().ok()).unwrap_or(2);
            let state = parts[parts.len() - 2].to_string();
            let name = parts[..parts.len() - 2].join(" ");

            if !name.is_empty() {
                distros.push(WslDistro {
                    name,
                    is_default,
                    version,
                    state,
                });
            }
        }
    }

    distros
}
