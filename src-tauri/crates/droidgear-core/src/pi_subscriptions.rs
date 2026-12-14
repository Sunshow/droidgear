//! Pi Coding Agent subscription provider management (`~/.pi/agent/auth.json`).
//!
//! Covers all subscription plans documented in Pi upstream (`docs/subscriptions.md`):
//! - Account sign-in (OAuth): `google-ai-ultra`, `openai`, `openai-codex`,
//!   `github-copilot`, `kimi-coding`, `meta`, `xai`
//! - Plan API key: `opencode-go`, `zai`, `zai-coding-cn`, `qwen-token-plan*`,
//!   `xiaomi-token-plan*` (plus `kimi-coding` dual-mode)
//!
//! OAuth sign-in, token refresh (`pi auth check`), and logout (`pi auth logout`)
//! delegate to the user's installed `pi` CLI so DroidGear respects Google's
//! per-app OAuth client approval policy, Pi's `proper-lockfile` locking on
//! `auth.json`, and RFC 9449 DPoP key binding. Status inspection reads
//! `~/.pi/agent/auth.json` directly and never returns raw secrets.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::pi::{
    pi_config_dir_for_home, read_pi_current_config_for_home, resolve_pi_executable,
    PiProviderConfig,
};
use crate::storage;

// ============================================================================
// Constants
// ============================================================================

pub const GOOGLE_AI_ULTRA_PROVIDER_ID: &str = "google-ai-ultra";
pub const GOOGLE_AI_ULTRA_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const GOOGLE_AI_ULTRA_API: &str = "google-interactions";
pub const GOOGLE_AI_ULTRA_DEFAULT_MODEL: &str = "gemini-4-hydrogen";
pub const GOOGLE_AI_ULTRA_MIN_PI_VERSION: (u64, u64, u64) = (1, 9, 0);
pub const GOOGLE_AI_ULTRA_TERMS_URL: &str =
    "https://ai.google.dev/gemini-api/terms#unpaid-services";
pub const GOOGLE_AI_ULTRA_GUIDE_URL: &str = "https://ai.dev/connect";

/// Upstream `DEFAULT_OAUTH_MINIMUM_VALIDITY_MS` (5 minutes before `expires`).
const OAUTH_REFRESH_WINDOW_MS: i64 = 5 * 60 * 1000;

