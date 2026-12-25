use super::*;

use droidgear_core::minimax::{
    MinimaxModel, MinimaxModelLimit, MinimaxProvider, MinimaxProviderOptions, MINIMAX_API_FORMATS,
    MINIMAX_MODEL_SOURCES, MINIMAX_PERMISSION_MODES,
};

/// Model keys of the provider draft, in the BTreeMap order the config uses.
pub(super) fn minimax_draft_model_ids(app: &app::App) -> Vec<String> {
    app.minimax_provider_draft
        .as_ref()
        .map(|provider| provider.models.keys().cloned().collect())
        .unwrap_or_default()
}

/// The provider key currently selected in the provider list.
pub(super) fn minimax_selected_provider_id(app: &app::App) -> Option<String> {
    app.minimax_provider_ids
        .get(app.minimax_provider_index)
        .cloned()
}

/// The model key currently open in the model editor.
pub(super) fn minimax_current_model_id(app: &app::App) -> Option<String> {
    app.minimax_model_id.clone()
}

/// Default model candidates: MiniMax-managed models first, then the models of
/// every custom provider. Managed models use the `provider/model` form; a
/// custom provider model must carry the `custom_provider:` route prefix, or
/// mcode resolves it against the managed provider tree and rejects it.
pub(super) fn minimax_default_model_options(app: &app::App) -> Vec<String> {
    let mut options = Vec::new();
    if let Some(config) = app.minimax_config.as_ref() {
        for model in &config.managed_models {
            options.push(format!("{}/{}", model.provider_id, model.model_id));
        }
        for (provider_id, provider) in &config.providers {
            for model_id in provider.models.keys() {
                let candidate =
                    droidgear_core::minimax::custom_provider_model_reference(provider_id, model_id);
                if !options.contains(&candidate) {
                    options.push(candidate);
                }
            }
        }
    }
    options
}

fn open_provider_editor(app: &mut app::App, provider_id: String) {
    app.minimax_provider_id = Some(provider_id);
    app.minimax_provider_field_index = 0;
    app.minimax_model_index = 0;
    app.minimax_model_id = None;
    load_minimax_provider_draft(app);
    app.screen = app::Screen::MinimaxProvider;
}

pub(super) fn handle_minimax_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => app.minimax_provider_index = app.minimax_provider_index.saturating_sub(1),
        KeyCode::Down => app.minimax_provider_index = app.minimax_provider_index.saturating_add(1),
        KeyCode::Char('r') => refresh_minimax(app),
        KeyCode::Char('n') => {
            app.modal = Some(app::Modal::Input {
                title: "New MiniMax provider key".to_string(),
                value: String::new(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::MinimaxCreateProvider,
            });
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Some(provider_id) = minimax_selected_provider_id(app) {
                open_provider_editor(app, provider_id);
            }
        }
        KeyCode::Char('d') => {
            if let Some(provider_id) = minimax_selected_provider_id(app) {
                app.modal = Some(app::Modal::Confirm {
                    message: format!("Delete MiniMax provider '{provider_id}'?"),
                    action: app::ConfirmAction::MinimaxDeleteProvider { provider_id },
                });
            }
        }
        KeyCode::Char('c') => {
            if let Some(provider_id) = minimax_selected_provider_id(app) {
                app.modal = Some(app::Modal::Input {
                    title: format!("Duplicate '{provider_id}' as:"),
                    value: format!("{provider_id}-copy"),
                    cursor: usize::MAX,
                    is_secret: false,
                    action: app::InputAction::MinimaxDuplicateProvider { provider_id },
                });
            }
        }
        KeyCode::Char('i') => {
            refresh_channels(app);
            let options: Vec<String> = app
                .channels
                .iter()
                .filter(|c| c.enabled)
                .map(|c| format!("{} ({})", c.name, c.base_url))
                .collect();
            if options.is_empty() {
                app.set_toast("No channels configured", true);
            } else {
                app.modal = Some(app::Modal::Select {
                    title: "Import provider from channel".to_string(),
                    options,
                    index: 0,
                    action: app::SelectAction::MinimaxImportProviderFromChannel {
                        provider_id: None,
                    },
                });
            }
        }
        KeyCode::Char('t') => {
            let Some(provider_id) = minimax_selected_provider_id(app) else {
                return None;
            };
            let Some(provider) = app
                .minimax_config
                .as_ref()
                .and_then(|config| config.providers.get(&provider_id))
                .cloned()
            else {
                return None;
            };
            let Some(model_id) = provider.models.keys().next().cloned() else {
                app.set_toast("Provider has no model to test", true);
                return None;
            };
            return Some(Action::TestMinimaxProvider {
                provider_id,
                provider: Box::new(provider),
                model_id,
            });
        }
        _ => {}
    }
    None
}

