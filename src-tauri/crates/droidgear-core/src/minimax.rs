//! MiniMax Code (desktop app + mcode CLI) configuration management (core).
//!
//! The desktop app and the CLI share one data directory (~/.minimax by
//! default, overridable with MINIMAX_DATA_DIR and the legacy MAVIS_DATA_DIR)
//! and one document: <dataDir>/config.yaml.
//!
//! DroidGear manages only:
//!
//! * custom_provider - BYOK providers (provider key -> name, kind, enabled,
//!   api, options{baseURL, apiKey, headers}, models{...})
//! * the top-level runtime scalars defaultModel, defaultModelVariant,
//!   permissionMode and minimaxModelSource
//!
//! The managed provider: tree and minimax_api are read-only here: DroidGear
//! lists managed models so a default model can be picked, but never writes
//! them. Writes are surgical text edits verified against the original document
//! (see minimax_yaml), so comments, anchors, aliases and unknown keys in the
//! rest of the file survive.
//!
//! Reference: https://code.minimax.cn/docs/code/account/byok-agent-setup and
//! https://code.minimax.cn/docs/cli/configuration.

use serde::{Deserialize, Serialize};
use serde_norway::{Mapping, Value};
use specta::Type;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::minimax_yaml::{self, ChildEdit, Document, Node};
use crate::paths::{self, ConfigPaths};
use crate::storage;

/// The single configuration document inside the MiniMax data directory.
pub const MINIMAX_CONFIG_FILENAME: &str = "config.yaml";

/// Top-level mapping holding BYOK providers.
pub const MINIMAX_CUSTOM_PROVIDER_KEY: &str = "custom_provider";

/// Top-level mapping holding MiniMax-managed models. Read-only for DroidGear.
pub const MINIMAX_MANAGED_PROVIDER_KEY: &str = "provider";

/// Wire protocols a custom provider may declare.
pub const MINIMAX_API_FORMATS: [&str; 4] = [
    "anthropic-messages",
    "openai-completions",
    "openai-responses",
    "google-generative-ai",
];

/// Values accepted by the top-level permissionMode key.
pub const MINIMAX_PERMISSION_MODES: [&str; 4] = ["default", "auto", "bypassPermissions", "off"];

/// Values accepted by the top-level minimaxModelSource key.
pub const MINIMAX_MODEL_SOURCES: [&str; 2] = ["token_plan", "minimax_api_key"];

/// Provider keys MiniMax reserves; a custom provider must not reuse them.
pub const MINIMAX_RESERVED_PROVIDER_KEYS: [&str; 5] = [
    "minimax",
    "minimax_api",
    "openai-codex",
    "provider",
    "custom_provider",
];

/// Top-level runtime scalars DroidGear may write.
pub const MINIMAX_RUNTIME_KEYS: [&str; 4] = [
    "defaultModel",
    "defaultModelVariant",
    "permissionMode",
    "minimaxModelSource",
];

// ============================================================================
// Types
// ============================================================================

/// Token limits of one model. Both values are positive token counts, never
/// strings such as 128K.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxModelLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<u64>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Input/output modalities of one model. Only declare what the provider
/// actually accepts.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxModalities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub output: Vec<String>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Thinking configuration of one model. effortOptions is the selectable set;
/// the current session choice is never written here.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxThinking {
    #[serde(
        rename = "effortOptions",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub effort_options: Vec<String>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// One model of a custom provider, keyed in YAML by its exact model id.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxModel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<MinimaxModelLimit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modalities: Option<MinimaxModalities>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<MinimaxThinking>,
    #[serde(rename = "tool_call", default, skip_serializing_if = "Option::is_none")]
    pub tool_call: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Connection options of a custom provider. baseURL and apiKey keep their
/// fixed casing; apiKey must hold the real key (environment variables are not
/// expanded by MiniMax Code).
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxProviderOptions {
    #[serde(rename = "baseURL", default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(rename = "apiKey", default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// One entry of custom_provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxProvider {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<MinimaxProviderOptions>,
    #[serde(default)]
    pub models: BTreeMap<String, MinimaxModel>,
    #[serde(flatten)]
    #[specta(skip)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// The top-level runtime scalars DroidGear reads and writes.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxRuntimeSettings {
    #[serde(
        rename = "defaultModel",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_model: Option<String>,
    #[serde(
        rename = "defaultModelVariant",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_model_variant: Option<String>,
    #[serde(
        rename = "permissionMode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_mode: Option<String>,
    #[serde(
        rename = "minimaxModelSource",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub minimax_model_source: Option<String>,
}

/// One model of the MiniMax-managed provider: tree, offered read-only so a
/// default model can reference it as provider/model.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxManagedModel {
    pub provider_id: String,
    pub model_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The managed parts of config.yaml.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxConfig {
    pub config_path: String,
    pub config_exists: bool,
    pub providers: BTreeMap<String, MinimaxProvider>,
    pub runtime: MinimaxRuntimeSettings,
    pub managed_models: Vec<MinimaxManagedModel>,
}

/// Cheap status used by the GUI and TUI headers.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxConfigStatus {
    pub data_dir: String,
    pub config_path: String,
    pub config_exists: bool,
    pub provider_count: u32,
    pub model_count: u32,
    pub has_managed_models: bool,
}