const CLI_PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const CLI_CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const CLI_LOGOUT_TIMEOUT: Duration = Duration::from_secs(15);
const CLI_LIST_MODELS_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_OUTPUT_CHARS: usize = 300;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PiSubscriptionAuthKind {
    Oauth,
    ApiKey,
    OauthOrApiKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PiSubscriptionLoginFlow {
    Browser,
    BrowserOrDeviceCode,
    DeviceCode,
    ApiKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PiSubscriptionAuthState {
    NotConfigured,
    ConnectedOauth,
    OauthAccessExpired,
    ConnectedApiKey,
    ConnectedEnv,
    Malformed,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiCliStatus {
    pub installed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub supports_google_ai_ultra: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiSubscriptionCatalogItem {
    pub provider_id: String,
    pub family_id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_label: Option<String>,
    pub auth_kind: PiSubscriptionAuthKind,
    pub login_flow: PiSubscriptionLoginFlow,
    pub supports_no_browser: bool,
    pub env_vars: Vec<String>,
    pub default_model: String,
    pub builtin_models: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_pi_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_prefix_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_hint_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiSubscriptionStatusItem {
    pub provider_id: String,
    pub state: PiSubscriptionAuthState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_env_var: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_expires_at: Option<i64>,
    pub has_refresh_token: bool,
    pub has_dpop_key: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_models_count: Option<u32>,
    pub available_models: Vec<String>,
    pub live_overlay_configured: bool,
    pub cli_supported: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiSubscriptionsStatus {
    pub auth_path: String,
    pub auth_exists: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_parse_error: Option<String>,
    pub cli: PiCliStatus,
    pub catalog: Vec<PiSubscriptionCatalogItem>,
    pub items: Vec<PiSubscriptionStatusItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiSubscriptionCheckResult {
    pub provider_id: String,
    /// `"ready"` | `"not_ready"` | `"invalid"`
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PiSubscriptionLoginPlan {
    pub provider_id: String,
    pub program: String,
    pub args: Vec<String>,
    pub command: String,
    pub env: HashMap<String, String>,
}

/// Internal static spec for one upstream Pi subscription provider.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SubscriptionSpec {
    pub provider_id: &'static str,
    pub family_id: &'static str,
    pub name: &'static str,
    pub variant_label: Option<&'static str>,
    pub auth_kind: PiSubscriptionAuthKind,
    pub login_flow: PiSubscriptionLoginFlow,
    pub supports_no_browser: bool,
    pub env_vars: &'static [&'static str],
    pub default_model: &'static str,
    pub builtin_models: &'static [&'static str],
    pub min_pi_version: Option<(u64, u64, u64)>,
    pub key_prefix_hint: Option<&'static str>,
    pub guide_url: Option<&'static str>,
    pub terms_url: Option<&'static str>,
    pub expiry_hint_key: Option<&'static str>,
    pub default_base_url: Option<&'static str>,
    pub default_api: Option<&'static str>,
}

const GOOGLE_AI_ULTRA_MODEL_IDS: &[&str] = &[
    "gemini-4-hydrogen",
    "gemini-4-neon",
    "gemini-4-carbon",
    "gemini-3.5-flash-lite",
];

const SUBSCRIPTION_SPECS: &[SubscriptionSpec] = &[
    // Account sign-in (OAuth) subscriptions
    SubscriptionSpec {
        provider_id: GOOGLE_AI_ULTRA_PROVIDER_ID,
        family_id: "google-ai-ultra",
        name: "Google AI Ultra plan",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::Browser,
        supports_no_browser: true,
        env_vars: &[],
        default_model: GOOGLE_AI_ULTRA_DEFAULT_MODEL,
        builtin_models: GOOGLE_AI_ULTRA_MODEL_IDS,
        min_pi_version: Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION),
        key_prefix_hint: None,
        guide_url: Some(GOOGLE_AI_ULTRA_GUIDE_URL),
        terms_url: Some(GOOGLE_AI_ULTRA_TERMS_URL),
        expiry_hint_key: Some("sevenDays"),
        default_base_url: Some(GOOGLE_AI_ULTRA_BASE_URL),
        default_api: Some(GOOGLE_AI_ULTRA_API),
    },
    SubscriptionSpec {
        provider_id: "openai-codex",
        family_id: "chatgpt",
        name: "ChatGPT plan (Codex)",
        variant_label: Some("Codex"),
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::BrowserOrDeviceCode,
        supports_no_browser: true,
        env_vars: &[],
        default_model: "gpt-6.2-sol",
        builtin_models: &["gpt-6.2-sol"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: Some(
            "https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan",
        ),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://chatgpt.com/backend-api"),
        default_api: Some("openai-codex-responses"),
    },
    SubscriptionSpec {
        provider_id: "openai",
        family_id: "chatgpt",
        name: "ChatGPT plan (OpenAI)",
        variant_label: Some("OpenAI API"),
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::Browser,
        supports_no_browser: true,
        env_vars: &["OPENAI_API_KEY"],
        default_model: "gpt-6.2-sol",
        builtin_models: &["gpt-6.2-sol"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://api.openai.com/v1"),
        default_api: Some("openai-responses"),
    },
    SubscriptionSpec {
        provider_id: "github-copilot",
        family_id: "github-copilot",
        name: "GitHub Copilot",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::DeviceCode,
        supports_no_browser: true,
        env_vars: &["COPILOT_GITHUB_TOKEN"],
        default_model: "gpt-6.1-sol",
        builtin_models: &["gpt-6.1-sol"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://api.individual.githubcopilot.com"),
        default_api: Some("openai-responses"),
    },
    SubscriptionSpec {
        provider_id: "kimi-coding",
        family_id: "kimi-coding",
        name: "Kimi Code",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::OauthOrApiKey,
        login_flow: PiSubscriptionLoginFlow::DeviceCode,
        supports_no_browser: true,
        env_vars: &["KIMI_API_KEY"],
        default_model: "kimi-for-coding",
        builtin_models: &["kimi-for-coding"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://api.kimi.com/coding/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "meta",
        family_id: "meta",
        name: "Meta Muse",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::DeviceCode,
        supports_no_browser: true,
        env_vars: &["META_API_KEY"],
        default_model: "muse-spark-1.3",
        builtin_models: &["muse-spark-1.3"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: Some("noAutoRefresh"),
        default_base_url: Some("https://api.meta.ai/v1"),
        default_api: Some("openai-responses"),
    },
    SubscriptionSpec {
        provider_id: "xai",
        family_id: "xai",
        name: "SuperGrok / X Premium",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::Oauth,
        login_flow: PiSubscriptionLoginFlow::DeviceCode,
        supports_no_browser: true,
        env_vars: &["XAI_API_KEY"],
        default_model: "grok-4.7",
        builtin_models: &["grok-4.7"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://api.x.ai/v1"),
        default_api: Some("openai-responses"),
    },
    // Plan API key subscriptions
    SubscriptionSpec {
        provider_id: "opencode-go",
        family_id: "opencode-go",
        name: "OpenCode Go",
        variant_label: None,
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["OPENCODE_API_KEY"],
        default_model: "kimi-k3.1-pro",
        builtin_models: &["kimi-k3.1-pro"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: Some("https://opencode.ai"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: None,
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "zai",
        family_id: "zai",
        name: "Z.AI GLM Coding Plan",
        variant_label: Some("Global"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["ZAI_API_KEY"],
        default_model: "glm-5.3",
        builtin_models: &["glm-5.3"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://api.z.ai/api/coding/paas/v4"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "zai-coding-cn",
        family_id: "zai",
        name: "Z.AI GLM Coding Plan",
        variant_label: Some("China"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["ZAI_CODING_CN_API_KEY"],
        default_model: "glm-5.3",
        builtin_models: &["glm-5.3"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://open.bigmodel.cn/api/coding/paas/v4"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "qwen-token-plan",
        family_id: "qwen-token-plan",
        name: "Qwen Token Plan",
        variant_label: Some("Team (Global)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["QWEN_TOKEN_PLAN_TEAM_API_KEY", "QWEN_TOKEN_PLAN_API_KEY"],
        default_model: "qwen3.8-max",
        builtin_models: &["qwen3.8-max"],
        min_pi_version: None,
        key_prefix_hint: Some("sk-sp-"),
        guide_url: Some("https://docs.qwencloud.com/token-plan/overview"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan.maas.qwencloudapi.com/compatible-mode/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "qwen-token-plan-cn",
        family_id: "qwen-token-plan",
        name: "Qwen Token Plan",
        variant_label: Some("Team (China)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &[
            "QWEN_TOKEN_PLAN_TEAM_CN_API_KEY",
            "QWEN_TOKEN_PLAN_CN_API_KEY",
        ],
        default_model: "qwen3.8-max",
        builtin_models: &["qwen3.8-max"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan.maas.qianwenaiapi.com/compatible-mode/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "qwen-token-plan-individual",
        family_id: "qwen-token-plan",
        name: "Qwen Token Plan",
        variant_label: Some("Personal (Global)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &[
            "QWEN_TOKEN_PLAN_INDIVIDUAL_API_KEY",
            "QWEN_TOKEN_PLAN_API_KEY",
        ],
        default_model: "qwen3.8-max",
        builtin_models: &["qwen3.8-max"],
        min_pi_version: None,
        key_prefix_hint: Some("sk-sp-"),
        guide_url: Some("https://docs.qwencloud.com/token-plan/overview"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan.maas.qwencloudapi.com/compatible-mode/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "qwen-token-plan-individual-cn",
        family_id: "qwen-token-plan",
        name: "Qwen Token Plan",
        variant_label: Some("Personal (China)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &[
            "QWEN_TOKEN_PLAN_INDIVIDUAL_CN_API_KEY",
            "QWEN_TOKEN_PLAN_CN_API_KEY",
        ],
        default_model: "qwen3.8-max",
        builtin_models: &["qwen3.8-max"],
        min_pi_version: None,
        key_prefix_hint: None,
        guide_url: None,
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan.maas.qianwenaiapi.com/compatible-mode/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "xiaomi-token-plan-ams",
        family_id: "xiaomi-token-plan",
        name: "Xiaomi MiMo Token Plan",
        variant_label: Some("Europe (AMS)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["XIAOMI_TOKEN_PLAN_AMS_API_KEY"],
        default_model: "mimo-v2.6-pro",
        builtin_models: &["mimo-v2.6-pro"],
        min_pi_version: None,
        key_prefix_hint: Some("tp- / ttp-"),
        guide_url: Some("https://platform.xiaomimimo.com/#/console/plan-manage"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan-ams.xiaomimimo.com/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "xiaomi-token-plan-sgp",
        family_id: "xiaomi-token-plan",
        name: "Xiaomi MiMo Token Plan",
        variant_label: Some("Singapore (SGP)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["XIAOMI_TOKEN_PLAN_SGP_API_KEY"],
        default_model: "mimo-v2.6-pro",
        builtin_models: &["mimo-v2.6-pro"],
        min_pi_version: None,
        key_prefix_hint: Some("tp- / ttp-"),
        guide_url: Some("https://platform.xiaomimimo.com/#/console/plan-manage"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan-sgp.xiaomimimo.com/v1"),
        default_api: Some("openai-completions"),
    },
    SubscriptionSpec {
        provider_id: "xiaomi-token-plan-cn",
        family_id: "xiaomi-token-plan",
        name: "Xiaomi MiMo Token Plan",
        variant_label: Some("China (CN)"),
        auth_kind: PiSubscriptionAuthKind::ApiKey,
        login_flow: PiSubscriptionLoginFlow::ApiKey,
        supports_no_browser: false,
        env_vars: &["XIAOMI_TOKEN_PLAN_CN_API_KEY"],
        default_model: "mimo-v2.6-pro",
        builtin_models: &["mimo-v2.6-pro"],
        min_pi_version: None,
        key_prefix_hint: Some("tp- / ttp-"),
        guide_url: Some("https://platform.xiaomimimo.com/#/console/plan-manage"),
        terms_url: None,
        expiry_hint_key: None,
        default_base_url: Some("https://token-plan-cn.xiaomimimo.com/v1"),
        default_api: Some("openai-completions"),
    },
];

// ============================================================================
// Catalog & Metadata Helpers
// ============================================================================

pub(crate) fn find_subscription_spec(provider_id: &str) -> Option<&'static SubscriptionSpec> {
    SUBSCRIPTION_SPECS
        .iter()
        .find(|spec| spec.provider_id == provider_id)
}

pub fn is_pi_subscription_provider(provider_id: &str) -> bool {
    find_subscription_spec(provider_id).is_some()
}

pub fn is_pi_oauth_subscription_provider(provider_id: &str) -> bool {
    find_subscription_spec(provider_id).is_some_and(|spec| {
        matches!(
            spec.auth_kind,
            PiSubscriptionAuthKind::Oauth | PiSubscriptionAuthKind::OauthOrApiKey
        )
    })
}

pub fn subscription_default_model(provider_id: &str) -> Option<&'static str> {
    find_subscription_spec(provider_id).map(|spec| spec.default_model)
}

pub(crate) fn all_subscription_specs() -> &'static [SubscriptionSpec] {
    SUBSCRIPTION_SPECS
}

/// Exact upstream thinking level maps for `google-ai-ultra` built-in models
/// (from `@earendil-works/pi-ai/dist/providers/data/google-ai-ultra.json`).
pub(crate) fn google_ai_ultra_thinking_level_map(
    model_id: &str,
) -> Option<HashMap<String, Option<String>>> {
    let entries: &[(&str, Option<&str>)] = match model_id {
        "gemini-4-hydrogen" | "gemini-4-neon" => &[
            ("off", None),
            ("minimal", None),
            ("low", Some("low")),
            ("medium", Some("medium")),
            ("high", Some("high")),
            ("xhigh", Some("xhigh")),
            ("max", None),
        ],
        "gemini-4-carbon" => &[
            ("off", None),
            ("minimal", None),
            ("low", Some("low")),
            ("medium", Some("medium")),
            ("high", Some("high")),
            ("xhigh", None),
            ("max", None),
        ],
        "gemini-3.5-flash-lite" => &[
            ("off", None),
            ("minimal", Some("minimal")),
            ("low", Some("low")),
            ("medium", Some("medium")),
            ("high", Some("high")),
            ("xhigh", None),
            ("max", None),
        ],
        _ => return None,
    };

    Some(
        entries
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.map(str::to_string)))
            .collect(),
    )
}

/// Lowest thinking level supported by a `google-ai-ultra` model for fast one-shot tests.
pub(crate) fn pi_test_thinking_level(provider_id: &str, model_id: &str) -> &'static str {
    if provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID {
        match model_id {
            "gemini-3.5-flash-lite" => "minimal",
            _ => "low",
        }
    } else {
        "off"
    }
}

pub fn subscription_catalog() -> Vec<PiSubscriptionCatalogItem> {
    SUBSCRIPTION_SPECS
        .iter()
        .map(|spec| PiSubscriptionCatalogItem {
            provider_id: spec.provider_id.to_string(),
            family_id: spec.family_id.to_string(),
            name: spec.name.to_string(),
            variant_label: spec.variant_label.map(str::to_string),
            auth_kind: spec.auth_kind,
            login_flow: spec.login_flow,
            supports_no_browser: spec.supports_no_browser,
            env_vars: spec.env_vars.iter().map(|v| (*v).to_string()).collect(),
            default_model: spec.default_model.to_string(),
            builtin_models: spec
                .builtin_models
                .iter()
                .map(|m| (*m).to_string())
                .collect(),
            min_pi_version: spec
                .min_pi_version
                .map(|(maj, min, pat)| format!("{maj}.{min}.{pat}")),
            key_prefix_hint: spec.key_prefix_hint.map(str::to_string),
            guide_url: spec.guide_url.map(str::to_string),
            terms_url: spec.terms_url.map(str::to_string),
            expiry_hint_key: spec.expiry_hint_key.map(str::to_string),
        })
        .collect()
}

/// Build a safe `models.json` overlay preset for a subscription provider.
///
/// Leaves `models` empty (so Pi keeps its built-in subscription models) and
/// avoids setting `apiKey`, `oauth`, or `authHeader: true`.
pub fn pi_subscription_overlay_preset(provider_id: &str) -> Result<PiProviderConfig, String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    Ok(PiProviderConfig {
        base_url: spec.default_base_url.map(str::to_string),
        api: spec.default_api.map(str::to_string),
        ..Default::default()
    })
}

/// Validate provider settings against Pi `models.json` schema and composer constraints.
pub fn validate_pi_provider_for_models_json(
    provider_id: &str,
    config: &PiProviderConfig,
) -> Result<(), String> {
    if let Some(oauth) = config
        .oauth
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        if oauth != "radius" {
            return Err(format!(
                "Provider \"{provider_id}\": Pi models.json only allows oauth = \"radius\" (got \"{oauth}\"). Subscription providers authenticate through auth.json instead."
            ));
        }
        if provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID {
            return Err(
                "Provider \"google-ai-ultra\" authenticates via Google OAuth in auth.json and cannot set oauth = \"radius\"."
                    .to_string(),
            );
        }
    }

    if provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID && config.auth_header == Some(true) {
        return Err(
            "Provider \"google-ai-ultra\" cannot enable authHeader: Pi already sends the OAuth Bearer header and authHeader requires an API key."
                .to_string(),
        );
    }

    Ok(())
}

/// Whether `config` has at least one field accepted by Pi's `applyModelsJson`.
pub(crate) fn has_models_json_overlay_fields(config: &PiProviderConfig) -> bool {
    let has_base_url = config
        .base_url
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty());
    let has_api_key = config
        .api_key
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty());
    let has_oauth = config
        .oauth
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty());
    let has_headers = config.headers.as_ref().is_some_and(|h| !h.is_empty());
    let has_overrides = config
        .model_overrides
        .as_ref()
        .is_some_and(|m| !m.is_empty());
    let has_models = config.models.iter().any(|m| !m.id.trim().is_empty());

    has_base_url
        || has_api_key
        || has_oauth
        || has_headers
        || has_overrides
        || has_models
        || config.compat.is_some()
        || config.auth_header.is_some()
}

// ============================================================================
// Path & Semver Helpers
// ============================================================================

/// `~/.pi/agent/auth.json` (respects DroidGear custom Pi path).
pub fn pi_auth_path_for_home(home_dir: &Path) -> Result<PathBuf, String> {
    Ok(pi_config_dir_for_home(home_dir)?.join("auth.json"))
}

fn system_home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string())
}

pub(crate) fn parse_semver_triplet(raw: &str) -> Option<(u64, u64, u64)> {
    for token in raw.split_whitespace() {
        let trimmed = token.trim_start_matches(['v', 'V']);
        let core = trimmed.split(['-', '+']).next().unwrap_or("");
        let mut parts = core.split('.');
        let Some(major) = parts.next().and_then(|p| p.parse::<u64>().ok()) else {
            continue;
        };
        let Some(minor) = parts.next().and_then(|p| p.parse::<u64>().ok()) else {
            continue;
        };
        let patch = parts
            .next()
            .and_then(|p| p.parse::<u64>().ok())
            .unwrap_or(0);
        return Some((major, minor, patch));
    }
    None
}

fn version_meets_minimum(version: Option<&str>, minimum: Option<(u64, u64, u64)>) -> bool {
    let Some(min) = minimum else {
        return true;
    };
    let Some(ver) = version.and_then(parse_semver_triplet) else {
        return false;
    };
    ver >= min
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn truncate_line(text: &str) -> String {
    text.trim().chars().take(MAX_OUTPUT_CHARS).collect()
}

fn first_non_empty_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(truncate_line)
}

// ============================================================================
// Subprocess Helpers
// ============================================================================

fn run_command_with_timeout(
    mut command: Command,
    timeout: Duration,
    label: &str,
) -> Result<(bool, Option<i32>, String, String), String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|e| format!("Failed to start {label}: {e}"))?;

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{label} timed out after {}s", timeout.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Failed waiting for {label}: {e}"));
            }
        }
    };

    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    Ok((status.success(), status.code(), stdout, stderr))
}

/// Probe the installed Pi CLI (`pi --version`).
pub fn detect_pi_cli() -> PiCliStatus {
    let program = match resolve_pi_executable() {
        Ok(path) => path,
        Err(error) => {
            return PiCliStatus {
                installed: false,
                program: None,
                version: None,
                supports_google_ai_ultra: false,
                error: Some(error),
            };
        }
    };
    detect_pi_cli_at(&program)
}

pub(crate) fn detect_pi_cli_at(program: &Path) -> PiCliStatus {
    let mut command = Command::new(program);
    command.arg("--version");
    command.env("PI_SKIP_VERSION_CHECK", "1");
    command.env("PI_TELEMETRY", "0");

    match run_command_with_timeout(command, CLI_PROBE_TIMEOUT, "pi --version") {
        Ok((true, _, stdout, stderr)) => {
            let version = first_non_empty_line(&stdout).or_else(|| first_non_empty_line(&stderr));
            let supports_google_ai_ultra =
                version_meets_minimum(version.as_deref(), Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION));
            PiCliStatus {
                installed: true,
                program: Some(program.to_string_lossy().to_string()),
                version,
                supports_google_ai_ultra,
                error: None,
            }
        }
        Ok((false, _, stdout, stderr)) => {
            let detail = first_non_empty_line(&stderr)
                .or_else(|| first_non_empty_line(&stdout))
                .unwrap_or_else(|| "pi --version failed".to_string());
            PiCliStatus {
                installed: false,
                program: Some(program.to_string_lossy().to_string()),
                version: None,
                supports_google_ai_ultra: false,
                error: Some(detail),
            }
        }
        Err(error) => PiCliStatus {
            installed: false,
            program: Some(program.to_string_lossy().to_string()),
            version: None,
            supports_google_ai_ultra: false,
            error: Some(error),
        },
    }
}

// ============================================================================
// auth.json Parsing (Non-secret Metadata Only)
// ============================================================================

fn read_auth_json_object(auth_path: &Path) -> Result<Option<Map<String, Value>>, String> {
    match std::fs::read_to_string(auth_path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Failed to read Pi auth.json: {e}")),
        Ok(raw) => {
            let stripped = strip_bom(&raw);
            if stripped.trim().is_empty() {
                return Ok(Some(Map::new()));
            }
            let parsed: Value =
                serde_json::from_str(stripped).map_err(|e| format!("Invalid Pi auth.json: {e}"))?;
            let obj = parsed
                .as_object()
                .cloned()
                .ok_or_else(|| "Invalid Pi auth.json: expected a JSON object".to_string())?;
            Ok(Some(obj))
        }
    }
}

fn has_valid_dpop_key(entry: &Map<String, Value>) -> bool {
    let Some(key) = entry.get("dpopKey").and_then(Value::as_object) else {
        return false;
    };
    ["kty", "crv", "x", "y", "d"].iter().all(|field| {
        key.get(*field)
            .and_then(Value::as_str)
            .is_some_and(|v| !v.is_empty())
    })
}

fn read_models_store_model_ids(home_dir: &Path) -> HashMap<String, Vec<String>> {
    let Ok(dir) = pi_config_dir_for_home(home_dir) else {
        return HashMap::new();
    };
    let Ok(text) = std::fs::read_to_string(dir.join("models-store.json")) else {
        return HashMap::new();
    };
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(strip_bom(&text)) else {
        return HashMap::new();
    };

    let mut out = HashMap::new();
    for (provider_id, entry) in root {
        let Some(list) = entry.get("models").and_then(Value::as_array) else {
            continue;
        };
        let mut ids: Vec<String> = list
            .iter()
            .filter_map(|model| model.get("id").and_then(Value::as_str))
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .collect();
        ids.sort();
        ids.dedup();
        if !ids.is_empty() {
            out.insert(provider_id, ids);
        }
    }
    out
}

fn inspect_subscription_entry(
    spec: &SubscriptionSpec,
    auth_map: Option<&Map<String, Value>>,
    stored_models: Option<&Vec<String>>,
    live_overlay_configured: bool,
    cli: &PiCliStatus,
    now_ms: i64,
) -> PiSubscriptionStatusItem {
    let cli_supported =
        !cli.installed || version_meets_minimum(cli.version.as_deref(), spec.min_pi_version);

    let active_env_var = spec
        .env_vars
        .iter()
        .find(|var| {
            std::env::var(var)
                .ok()
                .is_some_and(|val| !val.trim().is_empty())
        })
        .map(|v| (*v).to_string());

    let mut available_models: Vec<String> = Vec::new();
    if let Some(cached) = stored_models {
        for id in cached {
            if !available_models.contains(id) {
                available_models.push(id.clone());
            }
        }
    }
    for builtin in spec.builtin_models {
        let id = (*builtin).to_string();
        if !available_models.contains(&id) {
            available_models.push(id);
        }
    }

    let Some(raw_entry) = auth_map.and_then(|map| map.get(spec.provider_id)) else {
        let state = if active_env_var.is_some() {
            PiSubscriptionAuthState::ConnectedEnv
        } else {
            PiSubscriptionAuthState::NotConfigured
        };
        return PiSubscriptionStatusItem {
            provider_id: spec.provider_id.to_string(),
            state,
            stored_type: None,
            active_env_var,
            access_expires_at: None,
            has_refresh_token: false,
            has_dpop_key: false,
            account_models_count: None,
            available_models,
            live_overlay_configured,
            cli_supported,
            error: None,
        };
    };

    let Some(entry) = raw_entry.as_object() else {
        return PiSubscriptionStatusItem {
            provider_id: spec.provider_id.to_string(),
            state: PiSubscriptionAuthState::Malformed,
            stored_type: None,
            active_env_var,
            access_expires_at: None,
            has_refresh_token: false,
            has_dpop_key: false,
            account_models_count: None,
            available_models,
            live_overlay_configured,
            cli_supported,
            error: Some("Credential entry in auth.json is not an object".to_string()),
        };
    };

    let cred_type = entry
        .get("type")
        .and_then(Value::as_str)
        .map(str::to_string);

    match cred_type.as_deref() {
        Some("oauth") => {
            let access_ok = entry
                .get("access")
                .and_then(Value::as_str)
                .is_some_and(|v| !v.is_empty());
            let refresh_ok = entry
                .get("refresh")
                .and_then(Value::as_str)
                .is_some_and(|v| !v.is_empty());
            let expires = entry.get("expires").and_then(|v| {
                v.as_i64()
                    .or_else(|| v.as_f64().filter(|f| f.is_finite()).map(|f| f as i64))
            });
            let dpop_ok = has_valid_dpop_key(entry);
            let account_models = entry
                .get("availableModelIds")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                });
            let account_models_count = account_models.as_ref().map(|m| m.len() as u32);
            if let Some(account_ids) = account_models {
                if !account_ids.is_empty() {
                    available_models = account_ids;
                }
            }

            if !access_ok || !refresh_ok || expires.is_none() {
                return PiSubscriptionStatusItem {
                    provider_id: spec.provider_id.to_string(),
                    state: PiSubscriptionAuthState::Malformed,
                    stored_type: cred_type,
                    active_env_var,
                    access_expires_at: expires,
                    has_refresh_token: refresh_ok,
                    has_dpop_key: dpop_ok,
                    account_models_count,
                    available_models,
                    live_overlay_configured,
                    cli_supported,
                    error: Some(
                        "OAuth credential is missing access, refresh, or expires".to_string(),
                    ),
                };
            }

            if spec.provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID && !dpop_ok {
                return PiSubscriptionStatusItem {
                    provider_id: spec.provider_id.to_string(),
                    state: PiSubscriptionAuthState::Malformed,
                    stored_type: cred_type,
                    active_env_var,
                    access_expires_at: expires,
                    has_refresh_token: refresh_ok,
                    has_dpop_key: false,
                    account_models_count,
                    available_models,
                    live_overlay_configured,
                    cli_supported,
                    error: Some(
                        "Google AI Ultra credential is missing its DPoP key; sign in again."
                            .to_string(),
                    ),
                };
            }

            let expires_ms = expires.unwrap_or(0);
            let state = if now_ms + OAUTH_REFRESH_WINDOW_MS >= expires_ms {
                PiSubscriptionAuthState::OauthAccessExpired
            } else {
                PiSubscriptionAuthState::ConnectedOauth
            };

            PiSubscriptionStatusItem {
                provider_id: spec.provider_id.to_string(),
                state,
                stored_type: cred_type,
                active_env_var,
                access_expires_at: Some(expires_ms),
                has_refresh_token: refresh_ok,
                has_dpop_key: dpop_ok,
                account_models_count,
                available_models,
                live_overlay_configured,
                cli_supported,
                error: None,
            }
        }
        Some("api_key") => {
            let key_ok = entry
                .get("key")
                .and_then(Value::as_str)
                .is_some_and(|v| !v.trim().is_empty());
            let (state, error) = if key_ok {
                (PiSubscriptionAuthState::ConnectedApiKey, None)
            } else {
                (
                    PiSubscriptionAuthState::Malformed,
                    Some("Stored API key credential is empty".to_string()),
                )
            };
            PiSubscriptionStatusItem {
                provider_id: spec.provider_id.to_string(),
                state,
                stored_type: cred_type,
                active_env_var,
                access_expires_at: None,
                has_refresh_token: false,
                has_dpop_key: false,
                account_models_count: None,
                available_models,
                live_overlay_configured,
                cli_supported,
                error,
            }
        }
        _ => PiSubscriptionStatusItem {
            provider_id: spec.provider_id.to_string(),
            state: PiSubscriptionAuthState::Malformed,
            stored_type: cred_type,
            active_env_var,
            access_expires_at: None,
            has_refresh_token: false,
            has_dpop_key: false,
            account_models_count: None,
            available_models,
            live_overlay_configured,
            cli_supported,
            error: Some("Unsupported credential type in auth.json".to_string()),
        },
    }
}

/// Read non-secret subscription status for all Pi subscription providers.
pub fn read_pi_subscriptions_status_for_home(
    home_dir: &Path,
) -> Result<PiSubscriptionsStatus, String> {
    let cli = detect_pi_cli();
    read_pi_subscriptions_status_with_cli(home_dir, cli, Utc::now().timestamp_millis())
}

pub(crate) fn read_pi_subscriptions_status_with_cli(
    home_dir: &Path,
    cli: PiCliStatus,
    now_ms: i64,
) -> Result<PiSubscriptionsStatus, String> {
    let auth_path = pi_auth_path_for_home(home_dir)?;
    let auth_exists = auth_path.exists();
    let (auth_map, auth_parse_error) = match read_auth_json_object(&auth_path) {
        Ok(map) => (map, None),
        Err(err) => (None, Some(err)),
    };

    let live_providers = read_pi_current_config_for_home(home_dir)
        .map(|cfg| cfg.providers)
        .unwrap_or_default();
    let cached_models = read_models_store_model_ids(home_dir);

    let items = SUBSCRIPTION_SPECS
        .iter()
        .map(|spec| {
            inspect_subscription_entry(
                spec,
                auth_map.as_ref(),
                cached_models.get(spec.provider_id),
                live_providers.contains_key(spec.provider_id),
                &cli,
                now_ms,
            )
        })
        .collect();

    Ok(PiSubscriptionsStatus {
        auth_path: auth_path.to_string_lossy().to_string(),
        auth_exists,
        auth_parse_error,
        cli,
        catalog: subscription_catalog(),
        items,
    })
}

/// Return IDs of subscription providers that currently have credentials stored in `auth.json`.
pub(crate) fn stored_subscription_provider_ids_for_home(home_dir: &Path) -> Vec<String> {
    let Ok(auth_path) = pi_auth_path_for_home(home_dir) else {
        return Vec::new();
    };
    let Ok(Some(map)) = read_auth_json_object(&auth_path) else {
        return Vec::new();
    };
    SUBSCRIPTION_SPECS
        .iter()
        .filter(|spec| map.contains_key(spec.provider_id))
        .map(|spec| spec.provider_id.to_string())
        .collect()
}

// ============================================================================
// Login Plan, API Key Save, Auth Check, Model Listing, Logout
// ============================================================================

#[cfg(not(target_os = "windows"))]
fn quote_shell_arg(value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '~'))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', r"'\''"))
    }
}

