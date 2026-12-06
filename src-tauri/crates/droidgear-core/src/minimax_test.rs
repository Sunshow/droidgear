//! Real-request connectivity test for a MiniMax custom provider model.
//!
//! Following the BYOK agent guide, a test only counts as passed when a real
//! generation request returns assistant text: a successful model list proves
//! nothing. The request is assembled from the values that are actually saved
//! (protocol, normalized base URL, API key, custom headers, model id and
//! limit.output), never from invented defaults.
//!
//! Reference: https://code.minimax.cn/docs/code/account/byok-agent-setup

use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use specta::Type;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::minimax::{self, MinimaxProvider};
use crate::paths;

/// The prompt sent by the connectivity test.
pub const MINIMAX_TEST_PROMPT: &str = "请只回复 BYOK_OK";

/// The reply the prompt asks for. A different non-empty reply still proves the
/// model answered, but is reported as not matching.
pub const MINIMAX_TEST_EXPECTED: &str = "BYOK_OK";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const MAX_RESPONSE_CHARS: usize = 500;
const MAX_ERROR_CHARS: usize = 500;

/// Outcome of one connectivity test.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxProviderTestResult {
    pub success: bool,
    pub provider_id: String,
    pub model_id: String,
    pub api: String,
    /// Endpoint without query string or credentials.
    pub endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    pub latency_ms: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_text: Option<String>,
    /// Whether the reply contained the requested marker.
    pub matched_prompt: bool,
    /// Whether the provider reported a truncated or incomplete answer.
    pub output_truncated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Build the generation endpoint for a protocol.
///
/// Messages normalizes a trailing /v1, /messages or /v1/messages and then
/// appends /v1/messages; gateway prefixes are preserved. OpenAI-style bases are
/// used as given, because /v1 is never added implicitly.
pub fn minimax_test_endpoint(api: &str, base_url: &str) -> Result<String, String> {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("缺少 options.baseURL".to_string());
    }
    match api {
        "anthropic-messages" => {
            let mut normalized = base.to_string();
            for suffix in ["/v1/messages", "/messages", "/v1"] {
                if let Some(stripped) = normalized.strip_suffix(suffix) {
                    normalized = stripped.trim_end_matches('/').to_string();
                    break;
                }
            }
            Ok(format!("{normalized}/v1/messages"))
        }
        "openai-completions" => Ok(format!("{base}/chat/completions")),
        "openai-responses" => Ok(format!("{base}/responses")),
        "google-generative-ai" => Err(
            "google-generative-ai 协议的连通测试尚未实现，请在 MiniMax Code 中手动验证".to_string(),
        ),
        other => Err(format!("不支持的 api 协议 {other}")),
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let shortened: String = text.chars().take(max_chars).collect();
    format!("{shortened}…")
}

/// Never let a key reach the UI: it is stripped from any text we return.
fn sanitize(text: &str, api_key: &str) -> String {
    if api_key.is_empty() {
        return text.to_string();
    }
    text.replace(api_key, "***")
}

fn sanitize_endpoint(endpoint: &str) -> String {
    let without_query = endpoint.split('?').next().unwrap_or(endpoint);
    if let Some(scheme_end) = without_query.find("://") {
        let (scheme, rest) = without_query.split_at(scheme_end + 3);
        if let Some(at) = rest.find('@') {
            let host_and_path = &rest[at + 1..];
            return format!("{scheme}{host_and_path}");
        }
    }
    without_query.to_string()
}

fn auth_header_name(api: &str) -> &'static str {
    if api == "anthropic-messages" {
        "x-api-key"
    } else {
        "authorization"
    }
}

/// Merge protocol defaults with provider and model headers. Custom headers
/// override defaults case-insensitively and model headers win over provider
/// headers.
fn build_headers(
    api: &str,
    api_key: &str,
    provider_headers: Option<&BTreeMap<String, String>>,
    model_headers: Option<&BTreeMap<String, String>>,
) -> Result<Vec<(String, String)>, String> {
    let mut headers: Vec<(String, String)> =
        vec![("content-type".to_string(), "application/json".to_string())];
    if api == "anthropic-messages" {
        headers.push(("anthropic-version".to_string(), "2023-06-01".to_string()));
    }
    if !api_key.is_empty() {
        if api == "anthropic-messages" {
            headers.push(("x-api-key".to_string(), api_key.to_string()));
        } else {
            headers.push(("authorization".to_string(), format!("Bearer {api_key}")));
        }
    }

    for custom in [provider_headers, model_headers].into_iter().flatten() {
        for (name, value) in custom {
            let lowered = name.to_ascii_lowercase();
            headers.retain(|(existing, _)| existing.to_ascii_lowercase() != lowered);
            headers.push((name.clone(), value.clone()));
        }
    }

    let auth = auth_header_name(api);
    let has_auth = headers
        .iter()
        .any(|(name, value)| name.eq_ignore_ascii_case(auth) && !value.trim().is_empty());
    if !has_auth {
        return Err("缺少 API Key：options.apiKey 为空，且没有配置认证请求头".to_string());
    }
    Ok(headers)
}

