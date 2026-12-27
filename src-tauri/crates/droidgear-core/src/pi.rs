//! Pi Coding Agent configuration management (core).
//!
//! Provides type definitions and path helpers for Pi's `~/.pi/agent/models.json`
//! configuration. Pi uses a provider-model hierarchy similar to OpenClaw.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use uuid::Uuid;

use crate::{paths, storage};

// ============================================================================
// Types
// ============================================================================

/// Pi model cost tier. Rates are in dollars per million tokens.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiModelCostTier {
    pub input_tokens_above: u32,
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

/// Pi model cost configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiModelCost {
    #[serde(default)]
    pub input: f64,
    #[serde(default)]
    pub output: f64,
    #[serde(default)]
    pub cache_read: f64,
    #[serde(default)]
    pub cache_write: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiers: Option<Vec<PiModelCostTier>>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Pi compatibility configuration. Unknown fields are retained for newer pi versions.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiCompatConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_store: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_developer_role: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_reasoning_effort: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort_map: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_usage_in_streaming: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_tool_result_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_assistant_after_tool_result: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_thinking_as_text: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_reasoning_content_on_assistant_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_strict_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_long_cache_retention: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_eager_tool_input_streaming: Option<bool>,
    /// Force adaptive thinking (thinking.type: adaptive + output_config.effort)
    /// regardless of model ID. Required by Anthropic-compatible upstreams for
    /// models like claude-opus-5-5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_adaptive_thinking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_router_routing: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vercel_gateway_routing: Option<serde_json::Value>,
    // Upstream additions (pi docs/models-configuration.md, checked 2026-11-06).
    // They are modeled so the GUI can round-trip them; unknown future keys are
    // still preserved by the lossless apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_finish_reason: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_non_null_assistant_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_template_kwargs: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_template_args: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zai_tool_stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_token_budget_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_thinking_token_budget: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_openai_grammar_tools: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_mid_convo_system_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_mid_convo_tool_additions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_session_affinity_headers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_affinity_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache_key_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vllm_priority: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_additional_tools: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_tool_search: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_explicit_prompt_cache_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_mid_convo_effort: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_max_output_tokens: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_cache_control_on_tools: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_temperature: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_empty_signature: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_strict_tools: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_mid_convo_tool_changes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_message_threads: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_fallback_models: Option<serde_json::Value>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Pi model definition
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiModel {
    pub id: String,
    /// Operation discriminator (`chat` | `image` | `classifier`); omitted means
    /// chat (upstream models-configuration.md).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default)]
    pub reasoning: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_level_map: Option<HashMap<String, Option<String>>>,
    #[serde(default = "default_input")]
    pub input: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_limits: Option<serde_json::Value>,
    #[serde(default = "default_context_window")]
    pub context_window: u32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<PiModelCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_params: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_params_by_thinking_level: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compat: Option<PiCompatConfig>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl Default for PiModel {
    fn default() -> Self {
        Self {
            id: String::new(),
            model_type: None,
            name: None,
            api: None,
            base_url: None,
            reasoning: false,
            thinking_level_map: None,
            input: default_input(),
            input_limits: None,
            context_window: default_context_window(),
            max_tokens: default_max_tokens(),
            cost: None,
            prompt_cache: None,
            sampling_params: None,
            sampling_params_by_thinking_level: None,
            headers: None,
            compat: None,
            extra: HashMap::new(),
        }
    }
}

/// Pi model override (subset of PiModel fields for overriding built-in models)
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiModelOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_level_map: Option<HashMap<String, Option<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_limits: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<PiModelCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_params: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_params_by_thinking_level: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compat: Option<PiCompatConfig>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Pi provider configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiProviderConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header: Option<bool>,
    // Always serialize `models`, even when empty. Older profiles and Pi's own
    // models.json may omit the key for providers that rely on built-in models;
    // deserialization already defaults it to an empty list. Keeping it in the
    // payload guarantees the frontend always receives an array (the TS binding
    // is derived from this struct), so consumers can't trip over `undefined`.
    #[serde(default)]
    pub models: Vec<PiModel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_overrides: Option<HashMap<String, PiModelOverride>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compat: Option<PiCompatConfig>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Pi profile (stored in DroidGear)
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiProfile {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub providers: HashMap<String, PiProviderConfig>,
}

/// Pi config status
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiConfigStatus {
    pub config_exists: bool,
    pub config_path: String,
    pub auth_exists: bool,
    pub auth_path: String,
}

/// Result of validating a provider through Pi's own CLI runtime.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiProviderTestResult {
    pub success: bool,
    pub provider_id: String,
    pub model_id: String,
    pub latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Current Pi configuration (from `~/.pi/agent/models.json`)
///
/// The optional `$schema` root key is modeled so the GUI can show it; every
/// other unknown root key survives the lossless apply merge.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiCurrentConfig {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default)]
    pub providers: HashMap<String, PiProviderConfig>,
}

const PI_TEST_TIMEOUT: Duration = Duration::from_secs(60);
const PI_TEST_OUTPUT_LIMIT: usize = 2000;
const PI_TEST_PROMPT: &str = "Reply only with OK.";

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn pi_test_args(provider_id: &str, model_id: &str) -> Vec<String> {
    let thinking = crate::pi_subscriptions::pi_test_thinking_level(provider_id, model_id);
    vec![
        "--provider".to_string(),
        provider_id.to_string(),
        "--model".to_string(),
        model_id.to_string(),
        "--thinking".to_string(),
        thinking.to_string(),
        "--system-prompt".to_string(),
        PI_TEST_PROMPT.to_string(),
        "--no-session".to_string(),
        "--no-tools".to_string(),
        "--no-extensions".to_string(),
        "--no-skills".to_string(),
        "--no-prompt-templates".to_string(),
        "--no-themes".to_string(),
        "--no-context-files".to_string(),
        "--no-approve".to_string(),
        "--offline".to_string(),
        "--print".to_string(),
        PI_TEST_PROMPT.to_string(),
    ]
}

fn resolve_test_model_id(
    provider_id: &str,
    config: &PiProviderConfig,
    explicit_model_id: Option<&str>,
) -> Result<String, String> {
    if let Some(explicit) = explicit_model_id.map(str::trim).filter(|id| !id.is_empty()) {
        return Ok(explicit.to_string());
    }
    if let Some(found) = config
        .models
        .iter()
        .map(|model| model.id.trim())
        .find(|id| !id.is_empty())
    {
        return Ok(found.to_string());
    }
    if let Some(default_model) = crate::pi_subscriptions::subscription_default_model(provider_id) {
        return Ok(default_model.to_string());
    }
    Err("Pi provider must define at least one model before testing".to_string())
}

fn write_pi_test_files(
    agent_dir: &Path,
    provider_id: &str,
    config: &PiProviderConfig,
) -> Result<(), String> {
    // Built-in subscription providers must not be written as an empty `{}` entry
    // in models.json (upstream applyModelsJson rejects empty provider objects).
    let providers = if crate::pi_subscriptions::is_pi_subscription_provider(provider_id)
        && !crate::pi_subscriptions::has_models_json_overlay_fields(config)
    {
        HashMap::new()
    } else {
        HashMap::from([(provider_id.to_string(), config.clone())])
    };
    let current = PiCurrentConfig {
        schema: None,
        providers,
    };
    let models_json = serde_json::to_vec_pretty(&current)
        .map_err(|e| format!("Failed to serialize temporary Pi config: {e}"))?;
    let settings_json = br#"{
  "retry": {
    "enabled": false,
    "provider": {
      "timeoutMs": 45000,
      "maxRetries": 0,
      "maxRetryDelayMs": 30000
    }
  },
  "httpIdleTimeoutMs": 45000,
  "defaultProjectTrust": "never",
  "enableInstallTelemetry": false
}
"#;

    write_private_file(&agent_dir.join("models.json"), &models_json)?;
    write_private_file(&agent_dir.join("settings.json"), settings_json)
}