#[cfg(target_os = "windows")]
fn quote_shell_arg(value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '\\' | ':'))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "''"))
    }
}

fn build_login_args(
    spec: &SubscriptionSpec,
    use_api_key: bool,
    no_browser: bool,
) -> Result<Vec<String>, String> {
    if use_api_key && spec.auth_kind == PiSubscriptionAuthKind::Oauth {
        return Err(format!(
            "{} only supports account sign-in (OAuth), not API key login.",
            spec.name
        ));
    }

    let mut args = vec![
        "auth".to_string(),
        "login".to_string(),
        spec.provider_id.to_string(),
    ];
    if use_api_key {
        args.push("--api-key".to_string());
    } else if no_browser && spec.supports_no_browser {
        args.push("--no-browser".to_string());
    }
    Ok(args)
}

/// Build the command + environment needed to launch `pi auth login <provider>`
/// in an interactive terminal (in-app PTY, external terminal, or TUI).
pub fn pi_subscription_login_plan_for_home(
    home_dir: &Path,
    provider_id: &str,
    use_api_key: bool,
    no_browser: bool,
) -> Result<PiSubscriptionLoginPlan, String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    let args = build_login_args(spec, use_api_key, no_browser)?;
    let pi_dir = pi_config_dir_for_home(home_dir)?;

    let program = resolve_pi_executable()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "pi".to_string());

    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(quote_shell_arg(&program));
    parts.extend(args.iter().map(|a| quote_shell_arg(a)));

    let mut env = HashMap::new();
    env.insert(
        "PI_CODING_AGENT_DIR".to_string(),
        pi_dir.to_string_lossy().to_string(),
    );

    Ok(PiSubscriptionLoginPlan {
        provider_id: spec.provider_id.to_string(),
        program,
        args,
        command: parts.join(" "),
        env,
    })
}

