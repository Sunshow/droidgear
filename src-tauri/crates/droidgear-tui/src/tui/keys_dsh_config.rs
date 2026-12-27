//! Keys and write helpers for the DSH configuration screen
//! (`Screen::DshConfig`), which renders the composed `cordis.patch.yml`
//! snapshot from `droidgear_core::dsh_config`.

use super::*;
use serde_json::Value as JsonValue;

/// Entries are cheap to walk one row at a time; pages move by this many.
const ENTRY_PAGE: usize = 10;
/// Expanded field lists are short; pages move by this many rows.
const FIELD_PAGE: usize = 5;

pub(super) fn handle_dsh_config_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down => move_selection(app, 1),
        KeyCode::Up => move_selection(app, -1),
        KeyCode::PageDown => move_selection(app, page_size(app) as isize),
        KeyCode::PageUp => move_selection(app, -(page_size(app) as isize)),
        KeyCode::Enter => match app.dsh_config_focus {
            app::DshConfigFocus::Entries => toggle_expanded(app),
            app::DshConfigFocus::Fields => open_field_editor(app),
        },
        KeyCode::Tab => toggle_focus(app),
        KeyCode::Left => app.dsh_config_focus = app::DshConfigFocus::Entries,
        KeyCode::Right => focus_fields(app),
        KeyCode::Char('d') => toggle_disabled(app),
        KeyCode::Char('r') => request_dsh_config_refresh(app),
        _ => {}
    }
    None
}

fn page_size(app: &app::App) -> usize {
    match app.dsh_config_focus {
        app::DshConfigFocus::Entries => ENTRY_PAGE,
        app::DshConfigFocus::Fields => FIELD_PAGE,
    }
}

fn move_selection(app: &mut app::App, delta: isize) {
    match app.dsh_config_focus {
        app::DshConfigFocus::Entries => {
            let count = app.dsh_config_ordered_entries().len();
            app.dsh_config_index = shift_index(app.dsh_config_index, delta, count);
        }
        app::DshConfigFocus::Fields => {
            let count = app
                .dsh_config_selected_entry()
                .map(|entry| entry.fields.len())
                .unwrap_or(0);
            app.dsh_config_field_index = shift_index(app.dsh_config_field_index, delta, count);
        }
    }
}

fn shift_index(current: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    if delta >= 0 {
        current.saturating_add(delta as usize).min(count - 1)
    } else {
        current.saturating_sub(delta.unsigned_abs())
    }
}

fn toggle_expanded(app: &mut app::App) {
    let Some(entry) = app.dsh_config_selected_entry().cloned() else {
        return;
    };
    if app.dsh_config_expanded.contains(&entry.id) {
        app.dsh_config_expanded.remove(&entry.id);
        app.dsh_config_focus = app::DshConfigFocus::Entries;
    } else {
        app.dsh_config_expanded.insert(entry.id);
        app.dsh_config_field_index = 0;
    }
}

fn toggle_focus(app: &mut app::App) {
    match app.dsh_config_focus {
        app::DshConfigFocus::Entries => focus_fields(app),
        app::DshConfigFocus::Fields => app.dsh_config_focus = app::DshConfigFocus::Entries,
    }
}

fn focus_fields(app: &mut app::App) {
    let Some(entry) = app.dsh_config_selected_entry() else {
        return;
    };
    if !app.dsh_config_expanded.contains(&entry.id) {
        return;
    }
    let field_count = entry.fields.len();
    app.dsh_config_focus = app::DshConfigFocus::Fields;
    app.dsh_config_field_index = app
        .dsh_config_field_index
        .min(field_count.saturating_sub(1));
}

const AUXILIARY_DEFAULT_OPTION: &str = "(default)";

fn is_auxiliary_entry(entry_id: &str) -> bool {
    entry_id == "auxiliary-model" || entry_id.starts_with("auxiliary-model-")
}

fn format_auxiliary_model_choice(value: Option<&JsonValue>, is_shared: bool) -> String {
    match value {
        Some(JsonValue::String(keyword)) => keyword.clone(),
        Some(JsonValue::Object(object)) => {
            if let (Some(provider), Some(model)) = (
                object.get("provider").and_then(JsonValue::as_str),
                object.get("model").and_then(JsonValue::as_str),
            ) {
                return format!("{provider}/{model}");
            }
            if is_shared {
                "automatic".to_string()
            } else {
                AUXILIARY_DEFAULT_OPTION.to_string()
            }
        }
        _ => {
            if is_shared {
                "automatic".to_string()
            } else {
                AUXILIARY_DEFAULT_OPTION.to_string()
            }
        }
    }
}