fn write_private_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    std::io::Write::write_all(
        &mut options
            .open(path)
            .map_err(|e| format!("Failed to create {}: {e}", path.display()))?,
        contents,
    )
    .map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub(crate) fn resolve_pi_executable() -> Result<PathBuf, String> {
    if let Some(path) = executable_on_path("pi") {
        return Ok(path);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "/bin/zsh".to_string());
        if let Ok(output) = Command::new(shell)
            .args(["-l", "-c", "command -v pi"])
            .output()
        {
            if output.status.success() {
                let candidate = String::from_utf8_lossy(&output.stdout);
                let path = PathBuf::from(candidate.trim());
                if path.is_file() {
                    return Ok(path);
                }
            }
        }
    }

    Err("Pi CLI is not installed or not available in PATH".to_string())
}

fn executable_on_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }

        #[cfg(target_os = "windows")]
        for extension in ["exe", "cmd", "bat"] {
            let candidate = directory.join(format!("{program}.{extension}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn truncate_output(value: &str) -> String {
    value.chars().take(PI_TEST_OUTPUT_LIMIT).collect()
}

fn redact_provider_secrets(
    value: &str,
    config: &PiProviderConfig,
    extra_secrets: &[String],
) -> String {
    let mut redacted = value.to_string();
    let secrets = config
        .api_key
        .iter()
        .chain(config.headers.iter().flat_map(|headers| headers.values()))
        .chain(extra_secrets.iter());

    for secret in secrets {
        let trimmed = secret.trim();
        if trimmed.len() >= 4 && !trimmed.starts_with('$') && !trimmed.starts_with('!') {
            redacted = redacted.replace(trimmed, "[REDACTED]");
        }
    }

    truncate_output(redacted.trim())
}

fn read_child_output(mut child: std::process::Child) -> Result<(bool, String, String), String> {
    let status = child
        .wait()
        .map_err(|e| format!("Failed to wait for Pi CLI: {e}"))?;
    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_string(&mut stdout)
            .map_err(|e| format!("Failed to read Pi CLI output: {e}"))?;
    }
    if let Some(mut pipe) = child.stderr.take() {
        pipe.read_to_string(&mut stderr)
            .map_err(|e| format!("Failed to read Pi CLI error output: {e}"))?;
    }
    Ok((status.success(), stdout, stderr))
}

fn run_pi_provider_test_inner(
    program: &Path,
    home_dir: Option<&Path>,
    provider_id: &str,
    config: &PiProviderConfig,
    explicit_model_id: Option<&str>,
    auto_refresh_auth: bool,
    timeout: Duration,
) -> Result<PiProviderTestResult, String> {
    let provider_id = provider_id.trim();
    if provider_id.is_empty() {
        return Err("Pi provider ID cannot be empty".to_string());
    }
    crate::pi_subscriptions::validate_pi_provider_for_models_json(provider_id, config)?;
    let model_id = resolve_test_model_id(provider_id, config, explicit_model_id)?;
    let temp_dir = tempfile::Builder::new()
        .prefix("droidgear-pi-test-")
        .tempdir()
        .map_err(|e| format!("Failed to create temporary Pi config directory: {e}"))?;
    write_pi_test_files(temp_dir.path(), provider_id, config)?;

    let has_inline_api_key = config
        .api_key
        .as_deref()
        .is_some_and(|key| !key.trim().is_empty());
    let extra_secrets = if !has_inline_api_key
        && crate::pi_subscriptions::is_pi_subscription_provider(provider_id)
    {
        if let Some(home) = home_dir {
            crate::pi_subscriptions::prepare_isolated_auth_for_provider(
                home,
                program,
                provider_id,
                temp_dir.path(),
                auto_refresh_auth,
            )?
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let started_at = Instant::now();
    let mut command = Command::new(program);
    command
        .args(pi_test_args(provider_id, &model_id))
        .current_dir(temp_dir.path())
        .env("PI_CODING_AGENT_DIR", temp_dir.path())
        .env(
            "PI_CODING_AGENT_SESSION_DIR",
            temp_dir.path().join("sessions"),
        )
        .env("PI_SKIP_VERSION_CHECK", "1")
        .env("PI_TELEMETRY", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|e| format!("Failed to start Pi CLI: {e}"))?;

    let (success, stdout, stderr) = loop {
        match child.try_wait() {
            Ok(Some(_)) => break read_child_output(child)?,
            Ok(None) if started_at.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(PiProviderTestResult {
                    success: false,
                    provider_id: provider_id.to_string(),
                    model_id,
                    latency_ms: started_at.elapsed().as_millis() as u64,
                    response_text: None,
                    error: Some(format!(
                        "Pi connection test timed out after {} seconds",
                        timeout.as_secs()
                    )),
                });
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Failed to monitor Pi CLI: {e}"));
            }
        }
    };

    let latency_ms = started_at.elapsed().as_millis() as u64;
    if success {
        let response = redact_provider_secrets(&stdout, config, &extra_secrets);
        Ok(PiProviderTestResult {
            success: true,
            provider_id: provider_id.to_string(),
            model_id,
            latency_ms,
            response_text: (!response.is_empty()).then_some(response),
            error: None,
        })
    } else {
        let raw_error = if stderr.trim().is_empty() {
            stdout.as_str()
        } else {
            stderr.as_str()
        };
        let error = redact_provider_secrets(raw_error, config, &extra_secrets);
        Ok(PiProviderTestResult {
            success: false,
            provider_id: provider_id.to_string(),
            model_id,
            latency_ms,
            response_text: None,
            error: Some(if error.is_empty() {
                "Pi CLI exited without an error message".to_string()
            } else {
                error
            }),
        })
    }
}

#[cfg(test)]
fn run_pi_provider_test(
    program: &Path,
    provider_id: &str,
    config: &PiProviderConfig,
    timeout: Duration,
) -> Result<PiProviderTestResult, String> {
    run_pi_provider_test_inner(program, None, provider_id, config, None, false, timeout)
}

/// Validate one provider by launching Pi against an isolated temporary config.
pub fn test_pi_provider_connection_for_home(
    home_dir: &Path,
    provider_id: &str,
    config: PiProviderConfig,
) -> Result<PiProviderTestResult, String> {
    let program = resolve_pi_executable()?;
    run_pi_provider_test_inner(
        &program,
        Some(home_dir),
        provider_id,
        &config,
        None,
        true,
        PI_TEST_TIMEOUT,
    )
}

/// Validate one provider by launching Pi against an isolated temporary config.
pub fn test_pi_provider_connection(
    provider_id: &str,
    config: PiProviderConfig,
) -> Result<PiProviderTestResult, String> {
    let home = system_home_dir()?;
    test_pi_provider_connection_for_home(&home, provider_id, config)
}

/// Validate one built-in subscription provider (combining any live overlay from
/// `models.json` with its isolated credential from `auth.json`).
pub fn test_pi_subscription_connection_for_home(
    home_dir: &Path,
    provider_id: &str,
    model_id: Option<&str>,
) -> Result<PiProviderTestResult, String> {
    if !crate::pi_subscriptions::is_pi_subscription_provider(provider_id) {
        return Err(format!(
            "Unknown Pi subscription provider \"{provider_id}\""
        ));
    }
    let program = resolve_pi_executable()?;
    let live_overlay = read_pi_current_config_for_home(home_dir)
        .ok()
        .and_then(|cfg| cfg.providers.get(provider_id).cloned())
        .unwrap_or_default();
    run_pi_provider_test_inner(
        &program,
        Some(home_dir),
        provider_id,
        &live_overlay,
        model_id,
        true,
        PI_TEST_TIMEOUT,
    )
}

/// Validate one built-in subscription provider using the system home directory.
pub fn test_pi_subscription_connection(
    provider_id: &str,
    model_id: Option<String>,
) -> Result<PiProviderTestResult, String> {
    let home = system_home_dir()?;
    test_pi_subscription_connection_for_home(&home, provider_id, model_id.as_deref())
}

// ============================================================================
// Default value functions
// ============================================================================

fn default_input() -> Vec<String> {
    vec!["text".to_string()]
}

fn default_context_window() -> u32 {
    128000
}

fn default_max_tokens() -> u32 {
    16384
}

// ============================================================================
// DroidGear Model Registry
// ============================================================================

const MODEL_REGISTRY_JSON: &str = include_str!("../../../../src/lib/model-registry-data.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistryModel {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) aliases: Vec<String>,
    pub(crate) reasoning: bool,
    pub(crate) input: Vec<String>,
    #[serde(default)]
    pub(crate) thinking_level_map: Option<HashMap<String, Option<String>>>,
    pub(crate) context_window: u32,
    pub(crate) max_output_tokens: Option<u32>,
    reasoning_config: Option<RegistryReasoningConfig>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegistryReasoningConfig {
    #[serde(default)]
    profiles: HashMap<String, String>,
}

impl RegistryModel {
    /// Whether the model's Anthropic encoding profile requires the adaptive
    /// thinking request format (thinking.type: adaptive + output_config.effort).
    fn requires_adaptive_thinking(&self) -> bool {
        self.reasoning_config
            .as_ref()
            .and_then(|config| config.profiles.get("anthropic"))
            .is_some_and(|profile| profile == "anthropic-adaptive")
    }
}

fn registry_models() -> &'static [RegistryModel] {
    static MODELS: std::sync::OnceLock<Vec<RegistryModel>> = std::sync::OnceLock::new();
    MODELS.get_or_init(|| serde_json::from_str(MODEL_REGISTRY_JSON).unwrap_or_default())
}

/// Look up a model in the vendored registry (exact id/alias, then allowlisted
/// deployment suffix / date snapshot peeling). Shared with the channel-import
/// flows of other modules.
pub(crate) fn find_registry_model(id: &str) -> Option<&'static RegistryModel> {
    crate::model_registry::find_registry_entry(registry_models(), id, |entry, candidate| {
        entry.id == candidate || entry.aliases.iter().any(|alias| alias == candidate)
    })
}

pub fn enrich_pi_model_from_registry(model: &mut PiModel) -> bool {
    let Some(metadata) = find_registry_model(&model.id) else {
        return false;
    };

    model.name = Some(metadata.name.clone());
    model.reasoning = metadata.reasoning;
    model.input = metadata.input.clone();
    model.thinking_level_map = metadata.thinking_level_map.clone();
    model.context_window = metadata.context_window;
    if let Some(max_tokens) = metadata.max_output_tokens {
        model.max_tokens = max_tokens;
    }
    if metadata.requires_adaptive_thinking() {
        let compat = model.compat.get_or_insert_with(PiCompatConfig::default);
        if compat.force_adaptive_thinking.is_none() {
            compat.force_adaptive_thinking = Some(true);
        }
    }
    true
}

// ============================================================================
// Path Helpers
// ============================================================================

fn droidgear_pi_dir_for_home(home_dir: &Path) -> PathBuf {
    home_dir.join(".droidgear").join("pi")
}

/// `~/.droidgear/pi/profiles/`
pub fn profiles_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    let dir = droidgear_pi_dir_for_home(home_dir).join("profiles");
    if !dir.exists() {
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create pi profiles directory: {e}"))?;
    }
    Ok(dir)
}