/// Execute `pi auth login <provider>` interactively on the current TTY (for TUI).
pub fn run_pi_subscription_login_interactive_for_home(
    home_dir: &Path,
    provider_id: &str,
    use_api_key: bool,
    no_browser: bool,
) -> Result<(), String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    let program = resolve_pi_executable()?;
    if let Some(min_version) = spec.min_pi_version {
        let cli = detect_pi_cli_at(&program);
        if !version_meets_minimum(cli.version.as_deref(), Some(min_version)) {
            return Err(format!(
                "{} requires Pi CLI >= {}.{}.{} (detected: {})",
                spec.name,
                min_version.0,
                min_version.1,
                min_version.2,
                cli.version.as_deref().unwrap_or("unknown")
            ));
        }
    }

    let args = build_login_args(spec, use_api_key, no_browser)?;
    let pi_dir = pi_config_dir_for_home(home_dir)?;

    let status = Command::new(&program)
        .args(&args)
        .env("PI_CODING_AGENT_DIR", &pi_dir)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to run Pi login: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "Pi login for {} exited with status {}",
            spec.name,
            status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ))
    }
}

/// Save a plan API key directly into `~/.pi/agent/auth.json` (mode `0600`).
///
/// Only allowed for subscriptions that support API key authentication.
pub fn save_pi_subscription_api_key_for_home(
    home_dir: &Path,
    provider_id: &str,
    api_key: &str,
) -> Result<(), String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    if spec.auth_kind == PiSubscriptionAuthKind::Oauth {
        return Err(format!(
            "{} uses account OAuth sign-in and does not accept an API key.",
            spec.name
        ));
    }
    let key = api_key.trim();
    if key.is_empty() {
        return Err("API key cannot be empty".to_string());
    }

    let auth_path = pi_auth_path_for_home(home_dir)?;
    let mut root = read_auth_json_object(&auth_path)?.unwrap_or_default();
    let mut entry = Map::new();
    entry.insert("type".to_string(), Value::String("api_key".to_string()));
    entry.insert("key".to_string(), Value::String(key.to_string()));
    root.insert(spec.provider_id.to_string(), Value::Object(entry));

    let mut json = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("Failed to serialize Pi auth.json: {e}"))?;
    json.push('\n');
    storage::atomic_write_private(&auth_path, json.as_bytes())
}