// ============================================================================
// Data directory resolution
// ============================================================================

/// Default data directory: ~/.minimax.
pub fn default_minimax_home_for_home(home_dir: &Path) -> PathBuf {
    home_dir.join(".minimax")
}

/// Environment override: MINIMAX_DATA_DIR first, MAVIS_DATA_DIR as the
/// documented compatibility fallback.
pub fn minimax_home_env_override() -> Option<PathBuf> {
    for key in ["MINIMAX_DATA_DIR", "MAVIS_DATA_DIR"] {
        if let Some(value) = std::env::var_os(key) {
            let text = value.to_string_lossy().trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
    }
    None
}

/// Resolve the data directory: DroidGear custom path wins, then the
/// environment override, then ~/.minimax.
pub fn resolve_minimax_home(
    home_dir: &Path,
    config: &ConfigPaths,
    env_override: Option<&Path>,
) -> PathBuf {
    if let Some(custom) = config
        .minimax
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return PathBuf::from(custom);
    }
    if let Some(env_override) = env_override {
        return env_override.to_path_buf();
    }
    default_minimax_home_for_home(home_dir)
}

/// Data directory for a given home, honoring the custom path and the
/// environment override.
pub fn get_minimax_home_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    let config = paths::load_config_paths_for_home(home_dir);
    Ok(resolve_minimax_home(
        home_dir,
        &config,
        minimax_home_env_override().as_deref(),
    ))
}

/// Data directory for the current user.
pub fn get_minimax_home() -> Result<PathBuf, String> {
    get_minimax_home_for_home(&paths::get_home_dir()?)
}

/// config.yaml path for a given home.
pub fn minimax_config_path_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(get_minimax_home_for_home(home_dir)?.join(MINIMAX_CONFIG_FILENAME))
}

/// config.yaml path for the current user.
pub fn minimax_config_path() -> Result<PathBuf, String> {
    minimax_config_path_for_home(&paths::get_home_dir()?)
}

// ============================================================================
// Reading
// ============================================================================

fn read_text(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Ok(String::new());
    }
    std::fs::read_to_string(path).map_err(|error| format!("读取 {} 失败：{error}", path.display()))
}

fn parse_root(text: &str, config_path: &Path) -> Result<Mapping, String> {
    if text.trim().is_empty() {
        return Ok(Mapping::new());
    }
    let root: Value = serde_norway::from_str(text)
        .map_err(|error| format!("解析 {} 失败：{error}", config_path.display()))?;
    Ok(root.as_mapping().cloned().unwrap_or_default())
}

fn mapping_get<'a>(mapping: &'a Mapping, key: &str) -> Option<&'a Value> {
    mapping.get(Value::String(key.to_string()))
}

fn parse_providers(root: &Mapping) -> Result<BTreeMap<String, MinimaxProvider>, String> {
    let mut providers = BTreeMap::new();
    let Some(value) = mapping_get(root, MINIMAX_CUSTOM_PROVIDER_KEY) else {
        return Ok(providers);
    };
    if value.is_null() {
        return Ok(providers);
    }
    let Some(mapping) = value.as_mapping() else {
        return Err("custom_provider 不是映射，无法读取".to_string());
    };
    for (key, entry) in mapping {
        let id = key
            .as_str()
            .ok_or_else(|| "custom_provider 的键必须是字符串".to_string())?
            .to_string();
        let text = serde_norway::to_string(entry)
            .map_err(|error| format!("序列化 custom_provider.{id} 失败：{error}"))?;
        let provider: MinimaxProvider = serde_norway::from_str(&text)
            .map_err(|error| format!("解析 custom_provider.{id} 失败：{error}"))?;
        providers.insert(id, provider);
    }
    Ok(providers)
}

fn scalar_string(root: &Mapping, key: &str) -> Option<String> {
    let value = mapping_get(root, key)?;
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => {
            log::warn!("minimax config: {key} is not a scalar, ignoring it");
            None
        }
    }
}

fn parse_runtime(root: &Mapping) -> MinimaxRuntimeSettings {
    MinimaxRuntimeSettings {
        default_model: scalar_string(root, "defaultModel"),
        default_model_variant: scalar_string(root, "defaultModelVariant"),
        permission_mode: scalar_string(root, "permissionMode"),
        minimax_model_source: scalar_string(root, "minimaxModelSource"),
    }
}

fn parse_managed_models(root: &Mapping) -> Vec<MinimaxManagedModel> {
    let mut models = Vec::new();
    let Some(providers) =
        mapping_get(root, MINIMAX_MANAGED_PROVIDER_KEY).and_then(Value::as_mapping)
    else {
        return models;
    };
    for (provider_key, provider_value) in providers {
        let Some(provider_id) = provider_key.as_str() else {
            continue;
        };
        let Some(provider_map) = provider_value.as_mapping() else {
            continue;
        };
        let Some(model_map) = mapping_get(provider_map, "models").and_then(Value::as_mapping)
        else {
            continue;
        };
        for (model_key, model_value) in model_map {
            let Some(model_id) = model_key.as_str() else {
                continue;
            };
            let name = model_value
                .as_mapping()
                .and_then(|model| mapping_get(model, "name"))
                .and_then(Value::as_str)
                .map(str::to_string);
            models.push(MinimaxManagedModel {
                provider_id: provider_id.to_string(),
                model_id: model_id.to_string(),
                name,
            });
        }
    }
    models
}

