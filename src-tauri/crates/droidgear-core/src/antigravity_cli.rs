//! Antigravity CLI (`agy`) detection, model listing, quota probing, and Desktop app detection.
//!
//! DroidGear only probes `agy` (`--version`, `models`, `usage --json`) and never
//! installs or updates Antigravity on its own.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::paths;

pub const AGY_PROGRAM: &str = "agy";

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
const QUERY_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_OUTPUT_CHARS: usize = 200;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
const CANDIDATES: [&str; 3] = ["agy.exe", "agy.cmd", "agy"];

#[cfg(not(target_os = "windows"))]
const CANDIDATES: [&str; 1] = ["agy"];

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityCliStatus {
    pub installed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub desktop_installed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityInstallCommand {
    pub id: String,
    pub label: String,
    pub command: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityModelOption {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityQuotaBucket {
    pub id: String,
    pub name: String,
    pub description: String,
    pub window: String,
    pub remaining_fraction: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_time: Option<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityQuotaGroup {
    pub name: String,
    pub description: String,
    pub buckets: Vec<AntigravityQuotaBucket>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityQuotaUsage {
    pub description: String,
    pub groups: Vec<AntigravityQuotaGroup>,
    pub fetched_at: String,
}

// ============================================================================
// Install commands
// ============================================================================

/// Official Antigravity CLI install commands from <https://antigravity.google/docs/getting-started>.
pub fn agy_install_commands() -> Vec<AntigravityInstallCommand> {
    vec![
        AntigravityInstallCommand {
            id: "unix".to_string(),
            label: "macOS / Linux".to_string(),
            command: "curl -fsSL https://antigravity.google/cli/install.sh | bash".to_string(),
        },
        AntigravityInstallCommand {
            id: "powershell".to_string(),
            label: "Windows (PowerShell)".to_string(),
            command: "irm https://antigravity.google/cli/install.ps1 | iex".to_string(),
        },
        AntigravityInstallCommand {
            id: "cmd".to_string(),
            label: "Windows (CMD)".to_string(),
            command: "curl -fsSL https://antigravity.google/cli/install.cmd -o install.cmd && install.cmd && del install.cmd".to_string(),
        },
    ]
}

// ============================================================================
// Program resolution & process execution
// ============================================================================

fn candidate_programs() -> Vec<String> {
    let mut programs: Vec<String> = CANDIDATES.iter().map(|s| (*s).to_string()).collect();

    if let Ok(home) = paths::get_home_dir() {
        #[cfg(not(target_os = "windows"))]
        {
            let local_bin = home.join(".local").join("bin").join("agy");
            if local_bin.is_file() {
                programs.push(local_bin.to_string_lossy().to_string());
            }
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
                let win_bin = PathBuf::from(local_app_data)
                    .join("agy")
                    .join("bin")
                    .join("agy.exe");
                if win_bin.is_file() {
                    programs.push(win_bin.to_string_lossy().to_string());
                }
            }
        }
    }

    programs
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| {
            if line.chars().count() > MAX_OUTPUT_CHARS {
                line.chars().take(MAX_OUTPUT_CHARS).collect()
            } else {
                line.to_string()
            }
        })
}

fn run_program(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<(String, String), String> {
    let mut command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("Failed to start {program}: {error}"))?;
    let deadline = Instant::now() + timeout;
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(error) => return Err(format!("Failed while waiting for {program}: {error}")),
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("Failed to read {program} output: {error}"))?;
    if timed_out {
        return Err(format!("{program} timed out after {}s", timeout.as_secs()));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !output.status.success() {
        let detail = first_line(&stderr)
            .or_else(|| first_line(&stdout))
            .unwrap_or_default();
        return Err(format!(
            "{program} exited with {:?}: {detail}",
            output.status.code()
        ));
    }
    Ok((stdout, stderr))
}

pub fn resolve_agy_program() -> Option<String> {
    candidate_programs()
        .into_iter()
        .find(|program| run_program(program, &["--version"], VERSION_TIMEOUT).is_ok())
}

fn detect_desktop_app() -> (bool, Option<String>) {
    #[cfg(target_os = "macos")]
    {
        let mut candidates = vec![PathBuf::from("/Applications/Antigravity.app")];
        if let Ok(home) = paths::get_home_dir() {
            candidates.push(home.join("Applications").join("Antigravity.app"));
        }
        for path in candidates {
            if path.exists() {
                return (true, Some(path.to_string_lossy().to_string()));
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            let candidate = PathBuf::from(local_app_data)
                .join("Programs")
                .join("Antigravity")
                .join("Antigravity.exe");
            if candidate.is_file() {
                return (true, Some(candidate.to_string_lossy().to_string()));
            }
        }
    }
    if let Ok(home) = paths::get_home_dir() {
        let desktop_dir = crate::antigravity::antigravity_desktop_dir_for_home(&home);
        if desktop_dir.join("antigravity_state.pbtxt").is_file()
            || desktop_dir.join("conversation_summaries.db").is_file()
        {
            return (true, Some(desktop_dir.to_string_lossy().to_string()));
        }
    }
    (false, None)
}

/// Probe `agy --version` and Antigravity Desktop presence. Never fails.
pub fn detect_agy_cli() -> AntigravityCliStatus {
    let (desktop_installed, desktop_path) = detect_desktop_app();
    let mut last_error = String::from("agy executable not found");

    for program in candidate_programs() {
        match run_program(&program, &["--version"], VERSION_TIMEOUT) {
            Ok((stdout, stderr)) => {
                let version = first_line(&stdout).or_else(|| first_line(&stderr));
                return AntigravityCliStatus {
                    installed: true,
                    program: Some(program),
                    version,
                    error: None,
                    desktop_installed,
                    desktop_path,
                };
            }
            Err(error) => {
                last_error = error;
            }
        }
    }

    AntigravityCliStatus {
        installed: false,
        program: None,
        version: None,
        error: Some(last_error),
        desktop_installed,
        desktop_path,
    }
}

// ============================================================================
// Pure parsers (unit-tested)
// ============================================================================

/// Parse `agy models` stdout (`<id>\t<label>` lines, ignoring status lines).
pub fn parse_agy_models_output(stdout: &str) -> Vec<AntigravityModelOption> {
    let mut models = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Fetching") {
            continue;
        }
        if let Some((id, label)) = trimmed.split_once('\t') {
            let id = id.trim();
            let label = label.trim();
            if !id.is_empty() && !label.is_empty() {
                models.push(AntigravityModelOption {
                    id: id.to_string(),
                    label: label.to_string(),
                });
            }
        }
    }
    models
}

/// Parse `agy usage --json` stdout into structured quota groups.
pub fn parse_agy_usage_json(stdout: &str) -> Result<AntigravityQuotaUsage, String> {
    let trimmed = stdout.trim();
    // Some CLI versions may print status text before the JSON line; find the first `{`.
    let json_slice = trimmed
        .find('{')
        .map(|idx| &trimmed[idx..])
        .unwrap_or(trimmed);
    let root: Value = serde_json::from_str(json_slice)
        .map_err(|e| format!("Failed to parse agy usage JSON: {e}"))?;

    let data = root
        .get("command")
        .and_then(|c| c.get("data"))
        .ok_or_else(|| "Missing command.data in agy usage response".to_string())?;

    let description = data
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    let groups = data
        .get("groups")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|group| {
                    let name = group.get("name")?.as_str()?.to_string();
                    let description = group
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    let buckets = group
                        .get("buckets")
                        .and_then(Value::as_array)
                        .map(|b_arr| {
                            b_arr
                                .iter()
                                .filter_map(|b| {
                                    Some(AntigravityQuotaBucket {
                                        id: b
                                            .get("id")
                                            .and_then(Value::as_str)
                                            .unwrap_or_default()
                                            .to_string(),
                                        name: b.get("name")?.as_str()?.to_string(),
                                        description: b
                                            .get("description")
                                            .and_then(Value::as_str)
                                            .unwrap_or_default()
                                            .to_string(),
                                        window: b
                                            .get("window")
                                            .and_then(Value::as_str)
                                            .unwrap_or_default()
                                            .to_string(),
                                        remaining_fraction: b
                                            .get("remaining_fraction")
                                            .and_then(Value::as_f64)
                                            .unwrap_or(0.0)
                                            .clamp(0.0, 1.0),
                                        reset_time: b
                                            .get("reset_time")
                                            .and_then(Value::as_str)
                                            .filter(|s| !s.is_empty())
                                            .map(ToString::to_string),
                                        disabled: b
                                            .get("disabled")
                                            .and_then(Value::as_bool)
                                            .unwrap_or(false),
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(AntigravityQuotaGroup {
                        name,
                        description,
                        buckets,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(AntigravityQuotaUsage {
        description,
        groups,
        fetched_at: Utc::now().to_rfc3339(),
    })
}

pub fn list_agy_models() -> Result<Vec<AntigravityModelOption>, String> {
    let program = resolve_agy_program()
        .ok_or_else(|| "Antigravity CLI (agy) is not installed".to_string())?;
    let (stdout, _stderr) = run_program(&program, &["models"], QUERY_TIMEOUT)?;
    Ok(parse_agy_models_output(&stdout))
}

pub fn get_agy_quota_usage() -> Result<AntigravityQuotaUsage, String> {
    let program = resolve_agy_program()
        .ok_or_else(|| "Antigravity CLI (agy) is not installed".to_string())?;
    let (stdout, _stderr) = run_program(&program, &["usage", "--json"], QUERY_TIMEOUT)?;
    parse_agy_usage_json(&stdout)
}

/// Build the shell command for the in-app terminal to start or resume `agy`.
pub fn build_agy_launch_command(conversation_id: Option<&str>) -> String {
    match conversation_id.map(str::trim).filter(|s| !s.is_empty()) {
        Some(id) => {
            let escaped = id.replace('\'', "'\\''");
            format!("{AGY_PROGRAM} --resume '{escaped}'")
        }
        None => AGY_PROGRAM.to_string(),
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_agy_models_output() {
        let sample = "Fetching available models...\ngemini-4-neon-high\tGemini 4 Neon (High)\nclaude-opus-5-5-high\tClaude Opus 5.5 (High)\n\n";
        let models = parse_agy_models_output(sample);
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].id, "gemini-4-neon-high");
        assert_eq!(models[0].label, "Gemini 4 Neon (High)");
        assert_eq!(models[1].id, "claude-opus-5-5-high");
    }

    #[test]
    fn parses_agy_usage_json() {
        let sample = r#"{"status":"SUCCESS","command":{"name":"usage","data":{"description":"Quota summary","groups":[{"name":"Gemini Models","description":"Gemini models","buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","description":"82% left","window":"weekly","remaining_fraction":0.82,"reset_time":"2026-12-20T07:31:13Z"},{"id":"gemini-5h","name":"Five Hour Limit Remaining","description":"disabled","window":"5h","disabled":true,"remaining_fraction":1}]}]}}}"#;
        let quota = parse_agy_usage_json(sample).unwrap();
        assert_eq!(quota.description, "Quota summary");
        assert_eq!(quota.groups.len(), 1);
        assert_eq!(quota.groups[0].buckets.len(), 2);
        assert!((quota.groups[0].buckets[0].remaining_fraction - 0.82).abs() < 1e-6);
        assert!(quota.groups[0].buckets[1].disabled);
    }

    #[test]
    fn builds_launch_command_for_new_and_resumed_session() {
        assert_eq!(build_agy_launch_command(None), "agy");
        assert_eq!(
            build_agy_launch_command(Some("abc-123")),
            "agy --resume 'abc-123'"
        );
    }
}