/// Run `pi auth check --provider <id> --json` against the real Pi agent dir.
///
/// Refreshes expired OAuth credentials under Pi's own file lock and reports
/// the authoritative readiness status.
pub fn check_pi_subscription_auth_for_home(
    home_dir: &Path,
    provider_id: &str,
) -> Result<PiSubscriptionCheckResult, String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    let program = resolve_pi_executable()?;
    check_pi_subscription_auth_with_program(&program, home_dir, spec)
}

pub(crate) fn check_pi_subscription_auth_with_program(
    program: &Path,
    home_dir: &Path,
    spec: &SubscriptionSpec,
) -> Result<PiSubscriptionCheckResult, String> {
    let pi_dir = pi_config_dir_for_home(home_dir)?;
    let mut command = Command::new(program);
    command
        .args(["auth", "check", "--provider", spec.provider_id, "--json"])
        .env("PI_CODING_AGENT_DIR", &pi_dir)
        .env("PI_SKIP_VERSION_CHECK", "1")
        .env("PI_TELEMETRY", "0");

    let (_, _, stdout, stderr) =
        run_command_with_timeout(command, CLI_CHECK_TIMEOUT, "pi auth check")?;

    parse_auth_check_output(spec, &stdout, &stderr)
}

pub(crate) fn parse_auth_check_output(
    spec: &SubscriptionSpec,
    stdout: &str,
    stderr: &str,
) -> Result<PiSubscriptionCheckResult, String> {
    let trimmed = stdout.trim();
    if let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(trimmed) {
        let status = obj
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("invalid")
            .to_string();
        let auth_type = obj
            .get("authType")
            .and_then(Value::as_str)
            .map(str::to_string);
        let reason = obj
            .get("reason")
            .and_then(Value::as_str)
            .map(str::to_string);

        let message = match (status.as_str(), reason.as_deref()) {
            ("ready", Some("oauth")) => format!("{} is connected (OAuth).", spec.name),
            ("ready", Some("api_key")) => format!("{} is ready (API key).", spec.name),
            ("ready", _) => format!("{} is ready.", spec.name),
            ("not_ready", Some("provider_not_found")) => {
                if let Some((maj, min, pat)) = spec.min_pi_version {
                    format!(
                        "Installed Pi CLI does not recognize {}. Upgrade Pi to >= {maj}.{min}.{pat}.",
                        spec.provider_id
                    )
                } else {
                    format!(
                        "Installed Pi CLI does not recognize provider {}.",
                        spec.provider_id
                    )
                }
            }
            ("not_ready", Some("credentials_not_configured")) => {
                format!("{} is not configured yet.", spec.name)
            }
            ("invalid", _) => {
                if spec.provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID {
                    "Google AI Ultra sign-in is expired or invalid (Google ends sign-in after 7 days), or models.json has an error. Sign in again.".to_string()
                } else {
                    format!(
                        "{} credentials are expired or invalid. Sign in again.",
                        spec.name
                    )
                }
            }
            _ => format!("{} status: {status}", spec.name),
        };

        return Ok(PiSubscriptionCheckResult {
            provider_id: spec.provider_id.to_string(),
            status,
            auth_type,
            reason,
            message,
        });
    }

    let err_line = first_non_empty_line(stderr)
        .or_else(|| first_non_empty_line(stdout))
        .unwrap_or_else(|| "Unexpected output from pi auth check".to_string());
    Err(err_line)
}