fn collect_auxiliary_route_options(
    snapshot: &droidgear_core::dsh_config::DshConfigSnapshot,
) -> Vec<String> {
    let mut routes = Vec::new();
    let mut push_route = |provider: &str, model: &str| {
        let provider = provider.trim();
        let model = model.trim();
        if provider.is_empty() || model.is_empty() {
            return;
        }
        let encoded = format!("{provider}/{model}");
        if !routes.contains(&encoded) {
            routes.push(encoded);
        }
    };

    for entry in &snapshot.entries {
        if entry.id == "auxiliary-model" {
            let candidates = entry
                .config
                .as_ref()
                .and_then(|config| config.get("candidates"))
                .or_else(|| {
                    entry
                        .fields
                        .iter()
                        .find(|field| field.name == "candidates")
                        .and_then(|field| field.default.as_ref())
                });
            if let Some(items) = candidates.and_then(JsonValue::as_array) {
                for item in items {
                    if let (Some(provider), Some(model)) = (
                        item.get("provider").and_then(JsonValue::as_str),
                        item.get("model").and_then(JsonValue::as_str),
                    ) {
                        push_route(provider, model);
                    }
                }
            }
        } else if entry.id == "agent-default-model" {
            if let Some(config) = entry.config.as_ref().and_then(JsonValue::as_object) {
                if let (Some(provider), Some(model)) = (
                    config.get("provider").and_then(JsonValue::as_str),
                    config.get("model").and_then(JsonValue::as_str),
                ) {
                    push_route(provider, model);
                }
            }
        } else if entry.id == "llm-deepseek" || entry.id == "llm-deepseek-account" {
            let provider = if entry.id == "llm-deepseek-account" {
                "deepseek-account"
            } else {
                "deepseek-official"
            };
            if let Some(models) = entry
                .config
                .as_ref()
                .and_then(|config| config.get("models"))
                .and_then(JsonValue::as_array)
            {
                for model in models {
                    if let Some(id) = model.get("id").and_then(JsonValue::as_str) {
                        push_route(provider, id);
                    }
                }
            }
        } else if entry.id == "llm-pi-ai" {
            if let Some(providers) = entry
                .config
                .as_ref()
                .and_then(|config| config.get("providers"))
                .and_then(JsonValue::as_object)
            {
                for (provider_id, provider) in providers {
                    if let Some(models) = provider.get("models").and_then(JsonValue::as_array) {
                        for model in models {
                            if let Some(id) = model.get("id").and_then(JsonValue::as_str) {
                                push_route(provider_id, id);
                            }
                        }
                    }
                }
            }
        }
    }

    routes
}