/// Read the managed parts of a config.yaml at an explicit path.
pub fn read_minimax_config_at(config_path: &Path) -> Result<MinimaxConfig, String> {
    let text = read_text(config_path)?;
    let root = parse_root(&text, config_path)?;
    Ok(MinimaxConfig {
        config_path: config_path.to_string_lossy().to_string(),
        config_exists: config_path.exists(),
        providers: parse_providers(&root)?,
        runtime: parse_runtime(&root),
        managed_models: parse_managed_models(&root),
    })
}

/// Read the managed parts of config.yaml for a given home.
pub fn read_minimax_config_for_home(home_dir: &Path) -> Result<MinimaxConfig, String> {
    read_minimax_config_at(&minimax_config_path_for_home(home_dir)?)
}

/// Read the managed parts of config.yaml for the current user.
pub fn read_minimax_config() -> Result<MinimaxConfig, String> {
    read_minimax_config_for_home(&paths::get_home_dir()?)
}

/// Status of config.yaml at an explicit path.
pub fn get_minimax_config_status_at(config_path: &Path) -> Result<MinimaxConfigStatus, String> {
    let config = read_minimax_config_at(config_path)?;
    let model_count: u32 = config
        .providers
        .values()
        .map(|provider| provider.models.len() as u32)
        .sum();
    Ok(MinimaxConfigStatus {
        data_dir: config_path
            .parent()
            .map(|parent| parent.to_string_lossy().to_string())
            .unwrap_or_default(),
        config_path: config.config_path,
        config_exists: config.config_exists,
        provider_count: config.providers.len() as u32,
        model_count,
        has_managed_models: !config.managed_models.is_empty(),
    })
}

/// Status of config.yaml for a given home.
pub fn get_minimax_config_status_for_home(home_dir: &Path) -> Result<MinimaxConfigStatus, String> {
    get_minimax_config_status_at(&minimax_config_path_for_home(home_dir)?)
}

/// Status of config.yaml for the current user.
pub fn get_minimax_config_status() -> Result<MinimaxConfigStatus, String> {
    get_minimax_config_status_for_home(&paths::get_home_dir()?)
}

// ============================================================================
// Validation
// ============================================================================

fn has_control_chars(value: &str) -> bool {
    value.chars().any(|ch| ch.is_control())
}

/// Provider keys must be simple, non-reserved YAML keys.
pub fn validate_minimax_provider_id(provider_id: &str) -> Result<(), String> {
    let id = provider_id.trim();
    if id.is_empty() {
        return Err("供应商键不能为空".to_string());
    }
    if id != provider_id {
        return Err("供应商键不能包含首尾空白".to_string());
    }
    let mut chars = id.chars();
    let first = chars.next().unwrap_or_default();
    if !first.is_ascii_alphanumeric() {
        return Err("供应商键必须以字母或数字开头".to_string());
    }
    if !id
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
    {
        return Err("供应商键只能包含字母、数字、下划线、连字符和点".to_string());
    }
    if MINIMAX_RESERVED_PROVIDER_KEYS
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(id))
    {
        return Err(format!("{id} 是 MiniMax 保留名称，不能用作自定义供应商键"));
    }
    Ok(())
}

fn validate_headers(headers: &BTreeMap<String, String>, scope: &str) -> Result<(), String> {
    let mut seen: Vec<String> = Vec::new();
    for (name, value) in headers {
        if name.trim().is_empty() {
            return Err(format!("{scope} 的请求头名称不能为空"));
        }
        if has_control_chars(name) || has_control_chars(value) {
            return Err(format!("{scope} 的请求头 {name} 不能包含换行或控制字符"));
        }
        let lowered = name.to_ascii_lowercase();
        if seen.contains(&lowered) {
            return Err(format!(
                "{scope} 的请求头 {name} 与其他请求头仅大小写不同，MiniMax 不允许同时配置"
            ));
        }
        seen.push(lowered);
    }
    Ok(())
}

fn validate_model(model_id: &str, model: &MinimaxModel) -> Result<(), String> {
    if model_id.trim().is_empty() {
        return Err("模型 ID 不能为空".to_string());
    }
    if has_control_chars(model_id) {
        return Err(format!("模型 ID {model_id} 不能包含换行或控制字符"));
    }
    if let Some(limit) = &model.limit {
        for (label, value) in [("context", limit.context), ("output", limit.output)] {
            if let Some(value) = value {
                if value == 0 {
                    return Err(format!("模型 {model_id} 的 limit.{label} 必须是正整数"));
                }
            }
        }
    }
    if let Some(modalities) = &model.modalities {
        for value in modalities.input.iter().chain(modalities.output.iter()) {
            if value.trim().is_empty() || has_control_chars(value) {
                return Err(format!("模型 {model_id} 的 modalities 含有无效取值"));
            }
        }
    }
    if let Some(thinking) = &model.thinking {
        for option in &thinking.effort_options {
            if option.trim().is_empty() || has_control_chars(option) {
                return Err(format!("模型 {model_id} 的 effortOptions 含有无效取值"));
            }
        }
    }
    if let Some(headers) = &model.headers {
        validate_headers(headers, &format!("模型 {model_id}"))?;
    }
    Ok(())
}