/// `~/.droidgear/pi/active-profile.txt`
pub fn active_profile_path_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    let dir = droidgear_pi_dir_for_home(home_dir);
    if !dir.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create pi directory: {e}"))?;
    }
    Ok(dir.join("active-profile.txt"))
}

/// `~/.pi/agent/` (Pi home directory)
pub fn pi_config_dir_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    let config_paths = paths::load_config_paths_for_home(home_dir);
    let dir = paths::get_pi_home_for_home(home_dir, &config_paths)?;
    if !dir.exists() {
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create pi config directory: {e}"))?;
    }
    Ok(dir)
}

/// `~/.pi/agent/models.json`
pub fn pi_config_path_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(pi_config_dir_for_home(home_dir)?.join("models.json"))
}

fn validate_profile_id(id: &str) -> Result<(), String> {
    let ok = id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok && !id.is_empty() {
        Ok(())
    } else {
        Err("Invalid profile id".to_string())
    }
}

pub fn profile_path_for_home(home_dir: &Path, id: &str) -> Result<PathBuf, String> {
    validate_profile_id(id)?;
    Ok(profiles_dir_for_home(home_dir)?.join(format!("{id}.json")))
}

// ============================================================================
// System wrappers (use system home dir)
// ============================================================================

fn system_home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string())
}

pub fn profiles_dir() -> Result<PathBuf, String> {
    profiles_dir_for_home(&system_home_dir()?)
}

pub fn active_profile_path() -> Result<PathBuf, String> {
    active_profile_path_for_home(&system_home_dir()?)
}

pub fn profile_path(id: &str) -> Result<PathBuf, String> {
    profile_path_for_home(&system_home_dir()?, id)
}

// ============================================================================
// CRUD Helpers
// ============================================================================

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn read_profile_file(path: &Path) -> Result<PiProfile, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("Failed to read profile: {e}"))?;
    serde_json::from_str::<PiProfile>(&s).map_err(|e| format!("Invalid profile JSON: {e}"))
}

fn write_profile_file(home_dir: &Path, profile: &PiProfile) -> Result<(), String> {
    let path = profile_path_for_home(home_dir, &profile.id)?;
    let s = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Failed to serialize profile JSON: {e}"))?;
    storage::atomic_write_private(&path, s.as_bytes())
}

fn load_profile_by_id(home_dir: &Path, id: &str) -> Result<PiProfile, String> {
    let path = profile_path_for_home(home_dir, id)?;
    read_profile_file(&path)
}

// ============================================================================
// CRUD (Profiles)
// ============================================================================

pub fn list_pi_profiles_for_home(home_dir: &Path) -> Result<Vec<PiProfile>, String> {
    let dir = profiles_dir_for_home(home_dir)?;
    if !dir.exists() {
        return Ok(vec![]);
    }

    let mut profiles = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("Failed to read profiles dir: {e}"))? {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        if let Ok(profile) = read_profile_file(&path) {
            profiles.push(profile);
        }
    }

    profiles.sort_by_key(|a| a.name.to_lowercase());
    Ok(profiles)
}

pub fn get_pi_profile_for_home(home_dir: &Path, id: &str) -> Result<PiProfile, String> {
    load_profile_by_id(home_dir, id)
}

pub fn save_pi_profile_for_home(home_dir: &Path, mut profile: PiProfile) -> Result<(), String> {
    for (provider_id, config) in &profile.providers {
        crate::pi_subscriptions::validate_pi_provider_for_models_json(provider_id, config)?;
    }

    if profile.id.trim().is_empty() {
        profile.id = Uuid::new_v4().to_string();
        profile.created_at = now_rfc3339();
    } else if profile_path_for_home(home_dir, &profile.id)?.exists() {
        if let Ok(old) = load_profile_by_id(home_dir, &profile.id) {
            profile.created_at = old.created_at;
        }
    } else if profile.created_at.trim().is_empty() {
        profile.created_at = now_rfc3339();
    }

    profile.updated_at = now_rfc3339();
    write_profile_file(home_dir, &profile)
}

pub fn delete_pi_profile_for_home(home_dir: &Path, id: &str) -> Result<(), String> {
    let path = profile_path_for_home(home_dir, id)?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to delete profile: {e}"))?;
    }

    if let Ok(active) = get_active_pi_profile_id_for_home(home_dir) {
        if active.as_deref() == Some(id) {
            let active_path = active_profile_path_for_home(home_dir)?;
            let _ = std::fs::remove_file(active_path);
        }
    }
    Ok(())
}