fn open_field_editor(app: &mut app::App) {
    let Some(entry) = app.dsh_config_selected_entry().cloned() else {
        return;
    };
    let Some(field) = entry.fields.get(app.dsh_config_field_index).cloned() else {
        app.set_toast("This entry has no editable config fields", false);
        return;
    };
    if entry.shadowed_by_home {
        let home_patch = app
            .dsh_config_snapshot
            .as_ref()
            .map(|snapshot| snapshot.home_patch_path.clone())
            .unwrap_or_default();
        app.set_toast(
            format!(
                "{} is overridden by the home overlay; edit {home_patch} instead",
                entry.id
            ),
            true,
        );
        return;
    }
    if field.secret {
        app.set_toast(
            "Secret fields are not editable here; use the DSH Models page",
            true,
        );
        return;
    }

    let title = format!("{}.{}", entry.id, field.name);

    if is_auxiliary_entry(&entry.id) && field.name == "model" {
        let is_shared = entry.id == "auxiliary-model";
        let mut options = if is_shared {
            vec!["automatic".to_string()]
        } else {
            vec![
                AUXILIARY_DEFAULT_OPTION.to_string(),
                "auxiliary".to_string(),
                "primary".to_string(),
            ]
        };
        if let Some(snapshot) = app.dsh_config_snapshot.as_ref() {
            for route in collect_auxiliary_route_options(snapshot) {
                if !options.contains(&route) {
                    options.push(route);
                }
            }
        }
        if is_shared {
            options.push(AUXILIARY_DEFAULT_OPTION.to_string());
        }
        let current = format_auxiliary_model_choice(field.value.as_ref(), is_shared);
        if !options.contains(&current) {
            options.push(current.clone());
        }
        let index = options
            .iter()
            .position(|option| option == &current)
            .unwrap_or(0);
        app.modal = Some(app::Modal::Select {
            title,
            options,
            index,
            action: app::SelectAction::DshConfigSetField {
                entry_id: entry.id,
                field_name: field.name,
                kind: "auxiliary-model".to_string(),
            },
        });
        return;
    }

    if is_auxiliary_entry(&entry.id) && field.name == "reasoningEffort" {
        let mut options = vec![AUXILIARY_DEFAULT_OPTION.to_string()];
        options.extend(
            droidgear_core::dsh::DSH_REASONING_LEVELS
                .iter()
                .map(|level| (*level).to_string()),
        );
        let current = field
            .value
            .as_ref()
            .and_then(JsonValue::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(AUXILIARY_DEFAULT_OPTION)
            .to_string();
        if !options.contains(&current) {
            options.push(current.clone());
        }
        let index = options
            .iter()
            .position(|option| option == &current)
            .unwrap_or(0);
        app.modal = Some(app::Modal::Select {
            title,
            options,
            index,
            action: app::SelectAction::DshConfigSetField {
                entry_id: entry.id,
                field_name: field.name,
                kind: "auxiliary-effort".to_string(),
            },
        });
        return;
    }

    if field.kind == "json" {
        app.set_toast("JSON fields are not editable in the TUI", true);
        return;
    }

    let action = app::InputAction::DshConfigSetField {
        entry_id: entry.id.clone(),
        field_name: field.name.clone(),
        kind: field.kind.clone(),
    };
    match field.kind.as_str() {
        "boolean" => {
            let current = field
                .value
                .as_ref()
                .and_then(JsonValue::as_bool)
                .or_else(|| field.default.as_ref().and_then(JsonValue::as_bool))
                .unwrap_or(false);
            app.modal = Some(app::Modal::Select {
                title,
                options: vec!["true".to_string(), "false".to_string()],
                index: if current { 0 } else { 1 },
                action: app::SelectAction::DshConfigSetField {
                    entry_id: entry.id,
                    field_name: field.name,
                    kind: field.kind,
                },
            });
        }
        "enum" => {
            if field.enum_values.is_empty() {
                app.set_toast(format!("{title} has no allowed values"), true);
                return;
            }
            let current = field
                .value
                .as_ref()
                .and_then(JsonValue::as_str)
                .or_else(|| field.default.as_ref().and_then(JsonValue::as_str))
                .unwrap_or_default();
            let index = field
                .enum_values
                .iter()
                .position(|value| value == current)
                .unwrap_or(0);
            app.modal = Some(app::Modal::Select {
                title,
                options: field.enum_values.clone(),
                index,
                action: app::SelectAction::DshConfigSetField {
                    entry_id: entry.id,
                    field_name: field.name,
                    kind: field.kind,
                },
            });
        }
        "number" => {
            let value = field
                .value
                .as_ref()
                .or(field.default.as_ref())
                .map(json_value_text)
                .unwrap_or_default();
            app.modal = Some(app::Modal::Input {
                title,
                value,
                cursor: usize::MAX,
                is_secret: false,
                action,
            });
        }
        "string" => {
            let value = field
                .value
                .as_ref()
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_string();
            app.modal = Some(app::Modal::Input {
                title,
                value,
                cursor: usize::MAX,
                is_secret: false,
                action,
            });
        }
        other => app.set_toast(format!("Field kind '{other}' cannot be edited"), true),
    }
}

fn toggle_disabled(app: &mut app::App) {
    let Some(snapshot) = app.dsh_config_snapshot.clone() else {
        return;
    };
    let Some(entry) = app.dsh_config_selected_entry().cloned() else {
        return;
    };
    if entry.shadowed_by_home {
        app.set_toast(
            format!(
                "{} is overridden by the home overlay; edit {} instead",
                entry.id, snapshot.home_patch_path
            ),
            true,
        );
        return;
    }
    let disabled = !entry.disabled;
    match droidgear_core::dsh_config::set_dsh_config_entry_disabled_for_home(
        &app.home_dir,
        app.dsh_active_profile.clone(),
        &entry.id,
        disabled,
        Some(snapshot.patch_hash),
    ) {
        Ok(result) => {
            let verb = if disabled { "Disabled" } else { "Enabled" };
            let suffix = if result.changed { "" } else { " (unchanged)" };
            app.set_toast(format!("{verb} {}{suffix}", entry.id), false);
            request_dsh_config_refresh(app);
        }
        Err(error) => app.set_toast(error, true),
    }
}

/// Persist one top-level field of an entry: read the effective config, replace
/// the field, write the whole config back (DSH replaces `config` wholesale),
/// then refresh the snapshot. Used by both `Modal::Input` and `Modal::Select`.
pub(super) fn dsh_config_save_field_value(
    app: &mut app::App,
    entry_id: &str,
    field_name: &str,
    kind: &str,
    raw_value: &str,
) -> anyhow::Result<()> {
    let Some(snapshot) = app.dsh_config_snapshot.clone() else {
        return Err(anyhow::anyhow!(
            "Reload the DSH configuration before saving"
        ));
    };
    let entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.id == entry_id)
        .ok_or_else(|| anyhow::anyhow!("DSH config entry '{entry_id}' not found"))?;
    let volatile = entry
        .fields
        .iter()
        .find(|field| field.name == field_name)
        .map(|field| field.volatile)
        .unwrap_or(true);
    let mut object = match entry.config.clone() {
        None | Some(JsonValue::Null) => serde_json::Map::new(),
        Some(JsonValue::Object(object)) => object,
        Some(_) => {
            return Err(anyhow::anyhow!(
                "DSH config entry '{entry_id}' is not an object"
            ))
        }
    };

    let trimmed = raw_value.trim();
    if trimmed.is_empty()
        || (matches!(kind, "auxiliary-model" | "auxiliary-effort")
            && trimmed == AUXILIARY_DEFAULT_OPTION)
    {
        object.remove(field_name);
    } else {
        let value = match kind {
            "boolean" => JsonValue::Bool(parse_boolean(trimmed)?),
            "number" => parse_number(trimmed)?,
            "string" | "enum" | "auxiliary-effort" => JsonValue::String(trimmed.to_string()),
            "auxiliary-model" => parse_auxiliary_model_choice(trimmed)?,
            other => return Err(anyhow::anyhow!("Field kind '{other}' cannot be saved")),
        };
        object.insert(field_name.to_string(), value);
    }

    let config = if object.is_empty() {
        // DSH treats a missing `config` as "inherit the layer below", which is
        // what an emptied override should restore.
        None
    } else {
        Some(JsonValue::Object(object))
    };
    let result = droidgear_core::dsh_config::save_dsh_config_entry_for_home(
        &app.home_dir,
        app.dsh_active_profile.clone(),
        entry_id,
        config,
        Some(snapshot.patch_hash),
    )
    .map_err(anyhow::Error::msg)?;
    let suffix = if result.changed {
        if volatile {
            ""
        } else {
            " (restart DSH to apply)"
        }
    } else {
        " (unchanged)"
    };
    app.set_toast(format!("Saved {entry_id}.{field_name}{suffix}"), false);
    request_dsh_config_refresh(app);
    Ok(())
}

