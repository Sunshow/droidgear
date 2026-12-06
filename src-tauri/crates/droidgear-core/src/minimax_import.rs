//! MiniMax channel import: build one custom_provider entry from a channel.
//!
//! Pure (no disk or network access) so the GUI dialog, the TUI action and any
//! future CLI share one implementation of protocol inference, base-URL
//! normalization and model enrichment.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;

use crate::channel_import::{
    ensure_openai_compatible_v1, infer_api, sanitize_model_ids, suggest_provider_id,
    API_OPENAI_COMPLETIONS, API_OPENAI_RESPONSES,
};
use crate::minimax::{
    validate_minimax_provider, validate_minimax_provider_id, MinimaxModalities, MinimaxModel,
    MinimaxModelLimit, MinimaxProvider,
};

/// One model listed by a channel token. name is the display name the channel
/// returned; the vendored registry wins when it knows the id.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxChannelModel {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The resolved channel/token pair plus the models the caller selected.
///
/// Channel and model discovery stays in the caller (GUI command or TUI action)
/// so this module never talks to the network.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxChannelImportInput {
    pub channel_name: String,
    #[serde(default)]
    pub channel_type: String,
    pub base_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    pub api_key: String,
    #[serde(default)]
    pub token_name: String,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub model_ids: Vec<String>,
    #[serde(default)]
    pub channel_models: Vec<MinimaxChannelModel>,
    #[serde(default)]
    pub existing_provider_ids: Vec<String>,
    /// The live provider entry when re-importing into an existing id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<MinimaxProvider>,
}

/// The provider entry the caller saves.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxChannelImportResult {
    pub provider_id: String,
    pub provider: MinimaxProvider,
}

fn model_from_channel(id: &str, display_name: Option<&str>) -> MinimaxModel {
    let registry = crate::pi::find_registry_model(id);
    let name = registry
        .map(|entry| entry.name.clone())
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            display_name
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        });
    let limit = registry.map(|entry| MinimaxModelLimit {
        context: Some(u64::from(entry.context_window)),
        output: entry.max_output_tokens.map(u64::from),
        extra: BTreeMap::new(),
    });
    // Only modalities the registry or the documented template confirm are
    // declared; unknown capabilities stay unset.
    let input = registry
        .map(|entry| entry.input.clone())
        .filter(|values| !values.is_empty())
        .unwrap_or_else(|| vec!["text".to_string()]);
    MinimaxModel {
        name,
        enabled: Some(true),
        limit,
        modalities: Some(MinimaxModalities {
            input,
            output: vec!["text".to_string()],
            extra: BTreeMap::new(),
        }),
        reasoning: registry.map(|entry| entry.reasoning),
        ..MinimaxModel::default()
    }
}