/// Validate a provider entry before it is written.
pub fn validate_minimax_provider(
    provider_id: &str,
    provider: &MinimaxProvider,
) -> Result<(), String> {
    validate_minimax_provider_id(provider_id)?;

    let api = provider.api.as_deref().map(str::trim).unwrap_or_default();
    if api.is_empty() {
        return Err("供应商必须声明 api 协议".to_string());
    }
    if !MINIMAX_API_FORMATS.contains(&api) {
        return Err(format!(
            "不支持的 api 协议 {api}，可选：{}",
            MINIMAX_API_FORMATS.join("、")
        ));
    }

    let options = provider
        .options
        .as_ref()
        .ok_or_else(|| "供应商必须提供 options".to_string())?;
    let base_url = options
        .base_url
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    if base_url.is_empty() {
        return Err("供应商必须提供 options.baseURL".to_string());
    }
    if has_control_chars(base_url) {
        return Err("options.baseURL 不能包含换行或控制字符".to_string());
    }
    if let Some(api_key) = &options.api_key {
        if api_key.trim().is_empty() {
            return Err("options.apiKey 不能为空白".to_string());
        }
        if has_control_chars(api_key) {
            return Err("options.apiKey 不能包含换行或控制字符".to_string());
        }
    }
    if let Some(headers) = &options.headers {
        validate_headers(headers, "供应商")?;
    }

    if provider.models.is_empty() {
        return Err("供应商至少需要一个模型".to_string());
    }
    for (model_id, model) in &provider.models {
        validate_model(model_id, model)?;
    }
    Ok(())
}

/// Validate one runtime scalar before it is written.
pub fn validate_minimax_runtime_value(key: &str, value: &str) -> Result<(), String> {
    if !MINIMAX_RUNTIME_KEYS.contains(&key) {
        return Err(format!("不支持的 Runtime 键：{key}"));
    }
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(format!("{key} 不能为空"));
    }
    if has_control_chars(value) {
        return Err(format!("{key} 不能包含换行或控制字符"));
    }
    match key {
        "permissionMode" if !MINIMAX_PERMISSION_MODES.contains(&trimmed) => {
            return Err(format!(
                "permissionMode 只能是 {}",
                MINIMAX_PERMISSION_MODES.join("、")
            ));
        }
        "minimaxModelSource" if !MINIMAX_MODEL_SOURCES.contains(&trimmed) => {
            return Err(format!(
                "minimaxModelSource 只能是 {}",
                MINIMAX_MODEL_SOURCES.join("、")
            ));
        }
        _ => {}
    }
    Ok(())
}

// ============================================================================
// Writing
// ============================================================================

/// Model reference mcode accepts for a model of a custom provider.
///
/// A bare `<provider>/<model>` is resolved against the managed `provider:`
/// tree — the configured MiniMax route — so a BYOK model has to carry the
/// `custom_provider:` route prefix. Without it mcode fails with
/// "Model ... is not available for the \"configured_provider\" route".
pub fn custom_provider_model_reference(provider_id: &str, model_id: &str) -> String {
    format!("{MINIMAX_CUSTOM_PROVIDER_KEY}:{provider_id}/{model_id}")
}

/// Rewrite a `defaultModel` value typed as a bare `<custom provider
/// key>/<model id>` into the prefixed form. Managed `provider/model`
/// references, prefixed references, model ids that contain `/` and `#variant`
/// suffixes are left untouched.
fn normalize_default_model_reference(config_path: &Path, value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    let prefix = format!("{MINIMAX_CUSTOM_PROVIDER_KEY}:");
    if trimmed.is_empty() || trimmed.starts_with(&prefix) {
        return Ok(trimmed.to_string());
    }
    let Some((provider_id, _)) = trimmed.split_once('/') else {
        return Ok(trimmed.to_string());
    };
    let text = read_text(config_path)?;
    let root = parse_root(&text, config_path)?;
    if parse_providers(&root)?.contains_key(provider_id) {
        return Ok(format!("{prefix}{trimmed}"));
    }
    Ok(trimmed.to_string())
}

fn extra_entries(extra: &BTreeMap<String, serde_json::Value>) -> Vec<(String, Node)> {
    extra
        .iter()
        .map(|(key, value)| (key.clone(), Node::from_json(value)))
        .collect()
}

fn headers_to_node(headers: &BTreeMap<String, String>) -> Node {
    Node::Map(
        headers
            .iter()
            .map(|(name, value)| (name.clone(), Node::Str(value.clone())))
            .collect(),
    )
}

fn string_seq(values: &[String]) -> Node {
    Node::Seq(values.iter().cloned().map(Node::Str).collect())
}