fn parse_auxiliary_model_choice(raw: &str) -> anyhow::Result<JsonValue> {
    if matches!(raw, "automatic" | "auxiliary" | "primary") {
        return Ok(JsonValue::String(raw.to_string()));
    }
    if let Some((provider, model)) = raw.split_once('/') {
        let provider = provider.trim();
        let model = model.trim();
        if !provider.is_empty() && !model.is_empty() {
            return Ok(serde_json::json!({
                "provider": provider,
                "model": model,
            }));
        }
    }
    Err(anyhow::anyhow!(
        "'{raw}' is not a valid auxiliary model selection"
    ))
}

fn parse_boolean(raw: &str) -> anyhow::Result<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(anyhow::anyhow!("'{raw}' is not a boolean")),
    }
}

fn parse_number(raw: &str) -> anyhow::Result<JsonValue> {
    if let Ok(value) = raw.parse::<i64>() {
        return Ok(JsonValue::from(value));
    }
    if let Ok(value) = raw.parse::<f64>() {
        return Ok(serde_json::json!(value));
    }
    Err(anyhow::anyhow!("'{raw}' is not a number"))
}

/// Short text for a JSON scalar in input prefill and field rows.
pub(super) fn json_value_text(value: &JsonValue) -> String {
    match value {
        JsonValue::String(text) => text.clone(),
        other => other.to_string(),
    }
}