/// Build the custom_provider entry for a channel import.
pub fn prepare_minimax_channel_import(
    input: &MinimaxChannelImportInput,
) -> Result<MinimaxChannelImportResult, String> {
    let api_key = input.api_key.trim();
    if api_key.is_empty() {
        return Err("channel import needs an API key".to_string());
    }

    let from_models: Vec<String> = input
        .channel_models
        .iter()
        .map(|model| model.id.trim().to_string())
        .collect();
    let mut ids = sanitize_model_ids(&input.model_ids);
    if ids.is_empty() {
        ids = sanitize_model_ids(&from_models);
    }
    if ids.is_empty() {
        // A re-import with no selected models keeps the provider's current
        // models and only refreshes credentials and protocol.
        if let Some(existing) = input.existing.as_ref() {
            let existing_ids: Vec<String> = existing.models.keys().cloned().collect();
            ids = sanitize_model_ids(&existing_ids);
        }
    }
    if ids.is_empty() {
        return Err("select at least one model to import".to_string());
    }

    let provider_id = if input.provider_id.trim().is_empty() {
        suggest_provider_id(
            &input.channel_name,
            &input.token_name,
            &input.existing_provider_ids,
        )
    } else {
        let candidate = input.provider_id.trim().to_string();
        validate_minimax_provider_id(&candidate)?;
        candidate
    };

    let api = infer_api(input.platform.as_deref(), &ids[0]);
    // MiniMax never appends /v1 implicitly, so OpenAI-style routes get it here
    // when the channel base URL has no version segment. Messages and Gemini
    // keep the channel base URL as given.
    let base_url = if api == API_OPENAI_COMPLETIONS || api == API_OPENAI_RESPONSES {
        ensure_openai_compatible_v1(&input.base_url)
    } else {
        input.base_url.trim().trim_end_matches('/').to_string()
    };

    let display_names: BTreeMap<String, Option<String>> = input
        .channel_models
        .iter()
        .map(|model| (model.id.clone(), model.name.clone()))
        .collect();

    let mut provider = input.existing.clone().unwrap_or_default();
    if provider
        .name
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        let display = if input.token_name.trim().is_empty() {
            input.channel_name.trim().to_string()
        } else {
            format!(
                "{} ({})",
                input.channel_name.trim(),
                input.token_name.trim()
            )
        };
        if !display.is_empty() {
            provider.name = Some(display);
        }
    }
    provider.kind = Some("custom".to_string());
    provider.enabled = Some(true);
    provider.api = Some(api);

    let mut options = provider.options.clone().unwrap_or_default();
    options.base_url = Some(base_url);
    options.api_key = Some(api_key.to_string());
    provider.options = Some(options);

    let mut models = BTreeMap::new();
    for id in &ids {
        let existing_model = provider.models.get(id).cloned();
        let display = display_names.get(id).and_then(|name| name.clone());
        let model = match existing_model {
            Some(mut model) => {
                if model
                    .name
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                {
                    model.name = model_from_channel(id, display.as_deref()).name;
                }
                model
            }
            None => model_from_channel(id, display.as_deref()),
        };
        models.insert(id.clone(), model);
    }
    provider.models = models;

    validate_minimax_provider(&provider_id, &provider)?;
    Ok(MinimaxChannelImportResult {
        provider_id,
        provider,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minimax::MinimaxProviderOptions;

    fn input() -> MinimaxChannelImportInput {
        MinimaxChannelImportInput {
            channel_name: "My Channel".to_string(),
            channel_type: "new-api".to_string(),
            base_url: "https://api.test".to_string(),
            platform: Some("openai".to_string()),
            api_key: "sk-real".to_string(),
            token_name: "token 1".to_string(),
            provider_id: String::new(),
            model_ids: vec!["model-a".to_string(), "model-a".to_string()],
            channel_models: vec![MinimaxChannelModel {
                id: "model-a".to_string(),
                name: Some("Model A".to_string()),
            }],
            existing_provider_ids: Vec::new(),
            existing: None,
        }
    }

    #[test]
    fn import_builds_a_valid_provider() {
        let result = prepare_minimax_channel_import(&input()).unwrap();
        assert_eq!(result.provider_id, "my-channel-token-1");
        let provider = &result.provider;
        assert_eq!(provider.api.as_deref(), Some("openai-completions"));
        assert_eq!(provider.kind.as_deref(), Some("custom"));
        assert_eq!(provider.enabled, Some(true));
        let options = provider.options.as_ref().unwrap();
        assert_eq!(options.base_url.as_deref(), Some("https://api.test/v1"));
        assert_eq!(options.api_key.as_deref(), Some("sk-real"));
        assert_eq!(provider.models.len(), 1);
        assert_eq!(provider.models["model-a"].name.as_deref(), Some("Model A"));
        assert_eq!(
            provider.models["model-a"]
                .modalities
                .as_ref()
                .map(|modalities| modalities.output.clone()),
            Some(vec!["text".to_string()])
        );
    }

    #[test]
    fn anthropic_channels_keep_their_base_url() {
        let mut anthropic = input();
        anthropic.platform = Some("anthropic".to_string());
        anthropic.base_url = "https://api.test/".to_string();
        let result = prepare_minimax_channel_import(&anthropic).unwrap();
        assert_eq!(result.provider.api.as_deref(), Some("anthropic-messages"));
        assert_eq!(
            result
                .provider
                .options
                .as_ref()
                .and_then(|options| options.base_url.as_deref()),
            Some("https://api.test")
        );
    }

    #[test]
    fn reimport_keeps_existing_models_and_headers() {
        let mut existing = MinimaxProvider {
            name: Some("Keep Me".to_string()),
            ..MinimaxProvider::default()
        };
        let mut options = MinimaxProviderOptions::default();
        options.headers = Some(BTreeMap::from([(
            "X-Project-Id".to_string(),
            "p1".to_string(),
        )]));
        existing.options = Some(options);
        existing.models.insert(
            "model-a".to_string(),
            MinimaxModel {
                name: Some("Edited".to_string()),
                ..MinimaxModel::default()
            },
        );

        let mut reimport = input();
        reimport.provider_id = "my-gateway".to_string();
        reimport.model_ids = Vec::new();
        reimport.channel_models = Vec::new();
        reimport.existing = Some(existing);

        let result = prepare_minimax_channel_import(&reimport).unwrap();
        assert_eq!(result.provider_id, "my-gateway");
        assert_eq!(result.provider.name.as_deref(), Some("Keep Me"));
        assert_eq!(
            result.provider.models["model-a"].name.as_deref(),
            Some("Edited")
        );
        assert!(result
            .provider
            .options
            .as_ref()
            .and_then(|options| options.headers.as_ref())
            .is_some());
    }

    #[test]
    fn import_requires_a_key_and_a_model() {
        let mut no_key = input();
        no_key.api_key = "  ".to_string();
        assert!(prepare_minimax_channel_import(&no_key).is_err());

        let mut no_models = input();
        no_models.model_ids = Vec::new();
        no_models.channel_models = Vec::new();
        assert!(prepare_minimax_channel_import(&no_models).is_err());
    }

    #[test]
    fn reserved_provider_ids_are_rejected() {
        let mut reserved = input();
        reserved.provider_id = "minimax".to_string();
        assert!(prepare_minimax_channel_import(&reserved).is_err());
    }
}