fn limit_to_node(limit: &MinimaxModelLimit) -> Node {
    let mut entries: Vec<(String, Node)> = Vec::new();
    if let Some(context) = limit.context {
        entries.push(("context".to_string(), Node::Int(context as i64)));
    }
    if let Some(output) = limit.output {
        entries.push(("output".to_string(), Node::Int(output as i64)));
    }
    entries.extend(extra_entries(&limit.extra));
    Node::Map(entries)
}

fn model_to_node(model: &MinimaxModel) -> Node {
    let mut entries: Vec<(String, Node)> = Vec::new();
    if let Some(name) = &model.name {
        entries.push(("name".to_string(), Node::Str(name.clone())));
    }
    if let Some(enabled) = model.enabled {
        entries.push(("enabled".to_string(), Node::Bool(enabled)));
    }
    if let Some(limit) = &model.limit {
        entries.push(("limit".to_string(), limit_to_node(limit)));
    }
    if let Some(modalities) = &model.modalities {
        let mut modality_entries: Vec<(String, Node)> = Vec::new();
        if !modalities.input.is_empty() {
            modality_entries.push(("input".to_string(), string_seq(&modalities.input)));
        }
        if !modalities.output.is_empty() {
            modality_entries.push(("output".to_string(), string_seq(&modalities.output)));
        }
        modality_entries.extend(extra_entries(&modalities.extra));
        entries.push(("modalities".to_string(), Node::Map(modality_entries)));
    }
    if let Some(reasoning) = model.reasoning {
        entries.push(("reasoning".to_string(), Node::Bool(reasoning)));
    }
    if let Some(thinking) = &model.thinking {
        let mut thinking_entries: Vec<(String, Node)> = Vec::new();
        if !thinking.effort_options.is_empty() {
            thinking_entries.push((
                "effortOptions".to_string(),
                string_seq(&thinking.effort_options),
            ));
        }
        thinking_entries.extend(extra_entries(&thinking.extra));
        entries.push(("thinking".to_string(), Node::Map(thinking_entries)));
    }
    if let Some(tool_call) = model.tool_call {
        entries.push(("tool_call".to_string(), Node::Bool(tool_call)));
    }
    if let Some(headers) = &model.headers {
        entries.push(("headers".to_string(), headers_to_node(headers)));
    }
    entries.extend(extra_entries(&model.extra));
    Node::Map(entries)
}

fn options_to_node(options: &MinimaxProviderOptions) -> Node {
    let mut entries: Vec<(String, Node)> = Vec::new();
    if let Some(base_url) = &options.base_url {
        entries.push(("baseURL".to_string(), Node::Str(base_url.clone())));
    }
    if let Some(api_key) = &options.api_key {
        entries.push(("apiKey".to_string(), Node::Str(api_key.clone())));
    }
    if let Some(headers) = &options.headers {
        entries.push(("headers".to_string(), headers_to_node(headers)));
    }
    entries.extend(extra_entries(&options.extra));
    Node::Map(entries)
}

/// Serialize a provider entry in the documented key order. Absent optional
/// fields are omitted, never written as null.
pub fn minimax_provider_to_node(provider: &MinimaxProvider) -> Node {
    let mut entries: Vec<(String, Node)> = Vec::new();
    if let Some(name) = &provider.name {
        entries.push(("name".to_string(), Node::Str(name.clone())));
    }
    if let Some(kind) = &provider.kind {
        entries.push(("kind".to_string(), Node::Str(kind.clone())));
    }
    if let Some(enabled) = provider.enabled {
        entries.push(("enabled".to_string(), Node::Bool(enabled)));
    }
    if let Some(api) = &provider.api {
        entries.push(("api".to_string(), Node::Str(api.clone())));
    }
    if let Some(options) = &provider.options {
        entries.push(("options".to_string(), options_to_node(options)));
    }
    let models: Vec<(String, Node)> = provider
        .models
        .iter()
        .map(|(model_id, model)| (model_id.clone(), model_to_node(model)))
        .collect();
    entries.push(("models".to_string(), Node::Map(models)));
    entries.extend(extra_entries(&provider.extra));
    Node::Map(entries)
}

fn write_with_edit(
    config_path: &Path,
    edited_top_keys: &[&str],
    child_edit: ChildEdit<'_>,
    edit: impl FnOnce(&mut Document) -> Result<(), String>,
) -> Result<(), String> {
    let original = read_text(config_path)?;
    // Refuse to touch a document DroidGear cannot parse.
    parse_root(&original, config_path)?;
    let mut document = Document::parse(&original);
    edit(&mut document)?;
    let updated = document.render();
    minimax_yaml::verify_untouched(
        &original,
        &updated,
        edited_top_keys,
        MINIMAX_CUSTOM_PROVIDER_KEY,
        child_edit,
    )?;
    storage::atomic_write_private(config_path, updated.as_bytes())
}

/// Create or replace one custom_provider entry at an explicit path.
pub fn save_minimax_provider_at(
    config_path: &Path,
    provider_id: &str,
    provider: &MinimaxProvider,
) -> Result<(), String> {
    validate_minimax_provider(provider_id, provider)?;
    let node = minimax_provider_to_node(provider);
    write_with_edit(
        config_path,
        &[MINIMAX_CUSTOM_PROVIDER_KEY],
        ChildEdit::Upsert(provider_id),
        |document| {
            minimax_yaml::upsert_child(document, MINIMAX_CUSTOM_PROVIDER_KEY, provider_id, &node)
        },
    )
}

