use super::*;

use droidgear_core::minimax_import::{MinimaxChannelImportInput, MinimaxChannelModel};

/// Fetch the model list of the pending channel and open the model picker.
pub(super) fn open_minimax_model_selection(
    app: &mut app::App,
    provider_id: Option<String>,
    api_key: String,
) -> anyhow::Result<()> {
    let base_url = app
        .minimax_import_pending_base_url
        .clone()
        .ok_or_else(|| anyhow::anyhow!("No pending channel import"))?;
    let models =
        droidgear_core::channel::fetch_models_by_api_key_blocking(&base_url, &api_key, None)
            .map_err(anyhow::Error::msg)?;
    app.minimax_import_pending_models = Some(models.clone());
    app.minimax_import_pending_api_key = Some(api_key);
    let selected = vec![true; models.len()];
    app.pending_multi_selected = Some(selected.clone());
    app.modal = Some(app::Modal::MultiSelect {
        title: "Select models to import (Tab/c: confirm)".to_string(),
        options: models.iter().map(|model| model.id.clone()).collect(),
        selected,
        index: 0,
        action: app::SelectAction::MinimaxImportProviderModels { provider_id },
    });
    Ok(())
}

/// Build the provider entry from the selected channel models and save it.
/// A provider_id of None creates a new provider with a generated key.
pub(super) fn apply_minimax_channel_import(
    app: &mut app::App,
    provider_id: Option<&str>,
) -> anyhow::Result<()> {
    let models = app.minimax_import_pending_models.take().unwrap_or_default();
    let selected = app.pending_multi_selected.take().unwrap_or_default();
    let base_url = app
        .minimax_import_pending_base_url
        .take()
        .unwrap_or_default();
    let api_key = app
        .minimax_import_pending_api_key
        .take()
        .unwrap_or_default();
    let channel_id = app
        .minimax_import_pending_channel_id
        .take()
        .unwrap_or_default();
    let channel = app.channels.iter().find(|c| c.id == channel_id).cloned();

    let existing = provider_id.and_then(|id| {
        app.minimax_config
            .as_ref()
            .and_then(|config| config.providers.get(id))
            .cloned()
    });

    let model_ids: Vec<String> = models
        .iter()
        .enumerate()
        .filter(|(index, _)| *index < selected.len() && selected[*index])
        .map(|(_, model)| model.id.clone())
        .collect();

    // One shared inference for the GUI dialog and this screen: base URL,
    // protocol and the registry-enriched model specs come from core.
    let input = MinimaxChannelImportInput {
        channel_name: channel
            .as_ref()
            .map(|channel| channel.name.clone())
            .unwrap_or_default(),
        channel_type: channel
            .as_ref()
            .map(|channel| format!("{:?}", channel.channel_type).to_lowercase())
            .unwrap_or_default(),
        base_url: channel
            .as_ref()
            .map(|channel| channel.base_url.clone())
            .unwrap_or(base_url),
        platform: None,
        api_key,
        token_name: String::new(),
        provider_id: provider_id.unwrap_or_default().to_string(),
        model_ids,
        channel_models: models
            .iter()
            .map(|model| MinimaxChannelModel {
                id: model.id.clone(),
                name: model.name.clone(),
            })
            .collect(),
        existing_provider_ids: app
            .minimax_provider_ids
            .iter()
            .filter(|id| Some(id.as_str()) != provider_id)
            .cloned()
            .collect(),
        existing,
    };
    let prepared = droidgear_core::minimax_import::prepare_minimax_channel_import(&input)
        .map_err(anyhow::Error::msg)?;
    droidgear_core::minimax::save_minimax_provider_for_home(
        &app.home_dir,
        &prepared.provider_id,
        &prepared.provider,
    )
    .map_err(anyhow::Error::msg)?;
    refresh_minimax(app);
    app.minimax_provider_id = Some(prepared.provider_id.clone());
    load_minimax_provider_draft(app);
    app.set_toast(
        format!("Imported provider '{}'", prepared.provider_id),
        false,
    );
    Ok(())
}