pub fn duplicate_pi_profile_for_home(
    home_dir: &Path,
    id: &str,
    new_name: &str,
) -> Result<PiProfile, String> {
    let mut profile = load_profile_by_id(home_dir, id)?;
    profile.id = Uuid::new_v4().to_string();
    profile.name = new_name.to_string();
    profile.created_at = now_rfc3339();
    profile.updated_at = profile.created_at.clone();
    write_profile_file(home_dir, &profile)?;
    Ok(profile)
}

pub fn create_default_pi_profile_for_home(home_dir: &Path) -> Result<PiProfile, String> {
    let profiles = list_pi_profiles_for_home(home_dir)?;
    if !profiles.is_empty() {
        return Err("Profiles already exist".to_string());
    }

    let id = Uuid::new_v4().to_string();
    let now = now_rfc3339();

    let profile = PiProfile {
        id,
        name: "Default".to_string(),
        description: None,
        created_at: now.clone(),
        updated_at: now,
        providers: HashMap::new(),
    };

    write_profile_file(home_dir, &profile)?;
    Ok(profile)
}

// ============================================================================
// Active profile
// ============================================================================

pub fn get_active_pi_profile_id_for_home(home_dir: &Path) -> Result<Option<String>, String> {
    let path = active_profile_path_for_home(home_dir)?;
    if !path.exists() {
        return Ok(None);
    }
    let s = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read active profile id: {e}"))?;
    let id = s.trim().to_string();
    if id.is_empty() {
        Ok(None)
    } else {
        Ok(Some(id))
    }
}

pub fn set_active_pi_profile_id_for_home(home_dir: &Path, id: &str) -> Result<(), String> {
    let path = active_profile_path_for_home(home_dir)?;
    storage::atomic_write(&path, id.as_bytes())
}

// ============================================================================
// Apply + Config Status + Read Current Config
// ============================================================================

/// Apply a profile to `~/.pi/agent/models.json`.
///
/// Merges over the live document instead of rebuilding it so upstream fields
/// this build does not model (and an optional `$schema` root key) survive.
/// Providers absent from the profile are removed, which is why the result
/// carries the reconcile pass that repaired the startup selection in
/// `settings.json` (see [`crate::pi_startup`]).
pub fn apply_pi_profile_for_home(
    home_dir: &Path,
    id: &str,
) -> Result<crate::pi_startup::PiApplyResult, String> {
    let profile = load_profile_by_id(home_dir, id)?;
    let config_path = pi_config_path_for_home(home_dir)?;

    let live = crate::pi_merge::read_live_config_for_merge(&config_path)?;
    let before = crate::pi_merge::providers_from_document(&live)?;
    let merged = crate::pi_merge::merge_pi_config(&live, &profile.providers, false)?;
    storage::atomic_write_private(&config_path, merged.as_bytes())?;
    set_active_pi_profile_id_for_home(home_dir, id)?;

    // Reconcile against what was written, not the profile: the merge unions the
    // models a surviving provider already had, so a dropped model may well
    // still be there.
    let after = crate::pi_merge::providers_from_document(&merged)?;
    let mut result =
        crate::pi_startup::reconcile_startup_model_for_home(home_dir, &before, &after)?;
    result.id = profile.id;
    result.applied_providers = crate::pi_startup::sorted_provider_ids(&after);
    Ok(result)
}

/// Get the status of `~/.pi/agent/models.json` and `~/.pi/agent/auth.json`.
pub fn get_pi_config_status_for_home(home_dir: &Path) -> Result<PiConfigStatus, String> {
    let config_path = pi_config_path_for_home(home_dir)?;
    let auth_path = crate::pi_subscriptions::pi_auth_path_for_home(home_dir)?;
    Ok(PiConfigStatus {
        config_exists: config_path.exists(),
        config_path: config_path.to_string_lossy().to_string(),
        auth_exists: auth_path.exists(),
        auth_path: auth_path.to_string_lossy().to_string(),
    })
}

/// Read the current Pi config from `~/.pi/agent/models.json`.
///
/// Returns the parsed config. If the file does not exist, returns an empty
/// config (no providers). If the file contains malformed JSON, returns an error.
pub fn read_pi_current_config_for_home(home_dir: &Path) -> Result<PiCurrentConfig, String> {
    let config_path = pi_config_path_for_home(home_dir)?;
    if !config_path.exists() {
        return Ok(PiCurrentConfig {
            schema: None,
            providers: HashMap::new(),
        });
    }
    let s = std::fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read Pi config file: {e}"))?;
    let config: PiCurrentConfig =
        serde_json::from_str(&s).map_err(|e| format!("Invalid Pi config JSON: {e}"))?;
    Ok(config)
}

// ============================================================================
// System wrappers (CRUD)
// ============================================================================

pub fn list_pi_profiles() -> Result<Vec<PiProfile>, String> {
    list_pi_profiles_for_home(&system_home_dir()?)
}

pub fn get_pi_profile(id: &str) -> Result<PiProfile, String> {
    get_pi_profile_for_home(&system_home_dir()?, id)
}

pub fn save_pi_profile(profile: PiProfile) -> Result<(), String> {
    save_pi_profile_for_home(&system_home_dir()?, profile)
}

pub fn delete_pi_profile(id: &str) -> Result<(), String> {
    delete_pi_profile_for_home(&system_home_dir()?, id)
}

pub fn duplicate_pi_profile(id: &str, new_name: &str) -> Result<PiProfile, String> {
    duplicate_pi_profile_for_home(&system_home_dir()?, id, new_name)
}

pub fn create_default_pi_profile() -> Result<PiProfile, String> {
    create_default_pi_profile_for_home(&system_home_dir()?)
}

pub fn get_active_pi_profile_id() -> Result<Option<String>, String> {
    get_active_pi_profile_id_for_home(&system_home_dir()?)
}

pub fn set_active_pi_profile_id(id: &str) -> Result<(), String> {
    set_active_pi_profile_id_for_home(&system_home_dir()?, id)
}

pub fn apply_pi_profile(id: &str) -> Result<crate::pi_startup::PiApplyResult, String> {
    apply_pi_profile_for_home(&system_home_dir()?, id)
}

/// Read the startup model selection from `~/.pi/agent/settings.json`.
pub fn read_pi_settings() -> Result<crate::pi_settings::PiSettingsStatus, String> {
    read_pi_settings_for_home(&system_home_dir()?)
}

/// Read the startup model selection from a given home directory.
pub fn read_pi_settings_for_home(
    home_dir: &Path,
) -> Result<crate::pi_settings::PiSettingsStatus, String> {
    crate::pi_settings::read_pi_settings_for_home(home_dir)
}

/// Write the startup model selection, keeping every other settings key.
pub fn save_pi_settings(settings: crate::pi_settings::PiSettings) -> Result<(), String> {
    save_pi_settings_for_home(&system_home_dir()?, &settings)
}

/// Write the startup model selection for a given home directory.
pub fn save_pi_settings_for_home(
    home_dir: &Path,
    settings: &crate::pi_settings::PiSettings,
) -> Result<(), String> {
    crate::pi_settings::save_pi_settings_for_home(home_dir, settings)
}

/// Clear the startup model selection so pi picks the model itself again.
pub fn clear_pi_settings() -> Result<(), String> {
    clear_pi_settings_for_home(&system_home_dir()?)
}

/// Clear the startup model selection for a given home directory.
pub fn clear_pi_settings_for_home(home_dir: &Path) -> Result<(), String> {
    crate::pi_settings::clear_pi_settings_for_home(home_dir)
}

/// List what the startup model fields can point at (models.json + catalog).
pub fn list_pi_startup_options() -> Result<crate::pi_startup::StartupOptions, String> {
    list_pi_startup_options_for_home(&system_home_dir()?)
}

/// List what the startup model fields can point at for a given home directory.
pub fn list_pi_startup_options_for_home(
    home_dir: &Path,
) -> Result<crate::pi_startup::StartupOptions, String> {
    crate::pi_startup::list_startup_options_for_home(home_dir)
}