/// Create or replace one custom_provider entry for a given home.
pub fn save_minimax_provider_for_home(
    home_dir: &Path,
    provider_id: &str,
    provider: &MinimaxProvider,
) -> Result<(), String> {
    save_minimax_provider_at(
        &minimax_config_path_for_home(home_dir)?,
        provider_id,
        provider,
    )
}

/// Create or replace one custom_provider entry for the current user.
pub fn save_minimax_provider(provider_id: &str, provider: &MinimaxProvider) -> Result<(), String> {
    save_minimax_provider_for_home(&paths::get_home_dir()?, provider_id, provider)
}

/// Delete one custom_provider entry at an explicit path. Returns whether it
/// existed.
pub fn delete_minimax_provider_at(config_path: &Path, provider_id: &str) -> Result<bool, String> {
    validate_minimax_provider_id(provider_id)?;
    let existing = read_minimax_config_at(config_path)?;
    if !existing.providers.contains_key(provider_id) {
        return Ok(false);
    }
    write_with_edit(
        config_path,
        &[MINIMAX_CUSTOM_PROVIDER_KEY],
        ChildEdit::Remove(provider_id),
        |document| {
            minimax_yaml::remove_child(document, MINIMAX_CUSTOM_PROVIDER_KEY, provider_id)?;
            Ok(())
        },
    )?;
    Ok(true)
}

/// Delete one custom_provider entry for a given home.
pub fn delete_minimax_provider_for_home(
    home_dir: &Path,
    provider_id: &str,
) -> Result<bool, String> {
    delete_minimax_provider_at(&minimax_config_path_for_home(home_dir)?, provider_id)
}

/// Delete one custom_provider entry for the current user.
pub fn delete_minimax_provider(provider_id: &str) -> Result<bool, String> {
    delete_minimax_provider_for_home(&paths::get_home_dir()?, provider_id)
}

/// Set or remove one top-level runtime scalar at an explicit path.
///
/// A `defaultModel` written as a bare `<custom provider key>/<model id>` is
/// repaired to the `custom_provider:<key>/<model id>` form mcode requires.
pub fn set_minimax_runtime_value_at(
    config_path: &Path,
    key: &str,
    value: Option<&str>,
) -> Result<(), String> {
    if !MINIMAX_RUNTIME_KEYS.contains(&key) {
        return Err(format!("不支持的 Runtime 键：{key}"));
    }
    let normalized = match value {
        Some(text) => {
            validate_minimax_runtime_value(key, text)?;
            if key == "defaultModel" {
                Some(normalize_default_model_reference(config_path, text)?)
            } else {
                Some(text.to_string())
            }
        }
        None => None,
    };
    write_with_edit(config_path, &[key], ChildEdit::None, |document| {
        minimax_yaml::set_top_scalar(document, key, normalized.as_deref())
    })
}

/// Set or remove one top-level runtime scalar for a given home.
pub fn set_minimax_runtime_value_for_home(
    home_dir: &Path,
    key: &str,
    value: Option<&str>,
) -> Result<(), String> {
    set_minimax_runtime_value_at(&minimax_config_path_for_home(home_dir)?, key, value)
}