/// Remove stored credentials for a subscription provider.
///
/// Prefers `pi auth logout <id>` so Pi's `proper-lockfile` locking is honored,
/// and falls back to an atomic private `auth.json` edit if `pi` CLI is unavailable.
pub fn logout_pi_subscription_for_home(home_dir: &Path, provider_id: &str) -> Result<(), String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;
    let pi_dir = pi_config_dir_for_home(home_dir)?;

    if let Ok(program) = resolve_pi_executable() {
        let mut command = Command::new(&program);
        command
            .args(["auth", "logout", spec.provider_id])
            .env("PI_CODING_AGENT_DIR", &pi_dir)
            .env("PI_SKIP_VERSION_CHECK", "1")
            .env("PI_TELEMETRY", "0");

        if let Ok((true, _, _, _)) =
            run_command_with_timeout(command, CLI_LOGOUT_TIMEOUT, "pi auth logout")
        {
            return Ok(());
        }
    }

    remove_auth_entry_locally(home_dir, spec.provider_id)
}

pub(crate) fn remove_auth_entry_locally(home_dir: &Path, provider_id: &str) -> Result<(), String> {
    let auth_path = pi_auth_path_for_home(home_dir)?;
    let Some(mut root) = read_auth_json_object(&auth_path)? else {
        return Ok(());
    };
    if root.remove(provider_id).is_none() {
        return Ok(());
    }
    let mut json = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("Failed to serialize Pi auth.json: {e}"))?;
    json.push('\n');
    storage::atomic_write_private(&auth_path, json.as_bytes())
}

/// List available models for a subscription provider via `pi --offline --list-models <id>`,
/// falling back to `models-store.json` and the static built-in list.
pub fn list_pi_subscription_models_for_home(
    home_dir: &Path,
    provider_id: &str,
) -> Result<Vec<String>, String> {
    let spec = find_subscription_spec(provider_id)
        .ok_or_else(|| format!("Unknown Pi subscription provider \"{provider_id}\""))?;

    if let Ok(program) = resolve_pi_executable() {
        if let Ok(models) = list_pi_models_with_program(&program, home_dir, spec.provider_id) {
            if !models.is_empty() {
                return Ok(models);
            }
        }
    }

    let cached = read_models_store_model_ids(home_dir);
    let mut models = cached.get(spec.provider_id).cloned().unwrap_or_default();
    for builtin in spec.builtin_models {
        let id = (*builtin).to_string();
        if !models.contains(&id) {
            models.push(id);
        }
    }
    Ok(models)
}

pub(crate) fn list_pi_models_with_program(
    program: &Path,
    home_dir: &Path,
    provider_id: &str,
) -> Result<Vec<String>, String> {
    let pi_dir = pi_config_dir_for_home(home_dir)?;
    let mut command = Command::new(program);
    command
        .args(["--offline", "--list-models", provider_id])
        .env("PI_CODING_AGENT_DIR", &pi_dir)
        .env("PI_SKIP_VERSION_CHECK", "1")
        .env("PI_TELEMETRY", "0");

    let (success, _, stdout, _) =
        run_command_with_timeout(command, CLI_LIST_MODELS_TIMEOUT, "pi --list-models")?;
    if !success {
        return Ok(Vec::new());
    }
    Ok(parse_list_models_output(&stdout, provider_id))
}

pub(crate) fn parse_list_models_output(stdout: &str, provider_id: &str) -> Vec<String> {
    let mut models = Vec::new();
    for line in stdout.lines() {
        let mut cols = line.split_whitespace();
        let Some(provider) = cols.next() else {
            continue;
        };
        if provider != provider_id {
            continue;
        }
        if let Some(model_id) = cols.next() {
            let id = model_id.trim().to_string();
            if !id.is_empty() && !models.contains(&id) {
                models.push(id);
            }
        }
    }
    models
}