pub fn get_pi_config_status() -> Result<PiConfigStatus, String> {
    get_pi_config_status_for_home(&system_home_dir()?)
}

pub fn read_pi_current_config() -> Result<PiCurrentConfig, String> {
    read_pi_current_config_for_home(&system_home_dir()?)
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn home(temp: &TempDir) -> &Path {
        temp.path()
    }

    fn make_profile(id: &str, name: &str) -> PiProfile {
        PiProfile {
            id: id.to_string(),
            name: name.to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers: HashMap::new(),
        }
    }

    fn make_profile_with_provider(id: &str, name: &str, provider_key: &str) -> PiProfile {
        let mut providers = HashMap::new();
        providers.insert(
            provider_key.to_string(),
            PiProviderConfig {
                base_url: Some("http://localhost:11434/v1".to_string()),
                api: Some("openai-completions".to_string()),
                api_key: Some("ollama".to_string()),
                headers: None,
                auth_header: Some(false),
                models: vec![PiModel {
                    id: "llama3.1:8b".to_string(),
                    name: Some("Llama 3.1 8B".to_string()),
                    api: Some("openai-completions".to_string()),
                    reasoning: false,
                    input: vec!["text".to_string()],
                    context_window: 128000,
                    max_tokens: 16384,
                    cost: None,
                    compat: None,
                    ..Default::default()
                }],
                model_overrides: None,
                compat: None,
                ..Default::default()
            },
        );
        PiProfile {
            id: id.to_string(),
            name: name.to_string(),
            description: Some("A test profile".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers,
        }
    }

    fn test_provider_config() -> PiProviderConfig {
        PiProviderConfig {
            base_url: Some("https://example.com/v1".to_string()),
            api: Some("openai-completions".to_string()),
            api_key: Some("secret-test-key".to_string()),
            models: vec![PiModel {
                id: "test-model".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[cfg(unix)]
    fn write_executable_script(temp: &TempDir, contents: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let path = temp.path().join("fake-pi");
        std::fs::write(&path, contents).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    #[test]
    fn test_pi_test_args_isolate_the_one_shot_run() {
        let args = pi_test_args("test-provider", "test-model");

        assert!(args
            .windows(2)
            .any(|pair| pair == ["--provider", "test-provider"]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--model", "test-model"]));
        assert!(args.windows(2).any(|pair| pair == ["--thinking", "off"]));
        for flag in [
            "--no-session",
            "--no-tools",
            "--no-extensions",
            "--no-skills",
            "--no-context-files",
            "--no-approve",
            "--offline",
            "--print",
        ] {
            assert!(args.iter().any(|arg| arg == flag), "missing {flag}");
        }
    }

    #[test]
    fn test_write_pi_test_files_uses_only_requested_provider() {
        let temp = TempDir::new().unwrap();
        write_pi_test_files(temp.path(), "test-provider", &test_provider_config()).unwrap();

        let models = std::fs::read_to_string(temp.path().join("models.json")).unwrap();
        let parsed: PiCurrentConfig = serde_json::from_str(&models).unwrap();
        assert_eq!(parsed.providers.len(), 1);
        assert_eq!(parsed.providers["test-provider"].models[0].id, "test-model");

        let settings = std::fs::read_to_string(temp.path().join("settings.json")).unwrap();
        assert!(settings.contains(r#""enabled": false"#));
        assert!(settings.contains(r#""timeoutMs": 45000"#));
    }

    #[cfg(unix)]
    #[test]
    fn test_run_pi_provider_test_uses_temporary_agent_directory() {
        let temp = TempDir::new().unwrap();
        let script = write_executable_script(
            &temp,
            r#"#!/bin/sh
test -f "$PI_CODING_AGENT_DIR/models.json" || exit 2
test -f "$PI_CODING_AGENT_DIR/settings.json" || exit 3
printf 'OK\n'
"#,
        );

        let result = run_pi_provider_test(
            &script,
            "test-provider",
            &test_provider_config(),
            // Generous timeout: this test asserts success, and the timeout is
            // only a safety net. A tight limit makes the test flaky when the
            // machine is busy (e.g. running the full test suite in parallel).
            Duration::from_secs(10),
        )
        .unwrap();

        assert!(result.success);
        assert_eq!(result.provider_id, "test-provider");
        assert_eq!(result.model_id, "test-model");
        assert_eq!(result.response_text.as_deref(), Some("OK"));
        assert!(result.error.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn test_run_pi_provider_test_redacts_key_from_failures() {
        let temp = TempDir::new().unwrap();
        let script = write_executable_script(
            &temp,
            "#!/bin/sh\nprintf 'Rejected secret-test-key\\n' >&2\nexit 1\n",
        );

        let result = run_pi_provider_test(
            &script,
            "test-provider",
            &test_provider_config(),
            Duration::from_secs(2),
        )
        .unwrap();

        assert!(!result.success);
        assert_eq!(result.error.as_deref(), Some("Rejected [REDACTED]"));
    }

    #[cfg(unix)]
    #[test]
    fn test_run_pi_provider_test_times_out() {
        let temp = TempDir::new().unwrap();
        let script = write_executable_script(&temp, "#!/bin/sh\nwhile :; do :; done\n");

        let result = run_pi_provider_test(
            &script,
            "test-provider",
            &test_provider_config(),
            Duration::from_millis(20),
        )
        .unwrap();

        assert!(!result.success);
        assert!(result.error.unwrap().contains("timed out"));
    }

    #[test]
    fn test_type_serialization() {
        let model = PiModel {
            id: "llama3.1:8b".to_string(),
            name: Some("Llama 3.1 8B".to_string()),
            api: Some("openai-completions".to_string()),
            reasoning: false,
            input: vec!["text".to_string()],
            context_window: 128000,
            max_tokens: 16384,
            cost: Some(PiModelCost {
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                ..Default::default()
            }),
            compat: None,
            ..Default::default()
        };

        let json = serde_json::to_string_pretty(&model).unwrap();
        assert!(json.contains("\"id\": \"llama3.1:8b\""));
        assert!(json.contains("\"contextWindow\": 128000"));
        assert!(json.contains("\"maxTokens\": 16384"));
    }

    #[test]
    fn test_registry_enriches_known_model_metadata() {
        let mut model = PiModel {
            id: "gpt-5.2".to_string(),
            api: Some("openai-completions".to_string()),
            ..Default::default()
        };

        assert!(enrich_pi_model_from_registry(&mut model));
        assert_eq!(model.name.as_deref(), Some("GPT-5.2"));
        assert!(model.reasoning);
        assert_eq!(model.input, ["text", "image"]);
        assert_eq!(
            model.thinking_level_map,
            Some(HashMap::from([
                ("minimal".to_string(), None),
                ("xhigh".to_string(), Some("xhigh".to_string())),
            ]))
        );
        assert_eq!(model.context_window, 400000);
        assert_eq!(model.max_tokens, 128000);
        assert_eq!(model.api.as_deref(), Some("openai-completions"));
        // Non-Anthropic models must not gain the adaptive-thinking compat flag.
        assert!(model.compat.is_none());
    }

    #[test]
    fn test_registry_resolves_allowlisted_deployment_suffixes() {
        let mut model = PiModel {
            id: "deepseek-v4-1-flash-economy-261214".to_string(),
            ..Default::default()
        };

        assert!(enrich_pi_model_from_registry(&mut model));
        assert_eq!(model.name.as_deref(), Some("DeepSeek V4.1 Flash"));
        assert_eq!(model.context_window, 1_000_000);
        assert_eq!(model.max_tokens, 393_216);
        assert!(find_registry_model("deepseek-v4-flash-turbo").is_none());
    }

    #[test]
    fn test_registry_enables_adaptive_thinking_for_adaptive_claude_models() {
        let mut model = PiModel {
            id: "claude-opus-5-5".to_string(),
            ..Default::default()
        };

        assert!(enrich_pi_model_from_registry(&mut model));
        assert_eq!(
            model
                .compat
                .and_then(|compat| compat.force_adaptive_thinking),
            Some(true)
        );
    }

    #[test]
    fn test_registry_enrich_preserves_explicit_compat_opt_out() {
        let mut model = PiModel {
            id: "claude-opus-5-5".to_string(),
            compat: Some(PiCompatConfig {
                force_adaptive_thinking: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        };

        assert!(enrich_pi_model_from_registry(&mut model));
        assert_eq!(
            model
                .compat
                .and_then(|compat| compat.force_adaptive_thinking),
            Some(false)
        );
    }

    #[test]
    fn test_current_schema_and_unknown_fields_roundtrip() {
        let source = serde_json::json!({
            "providers": {
                "proxy": {
                    "baseUrl": "https://proxy.example.com/v1",
                    "api": "openai-completions",
                    "oauth": "radius",
                    "futureProviderField": { "enabled": true },
                    "models": [{
                        "id": "gpt-5.2",
                        "thinkingLevelMap": { "off": "none", "max": null },
                        "headers": { "x-model-route": "fast" },
                        "cost": {
                            "input": 1,
                            "output": 2,
                            "cacheRead": 0.1,
                            "cacheWrite": 0,
                            "tiers": [{
                                "inputTokensAbove": 272000,
                                "input": 2,
                                "output": 3,
                                "cacheRead": 0.2,
                                "cacheWrite": 0
                            }]
                        },
                        "compat": { "supportsToolSearch": true },
                        "futureModelField": "preserved"
                    }]
                }
            }
        });

        let config: PiCurrentConfig = serde_json::from_value(source).unwrap();
        let output = serde_json::to_value(config).unwrap();
        assert_eq!(
            output.pointer("/providers/proxy/futureProviderField/enabled"),
            Some(&serde_json::Value::Bool(true))
        );
        assert_eq!(
            output.pointer("/providers/proxy/models/0/futureModelField"),
            Some(&serde_json::Value::String("preserved".to_string()))
        );
        assert_eq!(
            output.pointer("/providers/proxy/models/0/compat/supportsToolSearch"),
            Some(&serde_json::Value::Bool(true))
        );
        assert_eq!(
            output.pointer("/providers/proxy/models/0/cost/tiers/0/inputTokensAbove"),
            Some(&serde_json::Value::Number(272000.into()))
        );
    }

    #[test]
    fn test_provider_serialization() {
        let provider = PiProviderConfig {
            base_url: Some("http://localhost:11434/v1".to_string()),
            api: Some("openai-completions".to_string()),
            api_key: Some("ollama".to_string()),
            headers: None,
            auth_header: Some(false),
            models: vec![],
            model_overrides: None,
            compat: None,
            ..Default::default()
        };

        let json = serde_json::to_string_pretty(&provider).unwrap();
        assert!(json.contains("\"baseUrl\": \"http://localhost:11434/v1\""));
        assert!(json.contains("\"apiKey\": \"ollama\""));
        assert!(json.contains("\"authHeader\": false"));
        // The frontend binding declares `models` as an array, so it must never
        // be omitted even when the provider has no custom models.
        assert!(json.contains("\"models\": []"));
    }

    #[test]
    fn test_provider_without_models_deserializes_to_empty_list() {
        let provider: PiProviderConfig = serde_json::from_value(serde_json::json!({
            "baseUrl": "https://api.example.com",
            "api": "openai-responses",
            "apiKey": "sk-test"
        }))
        .unwrap();

        assert!(provider.models.is_empty());
        // Re-serializing normalizes the legacy payload for the frontend.
        let json = serde_json::to_value(&provider).unwrap();
        assert_eq!(json["models"], serde_json::json!([]));
    }

    #[test]
    fn test_profile_serialization() {
        let profile = PiProfile {
            id: "test-id".to_string(),
            name: "Test Profile".to_string(),
            description: Some("A test profile".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers: HashMap::new(),
        };

        let json = serde_json::to_string_pretty(&profile).unwrap();
        assert!(json.contains("\"id\": \"test-id\""));
        assert!(json.contains("\"createdAt\":"));
        assert!(json.contains("\"updatedAt\":"));
    }

    #[test]
    fn test_deserialize_full_config() {
        let json = r#"{
            "providers": {
                "ollama": {
                    "baseUrl": "http://localhost:11434/v1",
                    "api": "openai-completions",
                    "apiKey": "ollama",
                    "headers": {},
                    "authHeader": false,
                    "models": [
                        {
                            "id": "llama3.1:8b",
                            "name": "Llama 3.1 8B",
                            "api": "openai-completions",
                            "reasoning": false,
                            "input": ["text"],
                            "contextWindow": 128000,
                            "maxTokens": 16384,
                            "cost": { "input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0 },
                            "compat": {}
                        }
                    ],
                    "modelOverrides": {},
                    "compat": {}
                }
            }
        }"#;

        let config: PiCurrentConfig = serde_json::from_str(json).unwrap();
        assert!(config.providers.contains_key("ollama"));
        let provider = &config.providers["ollama"];
        assert_eq!(provider.models.len(), 1);
        assert_eq!(provider.models[0].id, "llama3.1:8b");
        assert_eq!(provider.models[0].context_window, 128000);
    }

    #[test]
    fn test_path_helpers() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();

        let profiles = profiles_dir_for_home(home).unwrap();
        assert!(profiles.ends_with(".droidgear/pi/profiles"));

        let active = active_profile_path_for_home(home).unwrap();
        assert!(active.ends_with(".droidgear/pi/active-profile.txt"));
    }

    #[test]
    fn test_compat_config_fields() {
        let compat = PiCompatConfig {
            supports_developer_role: Some(true),
            thinking_format: Some("openai".to_string()),
            ..Default::default()
        };

        let json = serde_json::to_string_pretty(&compat).unwrap();
        assert!(json.contains("\"supportsDeveloperRole\": true"));
        assert!(json.contains("\"thinkingFormat\": \"openai\""));

        let adaptive = PiCompatConfig {
            force_adaptive_thinking: Some(true),
            ..Default::default()
        };
        let json = serde_json::to_string(&adaptive).unwrap();
        assert!(json.contains("\"forceAdaptiveThinking\":true"));
    }

    #[test]
    fn test_model_defaults() {
        let json = r#"{"id": "test-model"}"#;
        let model: PiModel = serde_json::from_str(json).unwrap();
        assert_eq!(model.id, "test-model");
        assert!(!model.reasoning);
        assert_eq!(model.input, vec!["text".to_string()]);
        assert_eq!(model.context_window, 128000);
        assert_eq!(model.max_tokens, 16384);
    }

    #[test]
    fn test_model_override() {
        let json = r#"{
            "name": "Custom Name",
            "reasoning": true,
            "contextWindow": 64000
        }"#;
        let override_config: PiModelOverride = serde_json::from_str(json).unwrap();
        assert_eq!(override_config.name.as_deref(), Some("Custom Name"));
        assert_eq!(override_config.reasoning, Some(true));
        assert_eq!(override_config.context_window, Some(64000));
    }

    #[test]
    fn test_model_cost_defaults() {
        let json = r#"{}"#;
        let cost: PiModelCost = serde_json::from_str(json).unwrap();
        assert_eq!(cost.input, 0.0);
        assert_eq!(cost.output, 0.0);
        assert_eq!(cost.cache_read, 0.0);
        assert_eq!(cost.cache_write, 0.0);
    }

    #[test]
    fn test_validate_profile_id() {
        assert!(validate_profile_id("valid-id").is_ok());
        assert!(validate_profile_id("valid_id").is_ok());
        assert!(validate_profile_id("abc123").is_ok());
        assert!(validate_profile_id("").is_err());
        assert!(validate_profile_id("has spaces").is_err());
        assert!(validate_profile_id("has/slash").is_err());
    }

    // =========================================================================
    // CRUD Tests
    // =========================================================================

    #[test]
    fn test_create_default_profile() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = create_default_pi_profile_for_home(home).unwrap();
        assert!(!profile.id.is_empty());
        assert_eq!(profile.name, "Default");
        assert!(profile.providers.is_empty());

        // Should fail when profiles already exist
        let err = create_default_pi_profile_for_home(home).unwrap_err();
        assert_eq!(err, "Profiles already exist");
    }

    #[test]
    fn test_save_and_get_profile() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile("p1", "Profile 1");
        save_pi_profile_for_home(home, profile).unwrap();

        let loaded = get_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(loaded.id, "p1");
        assert_eq!(loaded.name, "Profile 1");
    }

    #[test]
    fn test_save_profile_generates_id_when_empty() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = PiProfile {
            id: "".to_string(),
            name: "New Profile".to_string(),
            description: None,
            created_at: "".to_string(),
            updated_at: "".to_string(),
            providers: HashMap::new(),
        };

        save_pi_profile_for_home(home, profile).unwrap();

        let profiles = list_pi_profiles_for_home(home).unwrap();
        assert_eq!(profiles.len(), 1);
        assert!(!profiles[0].id.is_empty());
        assert!(!profiles[0].created_at.is_empty());
        assert!(!profiles[0].updated_at.is_empty());
        assert_eq!(profiles[0].name, "New Profile");
    }

    #[test]
    fn test_save_profile_updates_timestamp() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile("p1", "Profile 1");
        save_pi_profile_for_home(home, profile).unwrap();

        let loaded = get_pi_profile_for_home(home, "p1").unwrap();
        // updated_at gets overwritten by now_rfc3339() on save
        assert_ne!(loaded.updated_at, "2026-01-01T00:00:00Z");
        let first_updated_at = loaded.updated_at.clone();

        // Update profile
        let mut updated = loaded.clone();
        updated.name = "Updated Name".to_string();
        save_pi_profile_for_home(home, updated).unwrap();

        let reloaded = get_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(reloaded.name, "Updated Name");
        assert_ne!(reloaded.updated_at, first_updated_at);
        assert_eq!(reloaded.created_at, "2026-01-01T00:00:00Z");
    }

    #[test]
    fn test_list_profiles_sorted_by_name() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        save_pi_profile_for_home(home, make_profile("p1", "Zebra")).unwrap();
        save_pi_profile_for_home(home, make_profile("p2", "Alpha")).unwrap();
        save_pi_profile_for_home(home, make_profile("p3", "Middle")).unwrap();

        let profiles = list_pi_profiles_for_home(home).unwrap();
        assert_eq!(profiles.len(), 3);
        assert_eq!(profiles[0].name, "Alpha");
        assert_eq!(profiles[1].name, "Middle");
        assert_eq!(profiles[2].name, "Zebra");
    }

    #[test]
    fn test_list_profiles_empty() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profiles = list_pi_profiles_for_home(home).unwrap();
        assert!(profiles.is_empty());
    }

    #[test]
    fn test_delete_profile() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        save_pi_profile_for_home(home, make_profile("p1", "Profile 1")).unwrap();
        assert_eq!(list_pi_profiles_for_home(home).unwrap().len(), 1);

        delete_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(list_pi_profiles_for_home(home).unwrap().len(), 0);
    }

    #[test]
    fn test_delete_profile_clears_active() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        save_pi_profile_for_home(home, make_profile("p1", "Profile 1")).unwrap();
        set_active_pi_profile_id_for_home(home, "p1").unwrap();

        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p1"));

        delete_pi_profile_for_home(home, "p1").unwrap();

        let active_after = get_active_pi_profile_id_for_home(home).unwrap();
        assert!(active_after.is_none());
    }

    #[test]
    fn test_duplicate_profile() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile_with_provider("p1", "Original", "ollama");
        save_pi_profile_for_home(home, profile).unwrap();

        let dup = duplicate_pi_profile_for_home(home, "p1", "Copy").unwrap();
        assert_ne!(dup.id, "p1");
        assert_eq!(dup.name, "Copy");
        assert!(dup.providers.contains_key("ollama"));

        // Both should exist
        let profiles = list_pi_profiles_for_home(home).unwrap();
        assert_eq!(profiles.len(), 2);

        // Editing duplicate should not affect original
        let mut dup_updated = dup.clone();
        dup_updated.name = "Modified Copy".to_string();
        save_pi_profile_for_home(home, dup_updated).unwrap();

        let original = get_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(original.name, "Original");
    }

    #[test]
    fn test_active_profile_get_set() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Initially no active profile
        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert!(active.is_none());

        // Set active
        set_active_pi_profile_id_for_home(home, "p1").unwrap();
        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p1"));

        // Change active
        set_active_pi_profile_id_for_home(home, "p2").unwrap();
        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p2"));
    }

    #[test]
    fn test_crud_roundtrip_with_providers() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Create profile with providers
        let profile = make_profile_with_provider("p1", "Test", "ollama");
        save_pi_profile_for_home(home, profile).unwrap();

        // Read and verify providers
        let loaded = get_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(loaded.providers.len(), 1);
        let provider = &loaded.providers["ollama"];
        assert_eq!(
            provider.base_url.as_deref(),
            Some("http://localhost:11434/v1")
        );
        assert_eq!(provider.models.len(), 1);
        assert_eq!(provider.models[0].id, "llama3.1:8b");

        // Update providers
        let mut updated = loaded.clone();
        updated.providers.insert(
            "openai".to_string(),
            PiProviderConfig {
                base_url: Some("https://api.openai.com/v1".to_string()),
                api: Some("openai-completions".to_string()),
                api_key: Some("sk-test".to_string()),
                headers: None,
                auth_header: None,
                models: vec![],
                model_overrides: None,
                compat: None,
                ..Default::default()
            },
        );
        save_pi_profile_for_home(home, updated).unwrap();

        let reloaded = get_pi_profile_for_home(home, "p1").unwrap();
        assert_eq!(reloaded.providers.len(), 2);
        assert!(reloaded.providers.contains_key("ollama"));
        assert!(reloaded.providers.contains_key("openai"));
    }

    // =========================================================================
    // Apply + Read Current Config Tests
    // =========================================================================

    #[test]
    fn test_apply_writes_models_json() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile_with_provider("p1", "Test", "ollama");
        save_pi_profile_for_home(home, profile).unwrap();

        apply_pi_profile_for_home(home, "p1").unwrap();

        let config_path = pi_config_path_for_home(home).unwrap();
        assert!(config_path.exists());

        let raw = std::fs::read_to_string(&config_path).unwrap();
        let parsed: PiCurrentConfig = serde_json::from_str(&raw).unwrap();
        assert!(parsed.providers.contains_key("ollama"));
        assert_eq!(parsed.providers["ollama"].models.len(), 1);
        assert_eq!(parsed.providers["ollama"].models[0].id, "llama3.1:8b");
    }

    #[test]
    fn test_apply_creates_parent_directory() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // ~/.pi/agent/ does not exist yet
        let profile = make_profile("p1", "Minimal");
        save_pi_profile_for_home(home, profile).unwrap();

        apply_pi_profile_for_home(home, "p1").unwrap();

        let config_path = pi_config_path_for_home(home).unwrap();
        assert!(config_path.exists());
        assert!(config_path.parent().unwrap().exists());
    }

    #[test]
    fn test_apply_sets_active_profile() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile("p1", "Test");
        save_pi_profile_for_home(home, profile).unwrap();

        apply_pi_profile_for_home(home, "p1").unwrap();

        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p1"));
    }

    #[test]
    fn test_read_current_config_empty_when_missing() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let config = read_pi_current_config_for_home(home).unwrap();
        assert!(config.providers.is_empty());
    }

    #[test]
    fn test_read_current_config_parses_file() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let profile = make_profile_with_provider("p1", "Test", "ollama");
        save_pi_profile_for_home(home, profile).unwrap();
        apply_pi_profile_for_home(home, "p1").unwrap();

        let config = read_pi_current_config_for_home(home).unwrap();
        assert!(config.providers.contains_key("ollama"));
        assert_eq!(config.providers["ollama"].models.len(), 1);
        assert_eq!(config.providers["ollama"].models[0].id, "llama3.1:8b");
    }

    #[test]
    fn test_read_current_config_handles_malformed_json() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Write invalid JSON
        let config_path = pi_config_path_for_home(home).unwrap();
        std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        std::fs::write(&config_path, "{ invalid json }").unwrap();

        let result = read_pi_current_config_for_home(home);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid Pi config JSON"));
    }

    #[test]
    fn test_apply_read_roundtrip() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Create a profile with two providers
        let mut providers = HashMap::new();
        providers.insert(
            "ollama".to_string(),
            PiProviderConfig {
                base_url: Some("http://localhost:11434/v1".to_string()),
                api: Some("openai-completions".to_string()),
                api_key: Some("ollama".to_string()),
                headers: None,
                auth_header: Some(false),
                models: vec![PiModel {
                    id: "llama3.1:8b".to_string(),
                    name: Some("Llama 3.1 8B".to_string()),
                    api: None,
                    reasoning: false,
                    input: vec!["text".to_string()],
                    context_window: 128000,
                    max_tokens: 16384,
                    cost: None,
                    compat: None,
                    ..Default::default()
                }],
                model_overrides: None,
                compat: None,
                ..Default::default()
            },
        );
        providers.insert(
            "openai".to_string(),
            PiProviderConfig {
                base_url: Some("https://api.openai.com/v1".to_string()),
                api: Some("openai-completions".to_string()),
                api_key: Some("sk-test".to_string()),
                headers: None,
                auth_header: None,
                models: vec![],
                model_overrides: None,
                compat: None,
                ..Default::default()
            },
        );

        let profile = PiProfile {
            id: "p1".to_string(),
            name: "Roundtrip Test".to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers,
        };
        save_pi_profile_for_home(home, profile).unwrap();

        // Apply
        apply_pi_profile_for_home(home, "p1").unwrap();

        // Read back
        let config = read_pi_current_config_for_home(home).unwrap();
        assert_eq!(config.providers.len(), 2);

        let ollama = &config.providers["ollama"];
        assert_eq!(
            ollama.base_url.as_deref(),
            Some("http://localhost:11434/v1")
        );
        assert_eq!(ollama.api.as_deref(), Some("openai-completions"));
        assert_eq!(ollama.api_key.as_deref(), Some("ollama"));
        assert_eq!(ollama.models.len(), 1);
        assert_eq!(ollama.models[0].id, "llama3.1:8b");

        let openai = &config.providers["openai"];
        assert_eq!(
            openai.base_url.as_deref(),
            Some("https://api.openai.com/v1")
        );
        assert!(openai.models.is_empty());

        // Verify active profile is set
        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p1"));
    }

    #[test]
    fn test_apply_overwrites_previous_config() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Create and apply first profile
        save_pi_profile_for_home(home, make_profile_with_provider("p1", "First", "ollama"))
            .unwrap();
        apply_pi_profile_for_home(home, "p1").unwrap();

        let config = read_pi_current_config_for_home(home).unwrap();
        assert_eq!(config.providers.len(), 1);
        assert!(config.providers.contains_key("ollama"));

        // Create and apply second profile with different provider
        save_pi_profile_for_home(home, make_profile_with_provider("p2", "Second", "openai"))
            .unwrap();
        apply_pi_profile_for_home(home, "p2").unwrap();

        let config = read_pi_current_config_for_home(home).unwrap();
        assert_eq!(config.providers.len(), 1);
        assert!(config.providers.contains_key("openai"));
        assert!(!config.providers.contains_key("ollama"));

        // Active should now be p2
        let active = get_active_pi_profile_id_for_home(home).unwrap();
        assert_eq!(active.as_deref(), Some("p2"));
    }

    #[test]
    fn test_config_status_when_missing() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        let status = get_pi_config_status_for_home(home).unwrap();
        assert!(!status.config_exists);
        assert!(status.config_path.ends_with("models.json"));
    }

    #[test]
    fn test_config_status_when_exists() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        save_pi_profile_for_home(home, make_profile("p1", "Test")).unwrap();
        apply_pi_profile_for_home(home, "p1").unwrap();

        let status = get_pi_config_status_for_home(home).unwrap();
        assert!(status.config_exists);
        assert!(status.config_path.ends_with("models.json"));
    }

    #[test]
    fn test_read_current_config_empty_providers_object() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Write empty providers JSON
        let config_path = pi_config_path_for_home(home).unwrap();
        std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        std::fs::write(&config_path, r#"{"providers": {}}"#).unwrap();

        let config = read_pi_current_config_for_home(home).unwrap();
        assert!(config.providers.is_empty());
    }

    #[test]
    fn test_read_current_config_missing_providers_key() {
        let temp = TempDir::new().unwrap();
        let home = home(&temp);

        // Write JSON without providers key (should default to empty)
        let config_path = pi_config_path_for_home(home).unwrap();
        std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        std::fs::write(&config_path, r#"{"other": "data"}"#).unwrap();

        let config = read_pi_current_config_for_home(home).unwrap();
        assert!(config.providers.is_empty());
    }

    #[test]
    fn test_google_ai_ultra_test_args_use_supported_thinking_level() {
        let args = pi_test_args("google-ai-ultra", "gemini-4-hydrogen");
        assert!(args.windows(2).any(|pair| pair == ["--thinking", "low"]));

        let lite_args = pi_test_args("google-ai-ultra", "gemini-3.5-flash-lite");
        assert!(lite_args
            .windows(2)
            .any(|pair| pair == ["--thinking", "minimal"]));
    }

    #[test]
    fn test_write_pi_test_files_omits_empty_builtin_subscription_overlay() {
        let temp = TempDir::new().unwrap();
        write_pi_test_files(temp.path(), "google-ai-ultra", &PiProviderConfig::default()).unwrap();

        let models = std::fs::read_to_string(temp.path().join("models.json")).unwrap();
        let parsed: PiCurrentConfig = serde_json::from_str(&models).unwrap();
        assert!(parsed.providers.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn test_google_ai_ultra_connection_copies_only_its_auth_and_redacts_tokens() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let auth_path = crate::pi_subscriptions::pi_auth_path_for_home(home).unwrap();
        std::fs::write(
            &auth_path,
            serde_json::json!({
                "google-ai-ultra": {
                    "type": "oauth",
                    "access": "ya29.ultra-secret-token",
                    "refresh": "1//ultra-refresh-secret",
                    "expires": chrono::Utc::now().timestamp_millis() + 3_600_000,
                    "dpopKey": { "kty": "EC", "crv": "P-256", "x": "x", "y": "y", "d": "d-secret" }
                },
                "openai": { "type": "api_key", "key": "sk-must-not-copy" }
            })
            .to_string(),
        )
        .unwrap();

        let script = write_executable_script(
            &temp,
            r#"#!/bin/sh
test -f "$PI_CODING_AGENT_DIR/auth.json" || exit 2
grep -q "google-ai-ultra" "$PI_CODING_AGENT_DIR/auth.json" || exit 3
grep -q "sk-must-not-copy" "$PI_CODING_AGENT_DIR/auth.json" && exit 4
printf 'Rejected ya29.ultra-secret-token\n' >&2
exit 1
"#,
        );

        let result = run_pi_provider_test_inner(
            &script,
            Some(home),
            "google-ai-ultra",
            &PiProviderConfig::default(),
            None,
            false,
            Duration::from_secs(10),
        )
        .unwrap();

        assert!(!result.success);
        assert_eq!(result.model_id, "gemini-4-hydrogen");
        assert_eq!(result.error.as_deref(), Some("Rejected [REDACTED]"));
    }
}