fn build_body(api: &str, model_id: &str, max_output: Option<u64>) -> Result<JsonValue, String> {
    match api {
        "anthropic-messages" => {
            let max_tokens = max_output.ok_or_else(|| {
                "模型未配置 limit.output，Anthropic Messages 协议必须提供 max_tokens".to_string()
            })?;
            Ok(json!({
                "model": model_id,
                "max_tokens": max_tokens,
                "stream": false,
                "messages": [{ "role": "user", "content": MINIMAX_TEST_PROMPT }],
            }))
        }
        "openai-completions" => {
            let mut body = json!({
                "model": model_id,
                "stream": false,
                "messages": [{ "role": "user", "content": MINIMAX_TEST_PROMPT }],
            });
            if let Some(max_tokens) = max_output {
                body["max_tokens"] = json!(max_tokens);
            }
            Ok(body)
        }
        "openai-responses" => {
            let mut body = json!({
                "model": model_id,
                "stream": false,
                "input": MINIMAX_TEST_PROMPT,
            });
            if let Some(max_tokens) = max_output {
                body["max_output_tokens"] = json!(max_tokens);
            }
            Ok(body)
        }
        other => Err(format!("不支持的 api 协议 {other}")),
    }
}

fn upstream_error(body: &JsonValue) -> Option<String> {
    if let Some(error) = body.get("error") {
        if !error.is_null() {
            let message = error
                .get("message")
                .and_then(JsonValue::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| error.to_string());
            return Some(message);
        }
    }
    let status_code = body
        .get("base_resp")
        .and_then(|value| value.get("status_code"))
        .and_then(JsonValue::as_i64);
    if let Some(code) = status_code {
        if code != 0 {
            let message = body
                .get("base_resp")
                .and_then(|value| value.get("status_msg"))
                .and_then(JsonValue::as_str)
                .unwrap_or("上游返回业务错误");
            return Some(format!("base_resp.status_code={code}: {message}"));
        }
    }
    None
}

fn text_from_blocks(blocks: &JsonValue, wanted: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(items) = blocks.as_array() {
        for item in items {
            if item.get("type").and_then(JsonValue::as_str) != Some(wanted) {
                continue;
            }
            if let Some(text) = item.get("text").and_then(JsonValue::as_str) {
                if !text.is_empty() {
                    parts.push(text.to_string());
                }
            }
        }
    }
    parts.join("\n")
}

fn extract_text(api: &str, body: &JsonValue) -> String {
    match api {
        "anthropic-messages" => {
            text_from_blocks(body.get("content").unwrap_or(&JsonValue::Null), "text")
        }
        "openai-completions" => {
            let mut parts: Vec<String> = Vec::new();
            if let Some(choices) = body.get("choices").and_then(JsonValue::as_array) {
                for choice in choices {
                    let Some(message) = choice.get("message") else {
                        continue;
                    };
                    match message.get("content") {
                        Some(JsonValue::String(text)) if !text.is_empty() => {
                            parts.push(text.clone());
                        }
                        Some(blocks) => {
                            let text = text_from_blocks(blocks, "text");
                            if !text.is_empty() {
                                parts.push(text);
                            }
                        }
                        None => {}
                    }
                }
            }
            parts.join("\n")
        }
        "openai-responses" => {
            let mut parts: Vec<String> = Vec::new();
            if let Some(items) = body.get("output").and_then(JsonValue::as_array) {
                for item in items {
                    if item.get("type").and_then(JsonValue::as_str) != Some("message") {
                        continue;
                    }
                    if item.get("role").and_then(JsonValue::as_str) != Some("assistant") {
                        continue;
                    }
                    let text = text_from_blocks(
                        item.get("content").unwrap_or(&JsonValue::Null),
                        "output_text",
                    );
                    if !text.is_empty() {
                        parts.push(text);
                    }
                }
            }
            parts.join("\n")
        }
        _ => String::new(),
    }
}