pub(super) fn handle_minimax_provider_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => {
            app.minimax_provider_field_index = app.minimax_provider_field_index.saturating_sub(1)
        }
        KeyCode::Down => {
            app.minimax_provider_field_index = app.minimax_provider_field_index.saturating_add(1)
        }
        KeyCode::Char('r') => {
            refresh_minimax(app);
            load_minimax_provider_draft(app);
            app.set_toast("Reloaded from config.yaml", false);
        }
        KeyCode::Char('s') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(provider) = app.minimax_provider_draft.clone() else {
                app.set_toast("No provider loaded", true);
                return None;
            };
            if let Err(error) = droidgear_core::minimax::save_minimax_provider_for_home(
                &app.home_dir,
                &provider_id,
                &provider,
            ) {
                app.set_toast(error, true);
            } else {
                refresh_minimax(app);
                load_minimax_provider_draft(app);
                app.set_toast("Saved", false);
            }
        }
        KeyCode::Char('a') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            app.modal = Some(app::Modal::Input {
                title: "New model id".to_string(),
                value: String::new(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::MinimaxAddModel { provider_id },
            });
        }
        KeyCode::Char('i') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            refresh_channels(app);
            let options: Vec<String> = app
                .channels
                .iter()
                .filter(|c| c.enabled)
                .map(|c| format!("{} ({})", c.name, c.base_url))
                .collect();
            if options.is_empty() {
                app.set_toast("No channels configured", true);
            } else {
                app.modal = Some(app::Modal::Select {
                    title: "Import/update from channel".to_string(),
                    options,
                    index: 0,
                    action: app::SelectAction::MinimaxImportProviderFromChannel {
                        provider_id: Some(provider_id.clone()),
                    },
                });
            }
        }
        KeyCode::Char('d') => {
            let model_ids = minimax_draft_model_ids(app);
            let Some(model_id) = selected_model_id(app, &model_ids) else {
                return None;
            };
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            app.modal = Some(app::Modal::Confirm {
                message: format!("Delete model '{model_id}'?"),
                action: app::ConfirmAction::MinimaxDeleteModel {
                    provider_id,
                    model_id,
                },
            });
        }
        KeyCode::Char('t') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(provider) = app.minimax_provider_draft.clone() else {
                return None;
            };
            let model_ids = minimax_draft_model_ids(app);
            let model_id = selected_model_id(app, &model_ids)
                .or_else(|| provider.models.keys().next().cloned());
            let Some(model_id) = model_id else {
                app.set_toast("Provider has no model to test", true);
                return None;
            };
            return Some(Action::TestMinimaxProvider {
                provider_id,
                provider: Box::new(provider),
                model_id,
            });
        }
        KeyCode::Char('m') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let model_ids = minimax_draft_model_ids(app);
            let model_id = selected_model_id(app, &model_ids)
                .or_else(|| minimax_draft_model_ids(app).first().cloned());
            let Some(model_id) = model_id else {
                app.set_toast("Provider has no model to set", true);
                return None;
            };
            return Some(Action::SetMinimaxDefaultModel {
                provider_id,
                model_id,
            });
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            let index = app.minimax_provider_field_index;
            let provider_id = app.minimax_provider_id.clone();
            let Some(provider_id) = provider_id else {
                return None;
            };
            let Some(draft) = app.minimax_provider_draft.clone() else {
                return None;
            };
            match index {
                0 => {
                    app.modal = Some(app::Modal::Input {
                        title: "Provider name".to_string(),
                        value: draft.name.clone().unwrap_or_default(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetProviderName,
                    });
                }
                1 => {
                    app.modal = Some(app::Modal::Input {
                        title: "Provider kind (custom)".to_string(),
                        value: draft.kind.clone().unwrap_or_default(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetProviderKind,
                    });
                }
                2 => {
                    app.modal = Some(app::Modal::Select {
                        title: "Provider enabled".to_string(),
                        options: vec!["true".to_string(), "false".to_string()],
                        index: usize::from(draft.enabled != Some(false)),
                        action: app::SelectAction::MinimaxSetProviderEnabled { provider_id },
                    });
                }
                3 => {
                    let current = draft.api.clone().unwrap_or_default();
                    let index = MINIMAX_API_FORMATS
                        .iter()
                        .position(|api| *api == current)
                        .unwrap_or(0);
                    app.modal = Some(app::Modal::Select {
                        title: "API protocol".to_string(),
                        options: MINIMAX_API_FORMATS
                            .iter()
                            .map(|api| api.to_string())
                            .collect(),
                        index,
                        action: app::SelectAction::MinimaxSetProviderApi { provider_id },
                    });
                }
                4 => {
                    let base_url = draft
                        .options
                        .as_ref()
                        .and_then(|options| options.base_url.clone())
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "Base URL".to_string(),
                        value: base_url,
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetProviderBaseUrl,
                    });
                }
                5 => {
                    let api_key = draft
                        .options
                        .as_ref()
                        .and_then(|options| options.api_key.clone())
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "API key".to_string(),
                        value: api_key,
                        cursor: usize::MAX,
                        is_secret: true,
                        action: app::InputAction::MinimaxSetProviderApiKey,
                    });
                }
                model_index if model_index >= app::MINIMAX_PROVIDER_FIELD_COUNT => {
                    let model_ids = minimax_draft_model_ids(app);
                    let Some(model_id) =
                        model_ids.get(model_index - app::MINIMAX_PROVIDER_FIELD_COUNT)
                    else {
                        return None;
                    };
                    app.minimax_model_id = Some(model_id.clone());
                    app.minimax_model_index = model_index - app::MINIMAX_PROVIDER_FIELD_COUNT;
                    app.minimax_model_field_index = 0;
                    app.screen = app::Screen::MinimaxModel;
                }
                _ => {}
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_minimax_model_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => {
            app.minimax_model_field_index = app.minimax_model_field_index.saturating_sub(1)
        }
        KeyCode::Down => {
            app.minimax_model_field_index = app.minimax_model_field_index.saturating_add(1)
        }
        KeyCode::Char('r') => {
            refresh_minimax(app);
            load_minimax_provider_draft(app);
            app.set_toast("Reloaded from config.yaml", false);
        }
        KeyCode::Char('s') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(provider) = app.minimax_provider_draft.clone() else {
                app.set_toast("No provider loaded", true);
                return None;
            };
            if let Err(error) = droidgear_core::minimax::save_minimax_provider_for_home(
                &app.home_dir,
                &provider_id,
                &provider,
            ) {
                app.set_toast(error, true);
            } else {
                refresh_minimax(app);
                load_minimax_provider_draft(app);
                app.set_toast("Saved", false);
            }
        }
        KeyCode::Char('t') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(provider) = app.minimax_provider_draft.clone() else {
                return None;
            };
            let Some(model_id) = minimax_current_model_id(app) else {
                app.set_toast("No model selected", true);
                return None;
            };
            return Some(Action::TestMinimaxProvider {
                provider_id,
                provider: Box::new(provider),
                model_id,
            });
        }
        KeyCode::Char('d') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(model_id) = minimax_current_model_id(app) else {
                return None;
            };
            app.modal = Some(app::Modal::Confirm {
                message: format!("Delete model '{model_id}'?"),
                action: app::ConfirmAction::MinimaxDeleteModel {
                    provider_id,
                    model_id,
                },
            });
        }
        KeyCode::Char('m') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(model_id) = minimax_current_model_id(app) else {
                app.set_toast("No model selected", true);
                return None;
            };
            return Some(Action::SetMinimaxDefaultModel {
                provider_id,
                model_id,
            });
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            let Some(provider_id) = app.minimax_provider_id.clone() else {
                return None;
            };
            let Some(model_id) = minimax_current_model_id(app) else {
                return None;
            };
            let Some(model) = app
                .minimax_provider_draft
                .as_ref()
                .and_then(|provider| provider.models.get(&model_id))
                .cloned()
            else {
                return None;
            };
            match app.minimax_model_field_index {
                0 => {
                    app.modal = Some(app::Modal::Input {
                        title: "Model id".to_string(),
                        value: model_id.clone(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelId {
                            provider_id,
                            model_id,
                        },
                    });
                }
                1 => {
                    app.modal = Some(app::Modal::Input {
                        title: "Model name".to_string(),
                        value: model.name.clone().unwrap_or_default(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelName {
                            provider_id,
                            model_id,
                        },
                    });
                }
                2 => {
                    app.modal = Some(app::Modal::Select {
                        title: "Model enabled".to_string(),
                        options: vec!["true".to_string(), "false".to_string()],
                        index: usize::from(model.enabled != Some(false)),
                        action: app::SelectAction::MinimaxSetModelEnabled {
                            provider_id,
                            model_id,
                        },
                    });
                }
                3 => {
                    let context = model
                        .limit
                        .as_ref()
                        .and_then(|limit| limit.context)
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "Context limit (tokens)".to_string(),
                        value: context,
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelContextLimit {
                            provider_id,
                            model_id,
                        },
                    });
                }
                4 => {
                    let output = model
                        .limit
                        .as_ref()
                        .and_then(|limit| limit.output)
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "Output limit (tokens)".to_string(),
                        value: output,
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelOutputLimit {
                            provider_id,
                            model_id,
                        },
                    });
                }
                5 => {
                    app.modal = Some(app::Modal::Select {
                        title: "Model reasoning".to_string(),
                        options: vec!["true".to_string(), "false".to_string()],
                        index: usize::from(model.reasoning == Some(true)),
                        action: app::SelectAction::MinimaxSetModelReasoning {
                            provider_id,
                            model_id,
                        },
                    });
                }
                6 => {
                    app.modal = Some(app::Modal::Select {
                        title: "Model tool call".to_string(),
                        options: vec!["true".to_string(), "false".to_string()],
                        index: usize::from(model.tool_call == Some(true)),
                        action: app::SelectAction::MinimaxSetModelToolCall {
                            provider_id,
                            model_id,
                        },
                    });
                }
                7 => {
                    let modalities = model
                        .modalities
                        .as_ref()
                        .map(|modalities| {
                            serde_json::to_string_pretty(modalities).unwrap_or_default()
                        })
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "Modalities (JSON)".to_string(),
                        value: modalities,
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelModalities {
                            provider_id,
                            model_id,
                        },
                    });
                }
                8 => {
                    let efforts = model
                        .thinking
                        .as_ref()
                        .map(|thinking| thinking.effort_options.join(", "))
                        .unwrap_or_default();
                    app.modal = Some(app::Modal::Input {
                        title: "Thinking efforts (comma separated)".to_string(),
                        value: efforts,
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetModelEffortOptions {
                            provider_id,
                            model_id,
                        },
                    });
                }
                _ => {}
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_minimax_runtime_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => {
            app.minimax_runtime_field_index = app.minimax_runtime_field_index.saturating_sub(1)
        }
        KeyCode::Down => {
            app.minimax_runtime_field_index = app.minimax_runtime_field_index.saturating_add(1)
        }
        KeyCode::Char('r') => refresh_minimax(app),
        KeyCode::Enter | KeyCode::Char('e') => {
            let runtime = app
                .minimax_config
                .as_ref()
                .map(|config| config.runtime.clone())
                .unwrap_or_default();
            match app.minimax_runtime_field_index {
                0 => {
                    let options = minimax_default_model_options(app);
                    if options.is_empty() {
                        app.set_toast("No MiniMax model available", true);
                    } else {
                        let current = runtime.default_model.clone().unwrap_or_default();
                        let index = options
                            .iter()
                            .position(|option| *option == current)
                            .unwrap_or(0);
                        app.modal = Some(app::Modal::Select {
                            title: "defaultModel".to_string(),
                            options,
                            index,
                            action: app::SelectAction::MinimaxSetRuntimeDefaultModel,
                        });
                    }
                }
                1 => {
                    app.modal = Some(app::Modal::Input {
                        title: "defaultModelVariant".to_string(),
                        value: runtime.default_model_variant.clone().unwrap_or_default(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::MinimaxSetRuntimeDefaultModelVariant,
                    });
                }
                2 => {
                    let current = runtime.permission_mode.clone().unwrap_or_default();
                    let index = MINIMAX_PERMISSION_MODES
                        .iter()
                        .position(|mode| *mode == current)
                        .unwrap_or(0);
                    app.modal = Some(app::Modal::Select {
                        title: "permissionMode".to_string(),
                        options: MINIMAX_PERMISSION_MODES
                            .iter()
                            .map(|mode| mode.to_string())
                            .collect(),
                        index,
                        action: app::SelectAction::MinimaxSetRuntimePermissionMode,
                    });
                }
                3 => {
                    let current = runtime.minimax_model_source.clone().unwrap_or_default();
                    let index = MINIMAX_MODEL_SOURCES
                        .iter()
                        .position(|source| *source == current)
                        .unwrap_or(0);
                    app.modal = Some(app::Modal::Select {
                        title: "minimaxModelSource".to_string(),
                        options: MINIMAX_MODEL_SOURCES
                            .iter()
                            .map(|source| source.to_string())
                            .collect(),
                        index,
                        action: app::SelectAction::MinimaxSetRuntimeModelSource,
                    });
                }
                _ => {}
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_minimax_sessions_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => app.minimax_sessions_index = app.minimax_sessions_index.saturating_sub(1),
        KeyCode::Down => app.minimax_sessions_index = app.minimax_sessions_index.saturating_add(1),
        KeyCode::Char('r') => refresh_minimax_sessions(app),
        KeyCode::Enter | KeyCode::Char('v') => {
            if let Some(session) = app.minimax_sessions.get(app.minimax_sessions_index) {
                return Some(Action::ViewMinimaxSession {
                    path: session.path.clone(),
                });
            }
        }
        KeyCode::Char('e') => {
            if let Some(session) = app
                .minimax_sessions
                .get(app.minimax_sessions_index)
                .cloned()
            {
                keys_session_export::open_single_session_export(
                    app,
                    droidgear_core::session_export::SessionExportTool::Minimax,
                    &session.path,
                    None,
                    Some(&session.title),
                );
            }
        }
        KeyCode::Char('E') => {
            keys_session_export::open_batch_session_export(
                app,
                droidgear_core::session_export::SessionExportTool::Minimax,
            );
        }
        _ => {}
    }
    None
}

pub(super) fn handle_minimax_cli_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Up => app.minimax_cli_index = app.minimax_cli_index.saturating_sub(1),
        KeyCode::Down => app.minimax_cli_index = app.minimax_cli_index.saturating_add(1),
        KeyCode::Char('r') => refresh_minimax_cli(app),
        KeyCode::Enter => return Some(Action::RunMinimaxCli),
        _ => {}
    }
    None
}

/// The model key the provider screen currently points at, if any.
fn selected_model_id(app: &app::App, model_ids: &[String]) -> Option<String> {
    let index = app
        .minimax_provider_field_index
        .checked_sub(app::MINIMAX_PROVIDER_FIELD_COUNT)?;
    model_ids.get(index).cloned()
}

/// Build the empty-but-valid skeleton of a new custom provider.
pub(super) fn new_minimax_provider() -> MinimaxProvider {
    MinimaxProvider {
        name: None,
        kind: Some("custom".to_string()),
        enabled: Some(true),
        api: Some("openai-completions".to_string()),
        options: Some(MinimaxProviderOptions {
            base_url: Some(String::new()),
            api_key: None,
            headers: None,
            extra: Default::default(),
        }),
        models: Default::default(),
        extra: Default::default(),
    }
}

/// A minimal model entry used when a new model id is added.
pub(super) fn new_minimax_model() -> MinimaxModel {
    MinimaxModel {
        name: None,
        enabled: Some(true),
        limit: Some(MinimaxModelLimit::default()),
        modalities: None,
        reasoning: None,
        thinking: None,
        tool_call: None,
        headers: None,
        extra: Default::default(),
    }
}