/// Extract a single provider's credential from `~/.pi/agent/auth.json` into an
/// isolated test directory (`0600`) and return secret strings to redact.
///
/// When `auto_refresh` is true and the provider has an expiring OAuth token,
/// runs `pi auth check` against the real Pi agent dir first so any refreshed
/// token / DPoP nonce is persisted under Pi's lock.
pub(crate) fn prepare_isolated_auth_for_provider(
    home_dir: &Path,
    program: &Path,
    provider_id: &str,
    target_dir: &Path,
    auto_refresh: bool,
) -> Result<Vec<String>, String> {
    let auth_path = pi_auth_path_for_home(home_dir)?;
    let Some(mut root) = read_auth_json_object(&auth_path)? else {
        if let Some(spec) = find_subscription_spec(provider_id) {
            if spec.auth_kind == PiSubscriptionAuthKind::Oauth {
                return Err(format!(
                    "{} is not signed in. Sign in first before testing.",
                    spec.name
                ));
            }
        }
        return Ok(Vec::new());
    };

    if auto_refresh {
        if let Some(spec) = find_subscription_spec(provider_id) {
            let needs_refresh = root
                .get(provider_id)
                .and_then(Value::as_object)
                .is_some_and(|entry| {
                    entry.get("type").and_then(Value::as_str) == Some("oauth")
                        && entry
                            .get("expires")
                            .and_then(Value::as_i64)
                            .is_some_and(|exp| {
                                Utc::now().timestamp_millis() + OAUTH_REFRESH_WINDOW_MS >= exp
                            })
                });
            if needs_refresh {
                let check = check_pi_subscription_auth_with_program(program, home_dir, spec)?;
                if check.status != "ready" {
                    return Err(check.message);
                }
                if let Some(refreshed) = read_auth_json_object(&auth_path)? {
                    root = refreshed;
                }
            }
        }
    }

    let Some(entry) = root.get(provider_id).cloned() else {
        if let Some(spec) = find_subscription_spec(provider_id) {
            if spec.auth_kind == PiSubscriptionAuthKind::Oauth {
                return Err(format!(
                    "{} is not signed in. Sign in first before testing.",
                    spec.name
                ));
            }
        }
        return Ok(Vec::new());
    };

    let mut secrets = Vec::new();
    if let Some(obj) = entry.as_object() {
        for field in ["access", "refresh", "key"] {
            if let Some(val) = obj.get(field).and_then(Value::as_str) {
                if !val.trim().is_empty() {
                    secrets.push(val.to_string());
                }
            }
        }
        if let Some(d) = obj
            .get("dpopKey")
            .and_then(Value::as_object)
            .and_then(|k| k.get("d"))
            .and_then(Value::as_str)
        {
            if !d.trim().is_empty() {
                secrets.push(d.to_string());
            }
        }
    }

    let mut isolated = Map::new();
    isolated.insert(provider_id.to_string(), entry);
    let payload = serde_json::to_vec_pretty(&Value::Object(isolated))
        .map_err(|e| format!("Failed to serialize isolated Pi auth.json: {e}"))?;
    storage::atomic_write_private(&target_dir.join("auth.json"), &payload)?;

    Ok(secrets)
}

// ============================================================================
// System Home Wrappers
// ============================================================================

pub fn read_pi_subscriptions_status() -> Result<PiSubscriptionsStatus, String> {
    read_pi_subscriptions_status_for_home(&system_home_dir()?)
}

pub fn check_pi_subscription_auth(provider_id: &str) -> Result<PiSubscriptionCheckResult, String> {
    check_pi_subscription_auth_for_home(&system_home_dir()?, provider_id)
}

pub fn save_pi_subscription_api_key(provider_id: &str, api_key: &str) -> Result<(), String> {
    save_pi_subscription_api_key_for_home(&system_home_dir()?, provider_id, api_key)
}

pub fn logout_pi_subscription(provider_id: &str) -> Result<(), String> {
    logout_pi_subscription_for_home(&system_home_dir()?, provider_id)
}

pub fn pi_subscription_login_plan(
    provider_id: &str,
    use_api_key: bool,
    no_browser: bool,
) -> Result<PiSubscriptionLoginPlan, String> {
    pi_subscription_login_plan_for_home(&system_home_dir()?, provider_id, use_api_key, no_browser)
}