fn is_truncated(api: &str, body: &JsonValue) -> bool {
    match api {
        "anthropic-messages" => {
            body.get("stop_reason").and_then(JsonValue::as_str) == Some("max_tokens")
        }
        "openai-completions" => body
            .get("choices")
            .and_then(JsonValue::as_array)
            .is_some_and(|choices| {
                choices.iter().any(|choice| {
                    choice.get("finish_reason").and_then(JsonValue::as_str) == Some("length")
                })
            }),
        "openai-responses" => {
            let status = body.get("status").and_then(JsonValue::as_str);
            status == Some("incomplete")
                || status == Some("failed")
                || body
                    .get("incomplete_details")
                    .is_some_and(|value| !value.is_null())
        }
        _ => false,
    }
}

async fn send(
    endpoint: &str,
    headers: Vec<(String, String)>,
    body: JsonValue,
) -> Result<(u16, String), String> {
    let client = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| format!("创建 HTTP 客户端失败：{error}"))?;
    let mut request = client.post(endpoint).json(&body);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("请求失败：{error}"))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    Ok((status, text))
}

fn failure(
    provider_id: &str,
    model_id: &str,
    api: &str,
    endpoint: &str,
    http_status: Option<u16>,
    latency_ms: u32,
    error: String,
) -> MinimaxProviderTestResult {
    MinimaxProviderTestResult {
        success: false,
        provider_id: provider_id.to_string(),
        model_id: model_id.to_string(),
        api: api.to_string(),
        endpoint: endpoint.to_string(),
        http_status,
        latency_ms,
        response_text: None,
        matched_prompt: false,
        output_truncated: false,
        error: Some(error),
    }
}

/// Run a real generation request against a provider model.
///
/// Configuration problems (missing base URL, protocol, key or model) are
/// returned as Err; network and upstream failures are reported inside the
/// result so the UI can show the sanitized reason.
pub fn test_minimax_provider_model(
    provider_id: &str,
    provider: &MinimaxProvider,
    model_id: &str,
) -> Result<MinimaxProviderTestResult, String> {
    let api = provider
        .api
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "供应商必须声明 api 协议".to_string())?
        .to_string();
    let options = provider
        .options
        .as_ref()
        .ok_or_else(|| "供应商必须提供 options".to_string())?;
    let base_url = options
        .base_url
        .as_deref()
        .ok_or_else(|| "供应商必须提供 options.baseURL".to_string())?;
    let api_key = options.api_key.clone().unwrap_or_default();
    let model = provider
        .models
        .get(model_id)
        .ok_or_else(|| format!("供应商 {provider_id} 中没有模型 {model_id}"))?;
    let max_output = model.limit.as_ref().and_then(|limit| limit.output);

    let endpoint = minimax_test_endpoint(&api, base_url)?;
    let body = build_body(&api, model_id, max_output)?;
    let headers = build_headers(
        &api,
        &api_key,
        options.headers.as_ref(),
        model.headers.as_ref(),
    )?;
    let reported_endpoint = sanitize_endpoint(&endpoint);

    let start = Instant::now();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("创建运行时失败：{error}"))?;
    let outcome = runtime.block_on(send(&endpoint, headers, body));
    let latency_ms = start.elapsed().as_millis() as u32;

    let (status, text) = match outcome {
        Ok(pair) => pair,
        Err(error) => {
            return Ok(failure(
                provider_id,
                model_id,
                &api,
                &reported_endpoint,
                None,
                latency_ms,
                truncate(&sanitize(&error, &api_key), MAX_ERROR_CHARS),
            ))
        }
    };

    let parsed: JsonValue = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return Ok(failure(
                provider_id,
                model_id,
                &api,
                &reported_endpoint,
                Some(status),
                latency_ms,
                format!(
                    "响应不是 JSON（HTTP {status}）：{error}；正文：{}",
                    truncate(&sanitize(&text, &api_key), MAX_ERROR_CHARS)
                ),
            ))
        }
    };

    if let Some(error) = upstream_error(&parsed) {
        return Ok(failure(
            provider_id,
            model_id,
            &api,
            &reported_endpoint,
            Some(status),
            latency_ms,
            truncate(&sanitize(&error, &api_key), MAX_ERROR_CHARS),
        ));
    }

    let response_text = extract_text(&api, &parsed);
    let truncated_output = is_truncated(&api, &parsed);

    if !(200..300).contains(&status) {
        return Ok(failure(
            provider_id,
            model_id,
            &api,
            &reported_endpoint,
            Some(status),
            latency_ms,
            format!(
                "HTTP {status}：{}",
                truncate(&sanitize(&text, &api_key), MAX_ERROR_CHARS)
            ),
        ));
    }

    if response_text.trim().is_empty() {
        return Ok(failure(
            provider_id,
            model_id,
            &api,
            &reported_endpoint,
            Some(status),
            latency_ms,
            "响应中没有助手正文，不能视为连通".to_string(),
        ));
    }

    Ok(MinimaxProviderTestResult {
        success: true,
        provider_id: provider_id.to_string(),
        model_id: model_id.to_string(),
        api,
        endpoint: reported_endpoint,
        http_status: Some(status),
        latency_ms,
        response_text: Some(truncate(
            &sanitize(&response_text, &api_key),
            MAX_RESPONSE_CHARS,
        )),
        matched_prompt: response_text.contains(MINIMAX_TEST_EXPECTED),
        output_truncated: truncated_output,
        error: None,
    })
}