/// Set or remove one top-level runtime scalar for the current user.
pub fn set_minimax_runtime_value(key: &str, value: Option<&str>) -> Result<(), String> {
    set_minimax_runtime_value_for_home(&paths::get_home_dir()?, key, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const EXISTING: &str = r#"# MiniMax Code configuration
logLevel: info
provider:
  minimax:
    name: MiniMax
    models:
      MiniMax-M3:
        name: M3
        capabilities: &ref_0
          support_files_api: true
      MiniMax-M4:
        name: M4
        capabilities: *ref_0
defaultModel: minimax/MiniMax-M4
dataContribution:
  enabled: false
"#;

    fn write_config(dir: &Path, text: &str) -> PathBuf {
        let path = dir.join(MINIMAX_CONFIG_FILENAME);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn sample_provider() -> MinimaxProvider {
        let mut models = BTreeMap::new();
        models.insert(
            "vendor/model-id".to_string(),
            MinimaxModel {
                name: Some("My Model".to_string()),
                enabled: Some(true),
                limit: Some(MinimaxModelLimit {
                    context: Some(32000),
                    output: Some(2048),
                    extra: BTreeMap::new(),
                }),
                modalities: Some(MinimaxModalities {
                    input: vec!["text".to_string()],
                    output: vec!["text".to_string()],
                    extra: BTreeMap::new(),
                }),
                reasoning: Some(true),
                thinking: Some(MinimaxThinking {
                    effort_options: vec!["off".to_string(), "on".to_string()],
                    extra: BTreeMap::new(),
                }),
                tool_call: Some(true),
                headers: None,
                extra: BTreeMap::new(),
            },
        );
        MinimaxProvider {
            name: Some("My Gateway".to_string()),
            kind: Some("custom".to_string()),
            enabled: Some(true),
            api: Some("openai-completions".to_string()),
            options: Some(MinimaxProviderOptions {
                base_url: Some("https://example.invalid/v1".to_string()),
                api_key: Some("sk-real-key".to_string()),
                headers: None,
                extra: BTreeMap::new(),
            }),
            models,
            extra: BTreeMap::new(),
        }
    }

    #[test]
    fn save_provider_preserves_managed_tree_and_reads_back() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);

        save_minimax_provider_at(&path, "my-gateway", &sample_provider()).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("# MiniMax Code configuration"));
        assert!(text.contains("capabilities: &ref_0"));
        assert!(text.contains("capabilities: *ref_0"));
        assert!(text.contains("defaultModel: minimax/MiniMax-M4"));
        assert!(text.contains("  my-gateway:"));
        assert!(text.contains("      \"vendor/model-id\":"));
        assert!(text.contains("      baseURL: \"https://example.invalid/v1\""));

        let config = read_minimax_config_at(&path).unwrap();
        let provider = config.providers.get("my-gateway").unwrap();
        assert_eq!(provider.api.as_deref(), Some("openai-completions"));
        assert_eq!(
            provider
                .options
                .as_ref()
                .and_then(|options| options.base_url.as_deref()),
            Some("https://example.invalid/v1")
        );
        let model = provider.models.get("vendor/model-id").unwrap();
        assert_eq!(
            model.limit.as_ref().and_then(|limit| limit.output),
            Some(2048)
        );
        assert_eq!(
            model
                .thinking
                .as_ref()
                .map(|thinking| thinking.effort_options.clone()),
            Some(vec!["off".to_string(), "on".to_string()])
        );
        assert_eq!(model.tool_call, Some(true));
        assert!(config
            .managed_models
            .iter()
            .any(|model| model.model_id == "MiniMax-M4"));
        assert_eq!(
            config.runtime.default_model.as_deref(),
            Some("minimax/MiniMax-M4")
        );
    }

    #[test]
    fn save_provider_keeps_unknown_fields_of_other_entries() {
        let temp = TempDir::new().unwrap();
        let existing = format!(
            "{EXISTING}custom_provider:\n  other:\n    name: Other\n    futureField: 42\n    models:\n      m1:\n        name: M1\n"
        );
        let path = write_config(temp.path(), &existing);

        save_minimax_provider_at(&path, "my-gateway", &sample_provider()).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("futureField: 42"));
        let config = read_minimax_config_at(&path).unwrap();
        assert!(config.providers.contains_key("other"));
        assert!(config.providers.contains_key("my-gateway"));
    }

    #[test]
    fn unknown_fields_of_an_edited_entry_survive_a_resave() {
        let temp = TempDir::new().unwrap();
        let path = write_config(
            temp.path(),
            "custom_provider:\n  my-gateway:\n    name: Old\n    api: openai-completions\n    futureField: 42\n    options:\n      baseURL: https://old.invalid/v1\n      apiKey: old\n    models:\n      m1:\n        name: M1\n",
        );

        let config = read_minimax_config_at(&path).unwrap();
        let mut provider = config.providers.get("my-gateway").unwrap().clone();
        provider.name = Some("New".to_string());
        save_minimax_provider_at(&path, "my-gateway", &provider).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("futureField: 42"));
        assert!(text.contains("name: \"New\""));
    }

    #[test]
    fn delete_provider_removes_only_that_entry() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);
        save_minimax_provider_at(&path, "first", &sample_provider()).unwrap();
        save_minimax_provider_at(&path, "second", &sample_provider()).unwrap();

        assert!(delete_minimax_provider_at(&path, "first").unwrap());
        assert!(!delete_minimax_provider_at(&path, "first").unwrap());

        let config = read_minimax_config_at(&path).unwrap();
        assert!(!config.providers.contains_key("first"));
        assert!(config.providers.contains_key("second"));
    }

    #[test]
    fn runtime_values_are_written_and_removed() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);

        set_minimax_runtime_value_at(&path, "permissionMode", Some("auto")).unwrap();
        set_minimax_runtime_value_at(&path, "minimaxModelSource", Some("minimax_api_key")).unwrap();
        set_minimax_runtime_value_at(&path, "defaultModel", Some("minimax/MiniMax-M3")).unwrap();

        let config = read_minimax_config_at(&path).unwrap();
        assert_eq!(config.runtime.permission_mode.as_deref(), Some("auto"));
        assert_eq!(
            config.runtime.minimax_model_source.as_deref(),
            Some("minimax_api_key")
        );
        assert_eq!(
            config.runtime.default_model.as_deref(),
            Some("minimax/MiniMax-M3")
        );

        set_minimax_runtime_value_at(&path, "permissionMode", None).unwrap();
        let config = read_minimax_config_at(&path).unwrap();
        assert!(config.runtime.permission_mode.is_none());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("capabilities: *ref_0"));
    }

    #[test]
    fn runtime_values_are_validated() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);

        assert!(set_minimax_runtime_value_at(&path, "permissionMode", Some("nope")).is_err());
        assert!(set_minimax_runtime_value_at(&path, "minimaxModelSource", Some("token")).is_err());
        assert!(set_minimax_runtime_value_at(&path, "unknownKey", Some("x")).is_err());
        assert!(set_minimax_runtime_value_at(&path, "defaultModel", Some("  ")).is_err());
    }

    #[test]
    fn default_model_of_a_custom_provider_gets_its_route_prefix() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);
        save_minimax_provider_at(&path, "acme", &sample_provider()).unwrap();

        // A bare provider/model is what mcode resolves against the managed
        // provider tree and rejects, so it is repaired before the write.
        set_minimax_runtime_value_at(&path, "defaultModel", Some("acme/vendor/model-id")).unwrap();
        let config = read_minimax_config_at(&path).unwrap();
        assert_eq!(
            config.runtime.default_model.as_deref(),
            Some("custom_provider:acme/vendor/model-id")
        );

        // An already prefixed reference is kept as it is.
        set_minimax_runtime_value_at(
            &path,
            "defaultModel",
            Some("custom_provider:acme/vendor/model-id"),
        )
        .unwrap();
        let config = read_minimax_config_at(&path).unwrap();
        assert_eq!(
            config.runtime.default_model.as_deref(),
            Some("custom_provider:acme/vendor/model-id")
        );

        // Managed models keep the plain provider/model form.
        set_minimax_runtime_value_at(&path, "defaultModel", Some("minimax/MiniMax-M4")).unwrap();
        let config = read_minimax_config_at(&path).unwrap();
        assert_eq!(
            config.runtime.default_model.as_deref(),
            Some("minimax/MiniMax-M4")
        );
    }

    #[test]
    fn custom_provider_model_reference_uses_the_route_prefix() {
        assert_eq!(
            custom_provider_model_reference("acme", "model-a"),
            "custom_provider:acme/model-a"
        );
    }

    #[test]
    fn provider_validation_rejects_reserved_and_broken_entries() {
        let provider = sample_provider();
        assert!(validate_minimax_provider("minimax", &provider).is_err());
        assert!(validate_minimax_provider("MiniMax_Api", &provider).is_err());
        assert!(validate_minimax_provider("bad key", &provider).is_err());
        assert!(validate_minimax_provider("my-gateway", &provider).is_ok());

        let mut no_models = provider.clone();
        no_models.models.clear();
        assert!(validate_minimax_provider("my-gateway", &no_models).is_err());

        let mut bad_api = provider.clone();
        bad_api.api = Some("openai".to_string());
        assert!(validate_minimax_provider("my-gateway", &bad_api).is_err());

        let mut no_base_url = provider.clone();
        no_base_url.options.as_mut().unwrap().base_url = None;
        assert!(validate_minimax_provider("my-gateway", &no_base_url).is_err());

        let mut duplicate_headers = provider.clone();
        let mut headers = BTreeMap::new();
        headers.insert("Authorization".to_string(), "a".to_string());
        headers.insert("authorization".to_string(), "b".to_string());
        duplicate_headers.options.as_mut().unwrap().headers = Some(headers);
        assert!(validate_minimax_provider("my-gateway", &duplicate_headers).is_err());

        let mut zero_limit = provider.clone();
        zero_limit
            .models
            .get_mut("vendor/model-id")
            .unwrap()
            .limit
            .as_mut()
            .unwrap()
            .output = Some(0);
        assert!(validate_minimax_provider("my-gateway", &zero_limit).is_err());
    }

    #[test]
    fn unparseable_config_is_never_rewritten() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), "custom_provider:\n  - broken\n");
        let original = std::fs::read_to_string(&path).unwrap();

        assert!(save_minimax_provider_at(&path, "my-gateway", &sample_provider()).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn missing_config_is_created_with_only_the_managed_block() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join(MINIMAX_CONFIG_FILENAME);

        save_minimax_provider_at(&path, "my-gateway", &sample_provider()).unwrap();

        let config = read_minimax_config_at(&path).unwrap();
        assert!(config.config_exists);
        assert!(config.providers.contains_key("my-gateway"));
        assert!(config.managed_models.is_empty());
    }

    #[test]
    fn data_dir_resolution_prefers_custom_then_env_then_default() {
        let home = Path::new("/tmp/home");
        let default_config = ConfigPaths::default();
        assert_eq!(
            resolve_minimax_home(home, &default_config, None),
            home.join(".minimax")
        );
        assert_eq!(
            resolve_minimax_home(home, &default_config, Some(Path::new("/env/data"))),
            PathBuf::from("/env/data")
        );

        let custom = ConfigPaths {
            minimax: Some("/custom/data".to_string()),
            ..ConfigPaths::default()
        };
        assert_eq!(
            resolve_minimax_home(home, &custom, Some(Path::new("/env/data"))),
            PathBuf::from("/custom/data")
        );
    }

    #[test]
    fn status_counts_providers_and_models() {
        let temp = TempDir::new().unwrap();
        let path = write_config(temp.path(), EXISTING);
        save_minimax_provider_at(&path, "my-gateway", &sample_provider()).unwrap();

        let status = get_minimax_config_status_at(&path).unwrap();
        assert!(status.config_exists);
        assert_eq!(status.provider_count, 1);
        assert_eq!(status.model_count, 1);
        assert!(status.has_managed_models);
    }
}