pub fn list_pi_subscription_models(provider_id: &str) -> Result<Vec<String>, String> {
    list_pi_subscription_models_for_home(&system_home_dir()?, provider_id)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn mock_cli(version: &str) -> PiCliStatus {
        PiCliStatus {
            installed: true,
            program: Some("/usr/local/bin/pi".to_string()),
            version: Some(version.to_string()),
            supports_google_ai_ultra: version_meets_minimum(
                Some(version),
                Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION),
            ),
            error: None,
        }
    }

    #[test]
    fn parse_semver_handles_standard_and_prefixed_versions() {
        assert_eq!(parse_semver_triplet("1.10.0"), Some((1, 10, 0)));
        assert_eq!(parse_semver_triplet("v1.9.0"), Some((1, 9, 0)));
        assert_eq!(parse_semver_triplet("pi 1.8.5-beta.1"), Some((1, 8, 5)));
        assert!(version_meets_minimum(
            Some("1.9.0"),
            Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION)
        ));
        assert!(version_meets_minimum(
            Some("1.10.0"),
            Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION)
        ));
        assert!(!version_meets_minimum(
            Some("1.8.9"),
            Some(GOOGLE_AI_ULTRA_MIN_PI_VERSION)
        ));
    }

    #[test]
    fn read_status_validates_google_ai_ultra_dpop_and_expiry_without_exposing_secrets() {
        let temp = TempDir::new().unwrap();
        let auth_path = pi_auth_path_for_home(temp.path()).unwrap();
        let now_ms = 1_765_000_000_000i64;

        // Valid Google AI Ultra OAuth entry with UTF-8 BOM + another provider
        let raw = format!(
            "\u{feff}{}",
            serde_json::json!({
                "google-ai-ultra": {
                    "type": "oauth",
                    "access": "ya29.super-secret-access",
                    "refresh": "1//super-secret-refresh",
                    "expires": now_ms + 3_600_000,
                    "dpopKey": {
                        "kty": "EC",
                        "crv": "P-256",
                        "x": "abc",
                        "y": "def",
                        "d": "private-dpop-secret"
                    }
                },
                "zai": {
                    "type": "api_key",
                    "key": "zai-secret-key"
                }
            })
        );
        std::fs::write(&auth_path, raw).unwrap();

        let status =
            read_pi_subscriptions_status_with_cli(temp.path(), mock_cli("1.10.0"), now_ms).unwrap();
        let serialized = serde_json::to_string(&status).unwrap();
        assert!(!serialized.contains("super-secret-access"));
        assert!(!serialized.contains("super-secret-refresh"));
        assert!(!serialized.contains("private-dpop-secret"));
        assert!(!serialized.contains("zai-secret-key"));

        let ultra = status
            .items
            .iter()
            .find(|item| item.provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID)
            .unwrap();
        assert_eq!(ultra.state, PiSubscriptionAuthState::ConnectedOauth);
        assert!(ultra.has_dpop_key);
        assert!(ultra.has_refresh_token);
        assert!(ultra.cli_supported);
        assert!(ultra
            .available_models
            .contains(&"gemini-4-hydrogen".to_string()));
        assert!(ultra
            .available_models
            .contains(&"gemini-3.5-flash-lite".to_string()));

        let zai = status
            .items
            .iter()
            .find(|item| item.provider_id == "zai")
            .unwrap();
        assert_eq!(zai.state, PiSubscriptionAuthState::ConnectedApiKey);

        // Expiring within 5 minutes -> OauthAccessExpired
        let expiring = read_pi_subscriptions_status_with_cli(
            temp.path(),
            mock_cli("1.10.0"),
            now_ms + 3_400_000,
        )
        .unwrap();
        let ultra_exp = expiring
            .items
            .iter()
            .find(|item| item.provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID)
            .unwrap();
        assert_eq!(ultra_exp.state, PiSubscriptionAuthState::OauthAccessExpired);
    }

    #[test]
    fn google_ai_ultra_without_dpop_key_is_marked_malformed() {
        let temp = TempDir::new().unwrap();
        let auth_path = pi_auth_path_for_home(temp.path()).unwrap();
        let now_ms = 1_765_000_000_000i64;
        std::fs::write(
            &auth_path,
            serde_json::json!({
                "google-ai-ultra": {
                    "type": "oauth",
                    "access": "tok",
                    "refresh": "ref",
                    "expires": now_ms + 3_600_000
                }
            })
            .to_string(),
        )
        .unwrap();

        let status =
            read_pi_subscriptions_status_with_cli(temp.path(), mock_cli("1.10.0"), now_ms).unwrap();
        let ultra = status
            .items
            .iter()
            .find(|item| item.provider_id == GOOGLE_AI_ULTRA_PROVIDER_ID)
            .unwrap();
        assert_eq!(ultra.state, PiSubscriptionAuthState::Malformed);
        assert!(!ultra.has_dpop_key);
    }

    #[test]
    fn save_api_key_and_local_logout_preserve_other_auth_entries() {
        let temp = TempDir::new().unwrap();
        let auth_path = pi_auth_path_for_home(temp.path()).unwrap();
        std::fs::write(
            &auth_path,
            serde_json::json!({
                "anthropic": { "type": "api_key", "key": "sk-ant-keep" }
            })
            .to_string(),
        )
        .unwrap();

        // Rejects OAuth-only provider
        let err = save_pi_subscription_api_key_for_home(temp.path(), "google-ai-ultra", "nope")
            .unwrap_err();
        assert!(err.contains("OAuth"));

        // Accepts API key subscription & dual-mode kimi-coding
        save_pi_subscription_api_key_for_home(temp.path(), "qwen-token-plan", "sk-sp-test")
            .unwrap();
        save_pi_subscription_api_key_for_home(temp.path(), "kimi-coding", "sk-kimi").unwrap();

        let content: Value =
            serde_json::from_str(&std::fs::read_to_string(&auth_path).unwrap()).unwrap();
        assert_eq!(content["anthropic"]["key"], "sk-ant-keep");
        assert_eq!(content["qwen-token-plan"]["type"], "api_key");
        assert_eq!(content["qwen-token-plan"]["key"], "sk-sp-test");
        assert_eq!(content["kimi-coding"]["key"], "sk-kimi");

        remove_auth_entry_locally(temp.path(), "qwen-token-plan").unwrap();
        let after: Value =
            serde_json::from_str(&std::fs::read_to_string(&auth_path).unwrap()).unwrap();
        assert!(after.get("qwen-token-plan").is_none());
        assert_eq!(after["anthropic"]["key"], "sk-ant-keep");
        assert_eq!(after["kimi-coding"]["key"], "sk-kimi");
    }

    #[test]
    fn validate_overlay_rejects_broken_google_ai_ultra_fields() {
        let bad_auth_header = PiProviderConfig {
            base_url: Some(GOOGLE_AI_ULTRA_BASE_URL.to_string()),
            auth_header: Some(true),
            ..Default::default()
        };
        assert!(validate_pi_provider_for_models_json(
            GOOGLE_AI_ULTRA_PROVIDER_ID,
            &bad_auth_header
        )
        .is_err());

        let bad_oauth = PiProviderConfig {
            base_url: Some(GOOGLE_AI_ULTRA_BASE_URL.to_string()),
            oauth: Some("google-ai-ultra".to_string()),
            ..Default::default()
        };
        assert!(
            validate_pi_provider_for_models_json(GOOGLE_AI_ULTRA_PROVIDER_ID, &bad_oauth).is_err()
        );

        let preset = pi_subscription_overlay_preset(GOOGLE_AI_ULTRA_PROVIDER_ID).unwrap();
        assert!(validate_pi_provider_for_models_json(GOOGLE_AI_ULTRA_PROVIDER_ID, &preset).is_ok());
        assert_eq!(preset.base_url.as_deref(), Some(GOOGLE_AI_ULTRA_BASE_URL));
        assert_eq!(preset.api.as_deref(), Some(GOOGLE_AI_ULTRA_API));
        assert!(preset.api_key.is_none());
        assert!(preset.auth_header.is_none());
    }

    #[test]
    fn parse_auth_check_and_list_models_outputs() {
        let spec = find_subscription_spec(GOOGLE_AI_ULTRA_PROVIDER_ID).unwrap();
        let ready = parse_auth_check_output(
            spec,
            r#"{"status":"ready","provider":"google-ai-ultra","authType":"oauth"}"#,
            "",
        )
        .unwrap();
        assert_eq!(ready.status, "ready");
        assert_eq!(ready.auth_type.as_deref(), Some("oauth"));

        let old_cli = parse_auth_check_output(
            spec,
            r#"{"status":"not_ready","provider":"google-ai-ultra","reason":"provider_not_found"}"#,
            "",
        )
        .unwrap();
        assert_eq!(old_cli.status, "not_ready");
        assert!(old_cli.message.contains("1.9.0"));

        let table = "\
provider         model                  context  max-out  thinking  images
google-ai-ultra  gemini-3.5-flash-lite  1.0M     65.5K    yes       yes
google-ai-ultra  gemini-4-carbon        1.0M     65.5K    yes       yes
google-ai-ultra  gemini-4-hydrogen      1.0M     65.5K    yes       yes
openai           gpt-6.2-sol            1.0M     128K     yes       yes
";
        let models = parse_list_models_output(table, "google-ai-ultra");
        assert_eq!(
            models,
            vec![
                "gemini-3.5-flash-lite",
                "gemini-4-carbon",
                "gemini-4-hydrogen"
            ]
        );
    }

    #[test]
    fn isolated_auth_copies_only_target_provider_and_collects_secrets() {
        let home = TempDir::new().unwrap();
        let target = TempDir::new().unwrap();
        let auth_path = pi_auth_path_for_home(home.path()).unwrap();
        std::fs::write(
            &auth_path,
            serde_json::json!({
                "google-ai-ultra": {
                    "type": "oauth",
                    "access": "access-secret",
                    "refresh": "refresh-secret",
                    "expires": Utc::now().timestamp_millis() + 3_600_000,
                    "dpopKey": { "kty": "EC", "crv": "P-256", "x": "x", "y": "y", "d": "dpop-d-secret" }
                },
                "openai": { "type": "api_key", "key": "sk-other-provider" }
            })
            .to_string(),
        )
        .unwrap();

        let secrets = prepare_isolated_auth_for_provider(
            home.path(),
            Path::new("pi"),
            "google-ai-ultra",
            target.path(),
            false,
        )
        .unwrap();
        assert!(secrets.contains(&"access-secret".to_string()));
        assert!(secrets.contains(&"refresh-secret".to_string()));
        assert!(secrets.contains(&"dpop-d-secret".to_string()));
        assert!(!secrets.contains(&"sk-other-provider".to_string()));

        let copied: Value = serde_json::from_str(
            &std::fs::read_to_string(target.path().join("auth.json")).unwrap(),
        )
        .unwrap();
        assert!(copied.get("google-ai-ultra").is_some());
        assert!(copied.get("openai").is_none());
    }
}