/// Test a saved provider model for a given home.
pub fn test_minimax_provider_model_for_home(
    home_dir: &Path,
    provider_id: &str,
    model_id: &str,
) -> Result<MinimaxProviderTestResult, String> {
    let config = minimax::read_minimax_config_for_home(home_dir)?;
    let provider = config
        .providers
        .get(provider_id)
        .ok_or_else(|| format!("config.yaml 中没有供应商 {provider_id}"))?;
    test_minimax_provider_model(provider_id, provider, model_id)
}

/// Test a saved provider model for the current user.
pub fn test_minimax_provider_model_saved(
    provider_id: &str,
    model_id: &str,
) -> Result<MinimaxProviderTestResult, String> {
    test_minimax_provider_model_for_home(&paths::get_home_dir()?, provider_id, model_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minimax::{MinimaxModel, MinimaxModelLimit, MinimaxProviderOptions};

    fn provider(api: &str, base_url: &str, api_key: Option<&str>) -> MinimaxProvider {
        let mut models = BTreeMap::new();
        models.insert(
            "model-id".to_string(),
            MinimaxModel {
                name: Some("Model".to_string()),
                enabled: Some(true),
                limit: Some(MinimaxModelLimit {
                    context: Some(32000),
                    output: Some(2048),
                    extra: BTreeMap::new(),
                }),
                ..MinimaxModel::default()
            },
        );
        MinimaxProvider {
            name: Some("Gateway".to_string()),
            kind: Some("custom".to_string()),
            enabled: Some(true),
            api: Some(api.to_string()),
            options: Some(MinimaxProviderOptions {
                base_url: Some(base_url.to_string()),
                api_key: api_key.map(str::to_string),
                headers: None,
                extra: BTreeMap::new(),
            }),
            models,
            extra: BTreeMap::new(),
        }
    }

    #[test]
    fn endpoints_follow_the_protocol_rules() {
        assert_eq!(
            minimax_test_endpoint("anthropic-messages", "https://api.test").unwrap(),
            "https://api.test/v1/messages"
        );
        assert_eq!(
            minimax_test_endpoint("anthropic-messages", "https://api.test/v1").unwrap(),
            "https://api.test/v1/messages"
        );
        assert_eq!(
            minimax_test_endpoint("anthropic-messages", "https://api.test/v1/messages").unwrap(),
            "https://api.test/v1/messages"
        );
        assert_eq!(
            minimax_test_endpoint("anthropic-messages", "https://api.test/proxy/anthropic")
                .unwrap(),
            "https://api.test/proxy/anthropic/v1/messages"
        );
        assert_eq!(
            minimax_test_endpoint("openai-completions", "https://api.test/v1").unwrap(),
            "https://api.test/v1/chat/completions"
        );
        assert_eq!(
            minimax_test_endpoint("openai-responses", "https://api.test/v1").unwrap(),
            "https://api.test/v1/responses"
        );
        assert!(minimax_test_endpoint("google-generative-ai", "https://api.test").is_err());
    }

    #[test]
    fn endpoints_are_reported_without_query_or_credentials() {
        assert_eq!(
            sanitize_endpoint("https://user:secret@api.test/v1/chat/completions?key=abc"),
            "https://api.test/v1/chat/completions"
        );
    }

    #[test]
    fn bodies_use_the_saved_output_limit() {
        let messages = build_body("anthropic-messages", "m", Some(2048)).unwrap();
        assert_eq!(messages["max_tokens"], json!(2048));
        assert_eq!(
            messages["messages"][0]["content"],
            json!(MINIMAX_TEST_PROMPT)
        );
        assert!(build_body("anthropic-messages", "m", None).is_err());

        let completions = build_body("openai-completions", "m", None).unwrap();
        assert!(completions.get("max_tokens").is_none());

        let responses = build_body("openai-responses", "m", Some(512)).unwrap();
        assert_eq!(responses["max_output_tokens"], json!(512));
        assert_eq!(responses["input"], json!(MINIMAX_TEST_PROMPT));
    }

    #[test]
    fn headers_merge_defaults_and_custom_overrides() {
        let mut provider_headers = BTreeMap::new();
        provider_headers.insert("X-Project-Id".to_string(), "p1".to_string());
        provider_headers.insert("Content-Type".to_string(), "application/json".to_string());
        let mut model_headers = BTreeMap::new();
        model_headers.insert("x-project-id".to_string(), "p2".to_string());

        let headers = build_headers(
            "openai-completions",
            "sk-key",
            Some(&provider_headers),
            Some(&model_headers),
        )
        .unwrap();

        let names: Vec<String> = headers
            .iter()
            .map(|(name, _)| name.to_ascii_lowercase())
            .collect();
        assert_eq!(
            names.iter().filter(|name| *name == "content-type").count(),
            1
        );
        assert_eq!(
            names.iter().filter(|name| *name == "x-project-id").count(),
            1
        );
        let project = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("x-project-id"))
            .map(|(_, value)| value.clone());
        assert_eq!(project.as_deref(), Some("p2"));
        assert!(headers
            .iter()
            .any(|(name, value)| name == "authorization" && value == "Bearer sk-key"));
    }

    #[test]
    fn missing_key_without_auth_header_is_an_error() {
        let error = build_headers("anthropic-messages", "", None, None).unwrap_err();
        assert!(error.contains("缺少 API Key"));

        let mut headers = BTreeMap::new();
        headers.insert("x-api-key".to_string(), "custom".to_string());
        assert!(build_headers("anthropic-messages", "", Some(&headers), None).is_ok());
    }

    #[test]
    fn assistant_text_is_extracted_per_protocol() {
        let messages = json!({
            "content": [
                { "type": "thinking", "thinking": "hmm" },
                { "type": "text", "text": "BYOK_OK" }
            ]
        });
        assert_eq!(extract_text("anthropic-messages", &messages), "BYOK_OK");

        let completions = json!({
            "choices": [{ "message": { "content": "BYOK_OK" } }]
        });
        assert_eq!(extract_text("openai-completions", &completions), "BYOK_OK");

        let block_completions = json!({
            "choices": [{ "message": { "content": [{ "type": "text", "text": "BYOK_OK" }] } }]
        });
        assert_eq!(
            extract_text("openai-completions", &block_completions),
            "BYOK_OK"
        );

        let responses = json!({
            "output": [
                { "type": "reasoning", "content": [] },
                { "type": "message", "role": "assistant", "content": [{ "type": "output_text", "text": "BYOK_OK" }] }
            ]
        });
        assert_eq!(extract_text("openai-responses", &responses), "BYOK_OK");
    }

    #[test]
    fn truncation_and_upstream_errors_are_detected() {
        assert!(is_truncated(
            "anthropic-messages",
            &json!({ "stop_reason": "max_tokens" })
        ));
        assert!(is_truncated(
            "openai-completions",
            &json!({ "choices": [{ "finish_reason": "length" }] })
        ));
        assert!(is_truncated(
            "openai-responses",
            &json!({ "status": "incomplete" })
        ));
        assert!(!is_truncated(
            "anthropic-messages",
            &json!({ "stop_reason": "end_turn" })
        ));

        assert!(upstream_error(&json!({ "error": { "message": "bad key" } })).is_some());
        assert!(upstream_error(&json!({ "base_resp": { "status_code": 1004 } })).is_some());
        assert!(upstream_error(&json!({ "base_resp": { "status_code": 0 } })).is_none());
        assert!(upstream_error(&json!({ "content": [] })).is_none());
    }

    #[test]
    fn keys_never_leak_into_reported_text() {
        assert_eq!(sanitize("key sk-1 failed", "sk-1"), "key *** failed");
        assert_eq!(sanitize("no key here", ""), "no key here");
    }

    #[test]
    fn unknown_model_is_a_configuration_error() {
        let error = test_minimax_provider_model(
            "gw",
            &provider("openai-completions", "https://api.test/v1", Some("k")),
            "other",
        )
        .unwrap_err();
        assert!(error.contains("没有模型"));
    }
}
